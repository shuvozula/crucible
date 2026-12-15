# Dataset Spec — Full-Rocket Seed (Task 1 deliverable)

**Date:** 2026-12-13 · **Branch:** `feature/seed-inventory-cage-data`
**Status:** Approved by the user 2026-12-13 — answers the eight decisions in
[2026-12-13-full-rocket-seed-work-breakdown.md](2026-12-13-full-rocket-seed-work-breakdown.md)
Task 1. **Implemented by `d20261213_019`–`_022` (work-breakdown Tasks 2–5); fresh-DB up/down
round-trip + live API spot checks verified in Task 6.** Row-level tables
(assets, BOM items, inventory, lots, cages) follow the decisions below.

Companion to [2026-12-12-cage-lots-design.md](2026-12-12-cage-lots-design.md) (the SSOT for the
cage/lots feature + §9 deferral + §10 environment gotchas). This doc is the *dataset* the seed
migrations plant.

---

## The eight decisions

**1. Extend vs replace → EXTEND.** Keep `ASSET-019..057` and d015's reconciliation intact.
New assets start at **`ASSET-058`**. d015/d017 stay applied-and-untouched; the reseed adds
new `d`-migrations after them. (The user's "fresh DB / recreate freely" note relaxes the
*inventory* constraint — see decision 6 — but does not require rewriting d015's asset tree.)

**2. Vehicle level → ONE vehicle BOM.** A new top-level make asset **"Rocket"** (the launch
vehicle) owns a BOM that claims, via new `xbom_items` rows (inserts, not edits of d015):
the new **First-Stage Assembly** ×1 and the existing **Rocket Upper Stage** (`ASSET-048`) ×1.
The **Factory Floor Control Station** (`ASSET-055`) stays a standalone second top-level tree.
This makes "full rocket" real in the genealogy + BOM UI: Rocket → {First Stage, Upper Stage}.

**3. Engine subtree → in-house turbo-pump fuel-injected engine.** A **"First-Stage Engine"**
(make) plus its subsystems and an **"Engine Frame / Thrust Structure"** (make), with purchased
exotic-alloy / bearing / seal / fitting leaves. **4 unpriced purchased leaves** keep the
partial-sum + "· N unpriced" hint exercised (d015 rule: unpriced ⇒ 0 on hand). Full enumeration
in §Assets below.

**4. First-stage subtree → first-stage assembly + tanks + engine section.** A **"First-Stage
Assembly"** (make) with LOX tank, fuel tank, engine section, boost-back gear (grid fins), and
separation hardware that **reuses `ASSET-024` Stage Separation Nut** (never duplicates it). The
existing upper stage / fairing / interstage stay as-is above it (claimed by the vehicle BOM).

**5. Codes, UOMs, vendors, categories → REUSE everything existing.** New assets reuse UOMs
`EA/KG/PK/FT`, vendors `McMaster-Carr / NewEgg / Amazon` (McMaster carries the exotic alloys —
**no new vendor**; a specialty vendor is available if the user wants one), categories
`order_serialization` (purchased) / `part_design` (make), and the existing `asset_status_type`
values. **No frontend constant (`ASSET_CATEGORIES` etc.) changes.** Raw-SQL seeds cast enums
exactly as d015 does (`'{status}'::asset_status_type`, `'buy'/'make'::procurement_type_enum`,
`'{level}'::bom_level_type`, `'{status}'::xbom_status_type`).

**6. Inventory story → FULL-ROCKET (user decision 2026-12-13).** On-hand quantities are
re-derived to cover the material requirement to build **one complete rocket** (one vehicle =
one first stage with one turbo-pump engine + one upper stage), under d017's same rules
(unpriced ⇒ 0; no margin on big-ticket one-offs; stocked leaves get lots summing exactly to
on-hand; serial-case units at qty 1; vendor batch on received stock, none on make stock;
`manufacture_date` set, no `expiration_date`, `quantity_allocated` 0). **Fresh-DB assumption:**
this is demo data flashed on a first-time database, so quantities are flexible and the seed may
be recreated as needed. Implementation: a dedicated inventory-alignment migration sets the final
full-rocket on-hands (it supersedes d017's intermediate numbers on a fresh flash; d017 itself is
left applied-and-untouched per house discipline — see §Migration strategy).

**7. Lot numbers + cage layout → ~3 cages + ~9 lots, all unassigned.** Cages `CAGE-A1`,
`CAGE-A2`, `CAGE-B1`. Cage lots **reuse planted lot numbers** (the 26 distinct numbers from
d017's `SEEDED_LOTS`, extended with new numbers for stocked new assets). **All unassigned** —
the v2 pre-assignment cut stands (no `inventory_items.inventory_lot_id` points at them; the
partial unique index stays untripped). Exact cage/lot rows in §Cages below.

**8. Migration plan → four new `d`-migrations, numbers 019–022.** Registered in
`migration/mod.rs` **data list after d017** (schema-before-data is list order, not numbers).
See §Migration strategy.

---

## Migration strategy (decision 8 detail)

Four new seed migrations, each one session per the work breakdown (Tasks 2–5). They may merge
if a task lands small (Task 3's note: merge 2+3 if fewer than ~25 new assets).

| # | File (proposed) | Task | Plants |
|---|---|---|---|
| 019 | `d20261213_019_seed_engine_subtree.rs` | Task 2 | engine + engine-frame assets, BOM, BOM items |
| 020 | `d20261213_020_seed_first_stage_vehicle.rs` | Task 3 | first-stage + vehicle assets, BOM, BOM items |
| 021 | `d20261213_021_seed_inventory_alignment.rs` | Task 4 | inventory rows + lots for ALL assets (full-rocket on-hands) |
| 022 | `d20261213_022_seed_cages.rs` | Task 5 | cages + cage-lot catalog (all unassigned) |

**Discipline (every migration):** const arrays + `exec_raw_sql`; resolve by code / lot-number
(never hardcoded ids); `ON CONFLICT DO NOTHING` where a unique constraint exists; idempotent;
`down()` enumerates exactly the codes it inserted (no ranges). Registered in `mod.rs` data list
after `d20261212_017_seed_inventory`.

**Inventory alignment (021) and the fresh-DB assumption:** d017 already seeds inventory for
d015's 39 assets. On a fresh flash, 019–020 add the new assets, then 021 sets the final
full-rocket on-hands for *every* asset (d015's and new). Because the target is a fresh demo DB,
021 may freely `UPDATE`/re-`DELETE+INSERT` the inventory + lots to the full-rocket numbers —
this is the one place the seed is allowed to supersede an earlier `d`-migration's output. (If the
user would rather keep a single source of truth, the alternative is to rewrite d017's quantity
arrays directly; that edits an already-applied file, so the alignment-migration approach is the
disciplined default.) The seeded-floor test in
`backend/tests/services/inventory_items_service_test.rs` (~lines 181–220) is updated in the same
task to the new numbers + the lots-sum-to-on-hand assertion.

**Roll-up invariants (Tasks 2–3 acceptance):** no BOM lists its own subject; every make asset
owns a BOM or is a priced leaf; every asset is claimed by exactly the BOMs the spec says — no
unintended orphans, no cycles.

---

## §Assets — new assets `ASSET-058 .. ASSET-086` (29)

Conventions reused from d015: **make** ⇒ `category='part_design'`, `procurement_type='make'`,
UOM `EA`, `vendor_id`/`unit_cost` NULL (costed through its BOM). **Purchased** ⇒
`category='order_serialization'`, `procurement_type='buy'`, vendor resolved by name, `unit_cost`
set (or NULL = unpriced). Statuses are existing `asset_status_type` values. Weight/dimensions
filled at implementation (not load-bearing for the demo). **Unpriced purchased leaves** (unit_cost
NULL) are marked ⚠ — there are **4**, all in the engine subtree (decision 3's 3–6 range).

### Vehicle (decision 2)

| Code | Name | Kind | UOM | Vendor | Unit cost | Status |
|---|---|---|---|---|---|---|
| 058 | Rocket | make | EA | — | NULL | released_to_production |

### Engine subtree — in-house turbo-pump fuel-injected (decision 3)

| Code | Name | Kind | UOM | Vendor | Unit cost | Status |
|---|---|---|---|---|---|---|
| 059 | First-Stage Engine | make | EA | — | NULL | released_as_prototype |
| 060 | Engine Frame / Thrust Structure | make | EA | — | NULL | released_to_production |
| 061 | Combustion Chamber | make | EA | — | NULL | released_as_prototype |
| 062 | Nozzle Assembly | make | EA | — | NULL | design_under_review |
| 063 | Turbopump Assembly | make | EA | — | NULL | released_as_prototype |
| 064 | Turbine Wheel | make | EA | — | NULL | design_under_review |
| 065 | Pump Impeller | make | EA | — | NULL | design_under_review |
| 066 | Injector | make | EA | — | NULL | design_under_review |
| 071 | Feed Plumbing / Manifold | make | EA | — | NULL | design_under_review |
| 067 | Gimbal Actuator | buy | EA | McMaster-Carr | 1850.00 | planned_scheduled |
| 068 | Main Fuel Valve | buy | EA | McMaster-Carr | 940.00 | planned_scheduled |
| 069 | Main Oxidizer Valve | buy | EA | McMaster-Carr | 980.00 | planned_scheduled |
| 070 | Ignition System | buy | EA | McMaster-Carr | 320.00 | planned_scheduled |
| 072 | Inconel 718 Alloy Stock | buy | EA | McMaster-Carr | **NULL ⚠** | planned_scheduled |
| 073 | High-Temp Turbine Bearings | buy | EA | McMaster-Carr | **NULL ⚠** | planned_scheduled |
| 074 | Seal / Gasket Kit | buy | EA | McMaster-Carr | **NULL ⚠** | planned_scheduled |
| 075 | Plumbing Fittings Assortment | buy | PK | McMaster-Carr | 76.00 | kitted_allocated |
| 076 | Regenerative Cooling Tubing | buy | FT | McMaster-Carr | 12.40 | kitted_allocated |
| 077 | Turbine Blade Casting | buy | EA | McMaster-Carr | **NULL ⚠** | planned_scheduled |

9 make + 10 purchased (4 unpriced). McMaster-Carr carries the exotic alloys — no new vendor.

### First-stage subtree (decision 4)

| Code | Name | Kind | UOM | Vendor | Unit cost | Status |
|---|---|---|---|---|---|---|
| 078 | First-Stage Assembly | make | EA | — | NULL | released_as_prototype |
| 079 | LOX Tank | make | EA | — | NULL | released_to_production |
| 080 | Fuel Tank | make | EA | — | NULL | released_to_production |
| 081 | Engine Section | make | EA | — | NULL | design_under_review |
| 082 | Grid Fin Assembly | make | EA | — | NULL | design_draft |
| 083 | 2219 Aluminium Alloy Sheet | buy | EA | McMaster-Carr | 210.00 | planned_scheduled |
| 084 | Cryogenic Tank Insulation | buy | EA | McMaster-Carr | 88.00 | planned_scheduled |
| 085 | Titanium Grid Fin Stock | buy | EA | McMaster-Carr | 340.00 | planned_scheduled |
| 086 | Engine Mount Ring | buy | EA | McMaster-Carr | 425.00 | planned_scheduled |

9 assets (5 make + 4 purchased, all priced). **Reuses** `ASSET-024` Stage Separation Nut and
`ASSET-028` Servo Motor in BOM items — never duplicated.

**Code accounting:** 058 (vehicle) + 059–077 (engine, 19) + 078–086 (first stage, 9) = **29 new
assets**, `ASSET-058..086` contiguous, no collision with d015's `019..057`. Under the ~60 split
threshold — no session split needed.

---

## §BOM — 15 new BOMs + the line-item tree

One BOM per new make asset (d015 rule: every make asset owns a BOM or is a priced leaf). BOM
`name` = subject asset name, `version '1.0'`, resolved at insert. `xbom_status_type` per BOM
below. **43 new BOM items.** Reused existing assets (`022`, `024`, `028`, `048`) appear as
children — never re-inserted.

### Tree (parent → children; qty × UOM; level)

```
058 Rocket [active]
├─ 078 First-Stage Assembly ×1 [sub_assembly]
├─ 048 Rocket Upper Stage ×1 [sub_assembly]        ← existing d015 tree, claimed not edited
078 First-Stage Assembly [active]
├─ 079 LOX Tank ×1            [sub_assembly]
├─ 080 Fuel Tank ×1           [sub_assembly]
├─ 081 Engine Section ×1      [sub_assembly]
├─ 082 Grid Fin Assembly ×4   [sub_assembly]        boost-back gear
└─ 024 Stage Separation Nut ×24 [part]              ← reused (d015)
079 LOX Tank [active]
├─ 083 2219 Aluminium Sheet ×3 [part]
└─ 084 Cryogenic Insulation ×1 [part]
080 Fuel Tank [active]
├─ 083 2219 Aluminium Sheet ×3 [part]
└─ 084 Cryogenic Insulation ×1 [part]
081 Engine Section [draft]
├─ 059 First-Stage Engine ×1  [sub_assembly]        ← the in-house turbo-pump engine
├─ 086 Engine Mount Ring ×1   [part]
└─ 083 2219 Aluminium Sheet ×2 [part]
082 Grid Fin Assembly [draft]
├─ 085 Titanium Grid Fin Stock ×2 [part]
└─ 028 Servo Motor SM-220 ×2  [part]                ← reused (d015) as fin hinge actuators
059 First-Stage Engine [approved]
├─ 060 Engine Frame / Thrust Structure ×1 [sub_assembly]
├─ 061 Combustion Chamber ×1  [sub_assembly]
├─ 062 Nozzle Assembly ×1     [sub_assembly]
├─ 063 Turbopump Assembly ×1  [sub_assembly]
├─ 066 Injector ×1            [sub_assembly]
├─ 067 Gimbal Actuator ×1     [part]
├─ 068 Main Fuel Valve ×1     [part]
├─ 069 Main Oxidizer Valve ×1 [part]
├─ 070 Ignition System ×1     [part]
└─ 071 Feed Plumbing / Manifold ×1 [sub_assembly]
060 Engine Frame [active]
├─ 072 Inconel 718 Stock ×2   [part] ⚠ unpriced
└─ 022 Hex Bolt M6 ×4 PK      [part]                ← reused (d015)
061 Combustion Chamber [approved]
├─ 072 Inconel 718 Stock ×1   [part] ⚠ unpriced
└─ 076 Regen Cooling Tubing ×20 FT [part]
062 Nozzle Assembly [draft]
├─ 076 Regen Cooling Tubing ×30 FT [part]
└─ 072 Inconel 718 Stock ×1   [part] ⚠ unpriced
063 Turbopump Assembly [approved]
├─ 064 Turbine Wheel ×1       [sub_assembly]
├─ 065 Pump Impeller ×1       [sub_assembly]
└─ 073 High-Temp Bearings ×2  [part] ⚠ unpriced
064 Turbine Wheel [draft]
├─ 077 Turbine Blade Casting ×1 [part] ⚠ unpriced
└─ 072 Inconel 718 Stock ×1   [part] ⚠ unpriced
065 Pump Impeller [draft]
└─ 072 Inconel 718 Stock ×1   [part] ⚠ unpriced
066 Injector [draft]
├─ 072 Inconel 718 Stock ×1   [part] ⚠ unpriced
└─ 075 Plumbing Fittings ×8 PK [part]
071 Feed Plumbing / Manifold [draft]
├─ 076 Regen Cooling Tubing ×40 FT [part]
├─ 075 Plumbing Fittings ×12 PK [part]
└─ 074 Seal / Gasket Kit ×1   [part] ⚠ unpriced
```

**Invariant check:** 15 make assets (058, 059–066, 071, 078–082) each own exactly one BOM; no BOM
lists its own subject; the only cross-tree claims are `058 → 048` (vehicle claims the existing
upper stage) and reuses of `022/024/028` as leaf parts. No cycles, no orphans among new assets.
All 4 unpriced leaves (072/073/074/077) appear as children, so the engine BOM's roll-up shows a
partial sum + "· 4 unpriced" (or more, counting d015's unpriced leaves under the upper stage).

---

## §Inventory — full-rocket on-hands (decision 6)

**Rules (d017's, re-derived for ONE complete rocket = 058 = 078 first stage + 048 upper stage):**
one inventory row per asset (1:1, `uq_inventory_asset_id`); unpriced ⇒ 0; margin on
fasteners/consumables, none on big-ticket one-offs; make sub-assemblies = 0 (built to order, as in
d017 where only the shallowest bracket was stocked); stocked leaves get lots summing exactly to
on-hand. **The upper-stage-only and factory-station d017 quantities are unchanged** — d017 already
covers one upper stage (now claimed by the vehicle) and the standalone factory station. Only three
shared d015 assets grow, because the new first-stage/engine trees also draw on them.

**New stocked assets (10) — on-hand derived by exploding the §BOM tree for one rocket:**

| Code | Name | Req/rocket | On-hand | Why |
|---|---|---|---|---|
| 083 | 2219 Aluminium Sheet | 8 (3+3+2) | **10** | consumable stock, +margin |
| 085 | Titanium Grid Fin Stock | 8 (4 fins ×2) | **10** | consumable stock, +margin |
| 075 | Plumbing Fittings | 20 PK (8+12) | **24** | consumable, +margin |
| 076 | Regen Cooling Tubing | 90 FT (20+30+40) | **110** | consumable, +margin |
| 084 | Cryogenic Insulation | 2 (1+1) | **2** | per-tank part, exact |
| 067 | Gimbal Actuator | 1 | **1** | big-ticket one-off |
| 068 | Main Fuel Valve | 1 | **1** | big-ticket one-off |
| 069 | Main Oxidizer Valve | 1 | **1** | big-ticket one-off |
| 070 | Ignition System | 1 | **1** | big-ticket one-off |
| 086 | Engine Mount Ring | 1 | **1** | big-ticket one-off |

**New zero-stock assets (19):** the 15 make assets (058, 059–066, 071, 078–082) = 0 (built to
order); the 4 unpriced purchased (072, 073, 074, 077) = 0 (unpriced ⇒ 0, purchase not finalized).
All 19 still get an inventory row (quantity 0); none get lots.

**Shared d015 assets that grow (re-derived for first-stage/engine draw):**

| Code | Name | d017 | New | Added by |
|---|---|---|---|---|
| 022 | Hex Bolt M6 | 60 | **64** | engine frame +4 PK |
| 024 | Stage Separation Nut | 48 | **72** | first stage +24 |
| 028 | Servo Motor SM-220 | 2 | **10** | grid fins +8 |

**Counts after alignment:** stocked assets 25 → **35**; lots 28 → **41** (below). `quantity_allocated`
stays 0 everywhere; no `parent_work_order_id`.

## §Lots

d017 conventions kept: serial-case units at qty 1; **vendor batch (`supplier_lot_number`) on
received stock, none on make stock**; `manufacture_date` set, no `expiration_date`;
`quantity_allocated` 0. New lots extend the `LOT-<abbrev>-<num>` scheme.

**10 new lots (one per new stocked asset):**

| Asset | Lot number | Qty | Plate | Supplier lot |
|---|---|---|---|---|
| 067 | LOT-GMB-0811 | 1 | PLT-GMB-0031 | HW-GMB-1201 |
| 068 | LOT-FVX-0812 | 1 | PLT-FVX-0032 | HW-FVX-1202 |
| 069 | LOT-OVX-0813 | 1 | PLT-OVX-0033 | HW-OVX-1203 |
| 070 | LOT-IGN-0814 | 1 | PLT-IGN-0034 | HW-IGN-1204 |
| 075 | LOT-FIT-0819 | 24 | BIN-FIT-0039 | HW-FIT-1206 |
| 076 | LOT-COO-0820 | 110 | REEL-COO-0040 | RM-COO-3304 |
| 083 | LOT-2219-0815 | 10 | PLT-2219-0035 | RM-2219-3301 |
| 084 | LOT-INS-0816 | 2 | PLT-INS-0036 | RM-INS-3302 |
| 085 | LOT-TIG-0817 | 10 | PLT-TIG-0037 | RM-TIG-3303 |
| 086 | LOT-EMR-0818 | 1 | PLT-EMR-0038 | HW-EMR-1205 |

**3 companion lots for the grown shared assets** (so per-asset lots still sum to on-hand):
022 `LOT-M6-1290` ×4; 024 `LOT-SSN-0922` ×24; 028 `LOT-SM2-0234` ×8. d017's existing 28 lots are
otherwise untouched. **Total lots = 28 + 10 + 3 = 41.** Per asset, lots sum exactly to on-hand
(asserted in the seeded-floor test).

## §Cages (decision 7) — 3 cages + 9 lots, all unassigned

`cages`: `code` (UNIQUE) + `name`. `inventory_lots`: `(cage_id, lot_number)` UNIQUE, **all
unassigned** — no `inventory_items.inventory_lot_id` points at them (the v2 pre-assignment cut
stands; the partial unique index stays untripped). Cage lots **reuse planted lot numbers** (a mix
of d017's 26 and the new 083/085 numbers), so the catalog is coherent with the dataset.

| Cage | Name | Lots (reused numbers) |
|---|---|---|
| CAGE-A1 | Forward bay — structures & fasteners | LOT-24T6-2401, LOT-M6-1188, LOT-2219-0815 |
| CAGE-A2 | Avionics — ESD-controlled | LOT-STM32H7-331, LOT-NUC-0342, LOT-PCBA-0517 |
| CAGE-B1 | Heavy hardware — brackets & big-ticket | LOT-FHB-0007, LOT-MZ1-0002, LOT-TIG-0817 |

9 lots across 3 cages. The Edit-Lot dropdown offers all 9 (unassigned pool) on first use.

## §Test & verification impact

- **Seeded-floor test** (`backend/tests/services/inventory_items_service_test.rs` ~181–220): update
  the hardcoded on-hand numbers for 022/024/028 and the new stocked assets; keep/extend the
  **lots-sum-to-on-hand** assertion (now 41 lots across 35 stocked assets); add the **cage-lot
  exists + unassigned** assertion (Task 5).
- **psql spot counts** (Task 6): assets 39 → **68**; BOMs 10 → **25**; BOM items 38 → **81**;
  inventory rows 39 → **68**; lots 28 → **41**; cages 0 → **3**; cage lots 0 → **9**.
- **Roll-up:** vehicle/first-stage/engine BOMs show rolled-up cost; the engine BOM shows a partial
  sum + "· N unpriced" (4 engine unpriced leaves + any d015 unpriced under the upper stage).

---

**Approval gate:** this spec answers all eight decisions with row-level tables. On approval, Task 2
writes `d20261213_019_seed_engine_subtree.rs` (engine + frame), Task 3 `…_020_…first_stage_vehicle`,
Task 4 `…_021_…inventory_alignment`, Task 5 `…_022_…cages` — each ending with the repo green
(`cargo test` + `npm run build` in the devcontainer), changes uncommitted, and this doc's Status +
the work-breakdown boxes updated. **Open items for the approver:** (a) confirm the on-hand margin
numbers above; (b) confirm reusing `028` servo for grid-fin hinges vs. a dedicated actuator;
(c) confirm no new vendor (McMaster-Carr covers the exotic alloys).