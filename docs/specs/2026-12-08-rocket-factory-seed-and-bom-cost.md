# Plan: Rocket/factory seed rework + rolled-up BOM cost + integer quantities

## Context

Crucible's seed data is generic placeholder junk ("Part Design Template", "Early Harness Concept"). The user wants realistic MES test data for **building a rocket upper stage (with fairing)** plus a **factory floor**, structured as **two top-level in-house product trees** — the foundation for a future parts-genealogy (BOM tree) UI, which is **not** in this plan (user chose "groundwork now, tree next").

On top of the seed rework:
- **Rolled-up BOM cost** (recursive: Σ child unit_cost × qty through nested BOMs) shown in a panel top-right of the Edit-BOM page, and as a green dollar chip beside the count on each BOM name (BOM list + Edit-Asset BomPanel).
- Some purchased parts are **deliberately unpriced** (purchase not finalized) → partial sum + "· N unpriced" hint.
- **BOM-item quantities become integers** end-to-end (DB column, Rust model, API, frontend).

## Confirmed decisions (user)

| Question | Decision |
|---|---|
| Roll-up semantics | **Recursive** through the tree; each BOM shows its own subtree total |
| Unpriced items | **Partial sum + "· N unpriced" hint**; cost is qty-weighted, count is per leaf-line occurrence (documented asymmetry) |
| Scope | Groundwork only; tree UI = next plan |
| Factory-floor gear | Stand-alone purchased assets + consumed by in-house "Factory Floor Control Station" BOM; mainframe stand-alone (no BOM) |
| Price location | `assets.unit_cost` (existing nullable column) — no PO integration |
| Old generic seed | **Replace** (delete ASSET-001..018 + 13 old BOMs); old `d*` migration files stay untouched (already applied on dev DB; new migration reconciles both dev and fresh DBs) |
| Integer quantities | Accepted trade-off: forbids fractional bulk materials (kg of weld etc.); seed uses integer-friendly UOMs |
| Money display | Whole dollars (`maximumFractionDigits: 0`) — roll-up with unpriced leaves is a planning figure; one line to change later |

## Step 0 — Pre-implementation

Run `/reindex` (CLAUDE.md docker-compose command) — the Read hook currently gates file reads. Then read the three spots missing from the Qdrant index:
- `frontend/src/pages/BOMManagement.tsx` ~240-333 (name-cell JSX where the chip goes)
- `backend/src/migration/d20250602_005_bom_seed_data.rs` (all **13** old BOM `(name, version)` pairs for the precise DELETE)
- `frontend/src/pages/Assets.tsx` ~285-300 (BomPanel fetch line — inferred `api.xboms.getAll()`, high confidence)

## Step 1 — Schema migration: integer quantity

New `backend/src/migration/m20261208_014_xbom_quantity_integer.rs` (pattern: `m20261207_011_xbom_name.rs`, `exec_raw_sql`):
- up: `ALTER TABLE xbom_items ALTER COLUMN quantity TYPE INTEGER USING quantity::integer;` (Postgres rounds numeric→int; all old-seed values are integers → lossless; any fractional user rows round — accepted)
- down: revert to `DECIMAL(20,10)`
- Register in `backend/src/migration/mod.rs`: `mod` decl after `m20261207_013_xbom_asset_unique`; `Box::new(...)` at the end of the **schema** list (schema list runs before data list; list order = run order).

## Step 2 — Model + API: i32 quantity

- `backend/src/models/xbom_items.rs`: `Model.quantity: Decimal` → `i32` (~line 50). **Delete** dead `CreateXbomItem` (~117) / `UpdateXbomItem` (~129, the `f64` one) if `cargo check` shows zero references — otherwise retype to i32. Drop unused `rust_decimal` import.
- `backend/src/api/xbom_items.rs` create (~35) + update (~66): parse JSON **number** first (`as_i64`), numeric-string fallback, `i32::try_from`, keep `unwrap_or(ActiveValue::NotSet)` shape. Mirrors `parse_unit_cost` (api/assets.rs ~192-212, accepts both). Today JSON numbers are **silently dropped** — this fixes that trap.

## Step 3 — Roll-up cost service

`backend/src/services/xboms_service.rs`:

```rust
pub struct RolledUpCost { pub total: Decimal, pub unpriced_count: usize }
pub async fn rolled_up_costs(db: &DatabaseConnection) -> Result<HashMap<i32, RolledUpCost>, DbErr>
```

Preload once (all `xbom_items`, asset `unit_cost`s, `xboms.asset_id → id` map — uniqueness-constrained), then synchronous memoized DFS per BOM. Per item line `(component, qty)`:
- `None` component → `(0, 1)` (unpriced; legacy rule, new seed has none — comment)
- priced child → `(unit_cost × qty, 0)`; if that asset also has a BOM, **unit_cost wins** (comment)
- unpriced child **with** BOM → recurse: `(child_total × qty, child_unpriced)` — child's unpriced count added **once per line**, not × qty (documented asymmetry: "N distinct unpriced parts missing below this line")
- unpriced child without BOM → `(0, 1)`
- Cycle guard: path-local `HashSet` of asset ids; on revisit contribute `(0, 0)` — the UI can create A→B→A via two claimed BOMs; without this the list endpoint stack-overflows.
- Callers degrade gracefully (`.ok()` — convention from `bom_map` in api/assets.rs ~66-69): a cost failure must not 500 the list.

## Step 4 — Enrich both BOM endpoints

`backend/src/api/xboms.rs`:
- `get_xboms` (~41-106): call `rolled_up_costs(&db).await.ok()` once; in the existing per-row enrichment loop (where `item_count`/`asset_code` are inserted, ~91-98) add `"rolled_up_cost"` + `"unpriced_count"` — **snake_case keys** matching `item_count`, Decimal passthrough like `unitCost`. On `Err`, omit the keys (frontend renders "—") rather than misleading zeros. Applies to `?available=1` rows too.
- `get_xbom_by_id` (~108-114): `serde_json::to_value` + insert the same two keys (~8 lines). **Needed**: BOMManagement deep-links via `api.xboms.getById` (~line 200) on full reload at `/boms/{id}` or when a search filters the BOM out — without it the cost card silently vanishes on those paths.

## Step 5 — Seed replacement migration

New `backend/src/migration/d20261208_015_seed_rocket_factory.rs` (template: `d20261207_012_seed_purchased_assets.rs` — const arrays → `exec_raw_sql` loop, FK lookups by code/name, staggered `NOW() - INTERVAL '{i} minutes'` from loop index; purchased oldest → make newer → BOMs → items newest). Register at end of the **data** list in mod.rs.

**up() part 1 — delete old seed** (precise; preserves user-created rows; FKs cascade both ways, explicit order is belt-and-braces):
```sql
DELETE FROM xbom_items WHERE xbom_id IN (
  SELECT id FROM xboms WHERE asset_id IN (SELECT id FROM assets WHERE asset_code IN ('ASSET-001',...,'ASSET-018'))
     OR (name, version) IN (VALUES (...all 13 pairs copied from d20250602_005...)));
DELETE FROM xboms WHERE <same predicate>;
DELETE FROM assets WHERE asset_code IN ('ASSET-001',...,'ASSET-018');
```

**up() part 2 — new story.** Codes continue ASSET-NNN (keeps `d20261207_012`'s down() range collision-free). Items resolve their BOM by **subject asset code** (`uq_xboms_asset_id` makes it unique). No reference designators (NULL), no `final_product` lines (old seed's self-referencing line would poison roll-ups), quantities all integers, item UOM mirrors the component's UOM.

**Purchased assets (29; category `order_serialization`; statuses from planned_scheduled / kitted_allocated / serialized_for_pre_production):**

| code | name | UOM | vendor | unit_cost | status |
|---|---|---|---|---|---|
| ASSET-019 | 2024-T6 Aluminium Sheet 4x8 | EA | McMaster-Carr | 148.00 | planned_scheduled |
| ASSET-020 | 6061 Aluminium Block | EA | McMaster-Carr | 86.50 | planned_scheduled |
| ASSET-021 | 304 Stainless Sheet | KG | McMaster-Carr | 4.85 | planned_scheduled |
| ASSET-022 | Hex Bolt M6 (PK/100) | PK | McMaster-Carr | 8.25 | kitted_allocated |
| ASSET-023 | Counterscrew M4 (PK/100) | PK | McMaster-Carr | 6.40 | kitted_allocated |
| ASSET-024 | Stage Separation Nut | EA | McMaster-Carr | 12.75 | kitted_allocated |
| ASSET-025 | Linear Bushing 8mm | EA | McMaster-Carr | 9.80 | kitted_allocated |
| ASSET-026 | Fairing Hinge Pin | EA | McMaster-Carr | 22.00 | planned_scheduled |
| ASSET-027 | Titanium Fastener Kit | EA | McMaster-Carr | 145.00 | kitted_allocated |
| ASSET-028 | Servo Motor SM-220 *(reused kind)* | EA | McMaster-Carr | 310.00 | planned_scheduled |
| ASSET-029 | Structural Epoxy Adhesive Film | EA | McMaster-Carr | **NULL** | planned_scheduled |
| ASSET-030 | STM32H743 Avionics Controller Board | EA | NewEgg | 24.90 | planned_scheduled |
| ASSET-031 | Proximity Sensor PZ-88 *(reused kind)* | EA | McMaster-Carr | 65.00 | planned_scheduled |
| ASSET-032 | Ruggedized Avionics Enclosure | EA | Amazon | 31.00 | planned_scheduled |
| ASSET-033 | Ruggedized SSD Module 1TB | EA | Amazon | **NULL** | planned_scheduled |
| ASSET-034 | D-Sub Connector Pack | PK | NewEgg | 18.60 | kitted_allocated |
| ASSET-035 | Shielded Wire 22AWG | FT | Amazon | 0.35 | kitted_allocated |
| ASSET-036 | EMI Ferrite Core Set | PK | NewEgg | **NULL** | planned_scheduled |
| ASSET-037 | STM32H7 Nucleo Board | EA | NewEgg | 17.85 | planned_scheduled |
| ASSET-038 | STM32F4 PCBA Bare Board | EA | NewEgg | 42.00 | planned_scheduled |
| ASSET-039 | 24-Port Network Switch | EA | Amazon | 289.00 | planned_scheduled |
| ASSET-040 | Industrial Floor PC (HMI) | EA | Amazon | 1149.00 | planned_scheduled |
| ASSET-041 | Industrial PLC Controller *(reused kind)* | EA | Amazon | 1240.00 | serialized_for_pre_production |
| ASSET-042 | Linear Rail Set LR-450 *(reused kind)* | EA | McMaster-Carr | 215.00 | planned_scheduled |
| ASSET-043 | E-Stop Button Module | EA | McMaster-Carr | 18.75 | kitted_allocated |
| ASSET-044 | Operator Panel Bezel | EA | Amazon | **NULL** | planned_scheduled |
| ASSET-045 | Rack Server 2U | EA | Amazon | 6499.00 | serialized_for_pre_production |
| ASSET-046 | 10GbE Network Card | EA | NewEgg | **NULL** | planned_scheduled |
| ASSET-047 | Mainframe Z1 *(stand-alone; no BOM)* | EA | Zenith Systems | 1250000.00 | planned_scheduled |

IronForge Metals is seeded **unapproved** — do not use. 5 deliberately unpriced: ASSET-029/033/036/044/046.

**Make assets (10; category `part_design`, procurement `make`, unit_cost NULL):**

| code | name | status |
|---|---|---|
| ASSET-048 | Rocket Upper Stage | released_to_production |
| ASSET-049 | Fairing Assembly | released_to_production |
| ASSET-050 | Fairing Hinge Bracket | released_as_prototype |
| ASSET-051 | Interstage Ring | released_to_production |
| ASSET-052 | Interstage Stringer | design_under_review |
| ASSET-053 | Stage Avionics Bay | design_under_review |
| ASSET-054 | Wiring Harness | design_draft |
| ASSET-055 | Factory Floor Control Station | released_as_prototype |
| ASSET-056 | Control Console | design_under_review |
| ASSET-057 | Compute Node | released_as_prototype |

**BOMs (10; name = subject asset name, version '1.0', claims its make asset via asset_id; status: 8 `active`, Fairing Hinge Bracket `approved`, Wiring Harness `draft`):** one per make asset above.

**BOM items (38; `sub_assembly` for make children, `part` for purchased; sequence_number 1..n; short notes):**

- **Rocket Upper Stage**: Fairing Assembly ×1 (sub), Interstage Ring ×1 (sub), Stage Avionics Bay ×1 (sub), Stage Separation Nut ×24, Titanium Fastener Kit ×2
- **Fairing Assembly**: Fairing Hinge Bracket ×4 (sub), Servo Motor SM-220 ×2, 2024-T6 Aluminium Sheet ×2, Fairing Hinge Pin ×8
- **Fairing Hinge Bracket**: 6061 Aluminium Block ×1, Hex Bolt M6 ×12, Linear Bushing ×2
- **Interstage Ring**: Interstage Stringer ×8 (sub), 304 Stainless Sheet ×4 (KG), Stage Separation Nut ×16
- **Interstage Stringer**: 2024-T6 Aluminium Sheet ×2, Counterscrew M4 ×24, Structural Epoxy Adhesive Film ×1 *(unpriced leaf)*
- **Stage Avionics Bay**: Wiring Harness ×1 (sub), STM32H743 Board ×2, Proximity Sensor PZ-88 ×4, Ruggedized Avionics Enclosure ×1, Ruggedized SSD Module ×1 *(unpriced leaf)*
- **Wiring Harness**: D-Sub Connector Pack ×6, Shielded Wire 22AWG ×250 (FT), EMI Ferrite Core Set ×3 *(unpriced leaf)*
- **Factory Floor Control Station**: Control Console ×1 (sub), Compute Node ×2 (sub), Industrial PLC Controller ×1, 24-Port Network Switch ×1
- **Control Console**: Industrial Floor PC ×2, Linear Rail Set LR-450 ×2, E-Stop Button Module ×4, Operator Panel Bezel ×1 *(unpriced leaf)*
- **Compute Node**: Rack Server 2U ×1, STM32H7 Nucleo Board ×3, STM32F4 PCBA ×5, 10GbE Network Card ×2 *(unpriced leaf)*

**Expected roll-up values (verification targets; costs hand-verified):**

| BOM | total | unpriced |
|---|---|---|
| Rocket Upper Stage | 6,868.50 | 3 |
| Fairing Assembly | 1,912.40 | 0 |
| Fairing Hinge Bracket | 205.10 | 0 |
| Interstage Ring | 3,820.20 | 1 |
| Interstage Stringer | 449.60 | 1 |
| Stage Avionics Bay | 539.90 | 2 |
| Wiring Harness | 199.10 | 1 |
| Factory Floor Control Station | 17,857.10 | **2** |
| Control Console | 2,803.00 | 1 |
| Compute Node | 6,762.55 | 1 |

**down()**: delete new rows (items → xboms → assets ASSET-019..057). Old rows stay deleted — inherent to a replacement seed; note it in the file doc-comment.

## Step 6 — Frontend

1. **New `frontend/src/utils/money.ts`** (next to existing utils): `formatMoney(value: unknown): string` — coerce with `Number()` (backend Decimal wire type number-vs-string unresolved; curl settles it), `Intl.NumberFormat('en-US', {style:'currency', currency:'USD', maximumFractionDigits: 0})`, return `'—'` for non-finite.
2. **`BOMManagement.tsx`**: `XbomRow` (9-25) gains `rolled_up_cost?: number | string | null; unpriced_count?: number | null;` (align union with curl). In the name cell (~240-333, read post-reindex) next to the item-count marker: `<span className="inline-flex items-center gap-1 text-xs text-[#34d399]"><DollarSign className="w-3 h-3" />{formatMoney(item.rolled_up_cost)}</span>`.
3. **`XBomItem.tsx`**: `XBomItemProps.bom` (7-10) gains the same fields. Header row (~472, `flex items-center gap-4 mb-4`): append an `ml-auto` card — `rounded-lg border border-[#27272a] bg-[#1c1c1f] px-4 py-2` (BomPanel aside convention) with `text-[10px] uppercase text-[#71717a]` "Rolled-up Cost" label, `<DollarSign className="w-3.5 h-3.5 text-[#34d399]" />` + `text-sm font-semibold text-[#34d399]` amount, and only when `unpriced_count > 0`: `text-xs text-[#a1a1aa]` "· {n} unpriced". Quantity input (~186-193): `step="any"` → `step="1"` + `min="1"`. Submit (~110-115): `quantity: String(form.quantity)` → `quantity: form.quantity` (number); delete the stale "handler reads as_str()" comment. Form init and list render need no change (i32 serializes as JSON number).
4. **`Assets.tsx` BomPanel row** (~362-365): same green DollarSign chip next to `{b.item_count ?? 0} items`. Skip the SearchSelect `meta` string (~381) — not asked.
5. `frontend/src/types/index.ts`: no change (`BOMItem.quantity` already `number`).

## Step 7 — Tests

1. **`xbom_items_service_test.rs`** — self-contained rewrite: create own asset + xbom fixtures per test (`assets_service`/`xboms_service` creates, following the `claiming()` helper style in xboms_service_test.rs), use returned ids instead of hardcoded 1/2/3; i32 quantity literals; drop `use rust_decimal::Decimal`; keep every assertion + `find_related` coverage (now against own fixtures); fix "seeded BOM / ASSET-001" comments.
2. **`work_orders_service_test.rs`** (~91-96) — create one own asset, use its id instead of `Some(1)` (`work_orders.asset_id` has **no FK** → insert succeeds, assertion fails; comment fix).
3. **`xboms_service_test.rs`** — `test_one_bom_per_asset`: create an own unclaimed BOM (asset_id NULL) before the `!available.is_empty()` pool assertion (new seed claims every BOM). Add two tests (same file, no mod.rs change):
   - `test_rolled_up_costs`: leafA (buy, 10.00), leafB (buy, NULL, no BOM), subS (make, NULL) with BOM containing leafC (buy, 5.00) ×3; top BOM: leafA ×2, leafB ×1, subS ×1 → total 35, unpriced 1.
   - `test_rolled_up_costs_cycle_terminates`: A(make)↔B(make) claimed BOMs referencing each other → call returns, totals 0, no hang/overflow.
4. `cargo test` gates everything else (quality/production tests believed seed-clean; fix identically if they surface).

## Critical files

- `backend/src/migration/m20261208_014_xbom_quantity_integer.rs` (new)
- `backend/src/migration/d20261208_015_seed_rocket_factory.rs` (new — the seed tables above)
- `backend/src/migration/mod.rs` (register both)
- `backend/src/models/xbom_items.rs`, `backend/src/api/xbom_items.rs` (i32 quantity)
- `backend/src/services/xboms_service.rs` (`rolled_up_costs`)
- `backend/src/api/xboms.rs` (enrich list + by-id)
- `frontend/src/utils/money.ts` (new), `frontend/src/pages/XBomItem.tsx`, `frontend/src/pages/BOMManagement.tsx`, `frontend/src/pages/Assets.tsx`
- Tests: `backend/tests/services/{xbom_items,work_orders,xboms}_service_test.rs`

## Reuse (don't reinvent)

- Migration patterns: `m20261207_011_xbom_name.rs` (schema), `d20261207_012_seed_purchased_assets.rs` (data), `exec_raw_sql`, `migration_trait!`
- `parse_unit_cost` number-or-string parsing (api/assets.rs ~192-212); `bom_map` graceful-degradation convention (api/assets.rs ~66-69)
- `get_xboms` row-enrichment loop (api/xboms.rs ~76-98)
- BomPanel aside card styling (Assets.tsx ~336-343); DataPage delegation/`headerAction`; lucide-react icons (ListTree pattern, Assets.tsx ~151-175); green `text-[#34d399]` / `#10b981` conventions; utils dir beside `formatAuditTimestamp`
- Test fixture style: `claiming()` helper in xboms_service_test.rs; `test_db` fixture runs real migrations

## Verification

```bash
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo check && cargo test"
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo run --bin migrate up"
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"
```
- psql: `\d xbom_items` → `quantity integer`; old 18 assets gone, 39 new present; `curl /api/xboms` → `rolled_up_cost`/`unpriced_count` match the Step-5 table; `curl /api/assets` → settle unitCost wire type, align TS annotation.
- Manual UI: /boms list green chips; Edit-BOM top-right cost card + "· N unpriced"; deep-link `/boms/{id}` reload shows the card; BomPanel chip; quantity input rejects decimals.
- After edits: `/reindex` (CLAUDE.md rule).

## Risks / open items

1. Three facts not in the Qdrant index (name-cell JSX, 13 old BOM `(name, version)` pairs, BomPanel fetch line) — read post-reindex in Step 0. A missed old-BOM pair leaves a stale row in the dev DB (cosmetic, not corrupting).
2. rust_decimal JSON wire type (number vs string) — formatter coerces either way; only the TS annotation depends on it.
3. `ALTER ... TYPE INTEGER` rounds any fractional quantities in the dev DB (accepted per user decision).
4. Deleting seed assets cascade-deletes user-created BOM item lines referencing them (demo DB — acceptable); `work_orders.asset_id`/`manufacturing_orders.asset_id` have no FK → possible stale ids (UI shows blank; harmless).
5. New seed's `down()` does not restore old seed — replacement is inherent; documented in the migration.
