# Direct BOM Cost + Asset Value Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Show Σ quantity × unit_cost (priced direct rows) on the Edit-BOM card, and move the recursive rolled-up cost to the Asset surfaces (Edit-Asset panel + Asset-List chip).

**Architecture:** One backend metric pair per surface, served by enrichment loops that already exist: `rolled_up_costs()` gains direct fields for the BOM card; new `asset_values()` serves the asset surfaces; frontend renders served keys verbatim (no client-side money math anywhere).

**Tech Stack:** Rust/SeaORM/actix backend, React/TS frontend (Vite), postgres in docker.

**Spec:** `docs/specs/2026-12-09-bom-direct-cost-asset-value-design.md`

## Global Constraints

- All cargo/npm commands run in the devcontainer: `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"` (sh -c form, /workspace paths; the CLAUDE.md `-c` form is wrong).
- No git commits unless the user asks.
- Reindex after edits per CLAUDE.md before further file reads/queries.
- Wire-key conventions follow each file's existing one: xboms endpoints snake_case (`rolled_up_cost`, `unpriced_count`, new `direct_cost`, `direct_unpriced`); assets handler camelCase (`rolledUpCost`, `unpricedCount`).
- `formatMoney(value, unpricedCount)` rounds to whole dollars and prefixes `>` when unpriced > 0 — do not change it.
- Recursive walk semantics stay exactly as they are; this change adds fields, it does not touch the walk math.

## Review Focus

- BOM with zero priced direct rows (all sub-assemblies) → card shows `$0` with `>` when unpriced > 0. Pinned by the empty-BOM case in Task 1's test.
- Asset whose BOM has unpriced leaves → asset chip shows `>` (unpriced_count passes through). Pinned by `test_asset_values` (top asset unpriced 3 in the fixture).
- Asset with neither BOM nor unit cost → key absent → UI renders `—`. Pinned by `test_asset_values` (ghost asset absent).
- Purchased asset value equals its unit_cost exactly (Decimal passthrough; frontend coerces number-or-string via `formatMoney`). Pinned by `test_asset_values`.
- Deep-link reload of Edit-Asset (`get_asset_by_id`) must carry the keys too, else the panel silently shows `—`. No service test covers handlers; verified by a manual curl in Task 4.

---

### Task 1: Service — direct fields + `asset_values`

**Files:**
- Modify: `backend/src/services/xboms_service.rs:211-311` (struct, `rolled_up_costs`, new fn)
- Test: `backend/tests/services/xboms_service_test.rs:288-370`

**Interfaces:**
- Consumes: existing test fixtures `fixture_asset(code, name, unit_cost)`, `fixture_bom(name, asset_id)`, `fixture_item(bom_id, component_id, qty, level)`, `test_db`.
- Produces: `pub struct RolledUpCost { pub total: Decimal, pub unpriced_count: usize, pub direct_cost: Decimal, pub direct_unpriced: usize }`; `pub async fn asset_values(db: &DatabaseConnection) -> Result<HashMap<i32, RolledUpCost>, DbErr>` keyed by **asset** id: BOM-owning asset → its BOM's rolled-up entry; else `unit_cost` → `{ total: unit_cost, unpriced_count: 0, direct_cost: ZERO, direct_unpriced: 0 }`; else the key is absent.

- [ ] **Step 1: Write the failing tests**

Extend `test_rolled_up_costs` with:

```rust
// Direct-sum fields (the Edit-BOM card's metric): priced direct rows only.
assert_eq!(top.direct_cost, Decimal::from(20));   // leafA 10×2
assert_eq!(top.direct_unpriced, 2);               // leafB + subS lines
assert_eq!(sub.direct_cost, Decimal::from(15));   // leafC 5×3
assert_eq!(sub.direct_unpriced, 2);               // leafD + leafE
```

plus a third BOM with no priced rows (unclaimed asset, item `leafB ×1`) asserting
`total == 0`, `direct_cost == 0`, `direct_unpriced == 1`.

Add `test_asset_values` reusing the same fixture shape: `leafA` priced 10, `leafB`
unpriced, `leafC` priced 5, `leafD`/`leafE` unpriced, `subS` (BOM: leafC×3,
leafD, leafE), `topS` (BOM: leafA×2, leafB, subS), `buy` (unit_cost 7, no BOM),
`ghost` (unpriced, no BOM). Assert:

```rust
assert_eq!(values[&top_s.id].total, Decimal::from(35));
assert_eq!(values[&top_s.id].unpriced_count, 3);
assert_eq!(values[&sub_s.id].total, Decimal::from(15));
assert_eq!(values[&buy.id].total, Decimal::from(7));
assert_eq!(values[&buy.id].unpriced_count, 0);
assert!(values.get(&ghost.id).is_none());
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test xboms_service"`
Expected: compile error — `direct_cost`/`direct_unpriced`/`asset_values` do not exist.

- [ ] **Step 3: Implement in `xboms_service.rs`**

- Add the two fields to `RolledUpCost`; every `RolledUpCost` literal inside `walk` gets `direct_cost: Decimal::ZERO, direct_unpriced: 0` (direct fields are meaningless inside recursion).
- In `rolled_up_costs`'s per-BOM loop: after `walk(...)`, compute the direct pair over `items_of_bom[&bom.id]`: `Some(cost)` from `unit_cost.get(&component_asset_id)` → `direct_cost += cost * Decimal::from(item.quantity)`, else `direct_unpriced += 1`; insert the combined struct.
- Add `asset_values` per the Produces block (calls `rolled_up_costs`, loads `Xbom` + `Asset` once each).
- Update the two doc comments to the new semantics (direct = Edit-BOM card; recursive = asset value).

- [ ] **Step 4: Run tests to verify they pass**

Run: `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"`
Expected: all pass, including the pre-existing cycle test.

---

### Task 2: API — serve the new keys

**Files:**
- Modify: `backend/src/api/xboms.rs` (list enrichment ~91-98, by-id ~121-125)
- Modify: `backend/src/api/assets.rs:77-111` (list loop), `118-149` (by-id)

**Interfaces:**
- Consumes: Task 1's `RolledUpCost` fields and `asset_values`.
- Produces: JSON keys — xboms rows gain `direct_cost` + `unpriced_count`-sibling `direct_unpriced`; assets rows gain `rolledUpCost` + `unpricedCount`. Keys omitted when the service call errs (same graceful pattern as today).

- [ ] **Step 1: xboms.rs** — beside the existing `rolled_up_cost`/`unpriced_count` inserts in both handlers, insert `direct_cost` (`serde_json::to_value(cost.direct_cost)`) and `direct_unpriced` (`json!(cost.direct_unpriced)`).

- [ ] **Step 2: assets.rs list** — next to the `bom_map` fetch in `get_assets`, add `let values = crate::services::xboms_service::asset_values(&db).await.unwrap_or_default();`; inside the per-row loop (after the camelCase renames, where `asset_id` is read) insert `rolledUpCost`/`unpricedCount` when `values` has the id.

- [ ] **Step 3: assets.rs by-id** — same two inserts in `get_asset_by_id` (single object; `values` fetched once before the match arm's `to_value`).

- [ ] **Step 4: Verify**

Run: `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"`
Expected: all pass.

---

### Task 3: Frontend — card, chips, panel

**Files:**
- Modify: `frontend/src/pages/XBomItem.tsx:9` (prop type), `589-601` (card)
- Modify: `frontend/src/pages/BOMManagement.tsx:6` (import), `333-335` (chip)
- Modify: `frontend/src/pages/Assets.tsx:141-143` (name cell), `367` (BomPanel chip), `~901` (right column)
- Modify: `frontend/src/types/index.ts` (`AssetFull`), `frontend/src/utils/money.ts` (comment only)

- [ ] **Step 1: XBomItem card** — prop type gains `direct_cost?: number | string | null; direct_unpriced?: number | null`; card renders `formatMoney(bom.direct_cost, bom.direct_unpriced)`, hint line uses `bom.direct_unpriced`, sublabel "Rolled-up Cost" → "Items Cost".

- [ ] **Step 2: BOMManagement** — delete the green chip `<span className="text-xs text-[#34d399]">…</span>` from the name cell (keep the item-count span); remove the `formatMoney` import if the file has no other use of it.

- [ ] **Step 3: Assets** —
  - List name cell (`col === 'name'` branch): append `<span className="text-xs text-[#34d399]">{formatMoney((item as any).rolledUpCost, (item as any).unpricedCount)}</span>` after the truncated-name span (same chip styling the BOM list used).
  - BomPanel: delete the chip span at 367 (keep the `{b.item_count ?? 0} items` span).
  - Right column (~901): wrap `<BomPanel asset={asset} />` in a `space-y-6` div and put an aside above it mirroring the XBomItem Status card: header "Rolled-up Cost", value `formatMoney(asset.rolledUpCost, asset.unpricedCount)`, hint `{asset.unpricedCount} unpriced — the real cost can only grow` when > 0.
  - `AssetFull` gains `rolledUpCost?: number | string | null; unpricedCount?: number | null`.
  - `money.ts`: one-line comment update (renders asset values and BOM direct cost, whole dollars, `>` prefix).

- [ ] **Step 4: Verify**

Run: `docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"`
Expected: build succeeds (tsc clean).

---

### Task 4: Final verification

- [ ] **Step 1:** `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"` — all pass.
- [ ] **Step 2:** frontend build (Task 3 Step 4) — clean.
- [ ] **Step 3:** reindex per CLAUDE.md: `docker compose -f /Users/shuvo/projects/claude-code-indexer/docker-compose.yml up -d --force-recreate qdrant-indexer && docker wait qdrant-code-indexer`.
- [ ] **Step 4 (manual, user's dev stack):** start backend+frontend; Edit-BOM for ASSET-048 shows `>$596 / 3 unpriced` under "Items Cost"; Asset-List shows `>$6,869` chips for BOM-owning assets and plain unit costs for purchased ones; Edit-Asset shows the panel; `curl /api/assets/{id}` carries `rolledUpCost`.