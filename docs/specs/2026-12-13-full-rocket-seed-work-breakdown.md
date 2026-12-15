# Work Breakdown — Full-Rocket Seed + Cage Seed (session-sized tasks)

**Date:** 2026-12-13 · **Branch:** `feature/seed-inventory-cage-data`
**Status 2026-12-13: Tasks 1–5 DONE; Task 6's automated verification DONE — the manual UI pass stands with the user. Task 2 `d20261213_019_seed_engine_subtree` (19 engine assets, 9 BOMs, 27 items); Task 3 `d20261213_020_seed_first_stage_vehicle` (vehicle 058 + first stage 078–086, 6 BOMs, 16 items — claims upper stage 048 + engine 059); Task 4 `d20261213_021_seed_inventory_alignment` (raises 10 new-stocked + 3 shared on-hands, plants 13 lots so per-asset lots sum to on-hand — 35 stocked / 41 lots); Task 5 `d20261213_022_seed_cages` (3 cages + 9 unassigned cage lots reusing planted lot numbers; the seeded-floor test asserts the catalog exists, stays unassigned, and reuses numbers the ledger plants). Task 6 verified on a throwaway `postgres:16`: full `up` matches the dataset spec (assets 68 / BOMs 25 / BOM items 81 / inventory 68 / lots 41 / cages 3 / cage lots 9; zero lots-sum mismatches, zero allocations, zero cage-lot assignments) and one `down` cleans the chain; `cargo test` 116 passed; `npm run build` green; live API spot checks — `/api/cages` 3, `/api/inventory-lots` 9, `/api/inventory` 68, `/api/xboms` 25, vehicle roll-up 21,414.50 = first stage 14,546.00 + upper stage 6,868.50. Changes uncommitted (house rule).**

Companion to [2026-12-12-cage-lots-design.md](2026-12-12-cage-lots-design.md) — the SSOT
whose §9 defers this work ("data seeding done properly" + the cage/lots seed folded in).
This document tracks **only the task breakdown**; the design doc holds the feature's design,
wire contract, and environment gotchas.

This is the plan §9 waited for: the deferred "data seeding done properly" — the full-rocket
dataset (first stage, the in-house turbo-pump fuel-injected engine, engine frames, vehicle
stack) plus the deferred cage/lots seed (originally specced as d019), folded in so cage-lot
numbers stay coherent with the new dataset. Each task below is **one session**: a session
ends with the repo green (`cargo test` + `npm run build`), changes uncommitted unless the
user asks (house rule), and this document's **Status** line updated (Task 6 also updates the
design doc's).

Legend: `[ ]` todo · `[~]` in progress · `[x]` done

**Current state the tasks build on (verified 2026-12-13):**

- Seed: `d20261208_015` plants 39 assets (`ASSET-019..057`; 29 purchased + 10 make),
  10 BOMs, 38 BOM items — a rocket **upper stage** (with fairing + interstage) and a
  **factory-floor control station** as two top-level trees; 15 unpriced (5 purchased
  "purchase not finalized" + 10 make assemblies). `d20261212_017` seeds one `inventory`
  row per asset (most read 0; on-hand covers building one upper stage + one factory
  station), and the 25 stocked assets carry 28 lots that sum exactly to on-hand per asset;
  `ASSET-050` is the only stocked make asset (=6); `quantity_allocated` is 0 everywhere.
- Schema: migrations run through `m20261212_018` (cages, inventory_lots,
  `inventory_items.inventory_lot_id` + its partial unique index). **Next free number: 019.**
- The cage catalog is **empty** — the Cages page is its creation path until Task 5 lands.
- House seed discipline (d015/d017): const arrays + `exec_raw_sql`, resolve by
  code/lot-number (never hardcoded ids), `ON CONFLICT DO NOTHING`, idempotent, `down()`
  enumerates exactly what it inserted; schema-before-data is enforced by the `Migrator`
  list order in `migration/mod.rs`, not by the numbers.
- Environment gotchas: design doc §10 (devcontainer `sh -c` + `/workspace` form; no ENUM
  columns; reindex after edits; gate hooks need a qdrant-find before Read).

### Task 1 — Full-rocket dataset spec `[x]` *(design only, no code — spec approved by the user 2026-12-13)*

**Goal:** the row-level dataset spec Tasks 2–5 implement — appended to this document (or a
companion dataset-spec doc linked from here). One session of enumeration and judgment; no
migration is written.

**Decisions to settle (the spec answers each with a recommendation):**

1. **Extend vs replace.** Recommend **extend** — keep `ASSET-019..057` and d015's
   reconciliation intact; new assets start at `ASSET-058`. Replacing would re-run the whole
   inventory story and the seeded-floor test numbers for no gain.
2. **Vehicle level.** Does a top-level "Rocket" BOM claim the first stage and the upper
   stage (making "full rocket" real in the genealogy + BOM UI), or do the trees stay
   standalone as today? Recommend one vehicle BOM; the upper stage becomes a claimed child
   via a new `xbom_items` row (an insert, not an edit of d015).
3. **Engine subtree** (in-house turbo-pump fuel-injected): engine assembly (make),
   combustion chamber, nozzle, turbopump (turbine + pump/impeller), injector, gimbal
   actuator, engine frame / thrust structure (make), fuel + oxidizer valves, ignition
   system, plumbing/manifold; purchased children (exotic-alloy stock, bearings, seals,
   fittings…). Choose 3–6 unpriced leaves so the partial-sum + "· N unpriced" hint keeps
   being exercised (d015 rule: unpriced ⇒ 0 on hand).
4. **First-stage subtree:** first-stage assembly (make), LOX tank, fuel tank, engine
   section, separation hardware (reuse `ASSET-024` Stage Separation Nut where the tree
   allows), plus any boost-back gear; the existing upper stage / fairing / interstage stay
   as-is above it.
5. **Codes, UOMs, vendors, categories:** enumerate every new asset (`ASSET-058+`); reuse
   existing UOMs, vendors (check the d001/d008 seeds), and asset categories/statuses — no
   frontend constants (`ASSET_CATEGORIES` etc.) should need changing; add a vendor only if
   the engine genuinely needs one.
6. **Inventory story.** Recommend **additive** — d017's on-hand numbers stay as they are
   (one upper stage + one factory station); new assets get rows under the same rules
   (unpriced ⇒ 0; no margin on big-ticket one-offs; stocked leaves get lots summing
   exactly to on-hand). The alternative — re-deriving every on-hand to cover one *full
   rocket* — means UPDATEing already-applied seed rows and rewriting test numbers; only
   take it if the user wants the "build one full rocket" story.
7. **Lot numbers + cage layout:** which seeded lot numbers the cage lots reuse (design doc
   §9: ~3 cages `CAGE-A1`/`CAGE-A2`/`CAGE-B1` + ~8–10 lots, all **unassigned** — the v2
   pre-assignment cut stands unless the user asks for it); extend the counts if the new
   dataset stocks more lots.
8. **Migration plan:** filenames, numbers (from 019 up), and `Migrator` list order for
   Tasks 2–5.

**Acceptance:** row-level tables (assets, BOM items, inventory, lots, cages) with the
eight decisions answered; the user approves before Task 2 starts. If the tree balloons
past ~60 new assets, split the engine / first-stage detail into its own session before
implementing.

### Task 2 — Seed migration: engine + engine-frame subtree `[x]`

**Goal:** the reseed's first migration — engine + frame assets, BOM, BOM items.
**Scope:** new `backend/src/migration/d<date>_0NN_seed_<name>.rs` (number/name per Task 1)
in d015's const-array + `exec_raw_sql` discipline; registered in `migration/mod.rs` (data
list, after the existing d-migrations). No model/API/frontend changes — the seed flows
through existing tables.
**Acceptance:** `docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"`
green (migrations run inside every test DB, proving the seed end-to-end); fresh-DB psql
spot counts match the spec; `down()` deletes exactly the enumerated codes; roll-up invariants
hold (no BOM lists its own subject; every make asset owns a BOM or is a priced leaf).

### Task 3 — Seed migration: first stage + vehicle integration `[x]`

**Goal:** the first-stage subtree + the vehicle-level BOM per Task 1 decision 2 (if chosen:
claims the first stage and the existing upper stage; the factory-floor station stays
standalone).
**Scope:** one more d-migration (next number), same discipline; coherence with the existing
interstage/separation assets (reuse, never duplicate). If Task 1's spec comes out small
(fewer than ~25 new assets), Tasks 2+3 may merge into one session/migration instead.
**Acceptance:** as Task 2, plus the genealogy-relevant invariant: every asset is claimed by
exactly the BOMs the spec says — no unintended orphans, no cycles.

### Task 4 — Inventory + lots alignment `[x]`

**Goal:** inventory rows + lots for every new asset, per Task 1 decision 6.
**Scope:** one d-migration extending d017's rules (one row per asset; on-hand follows the
build story; unpriced ⇒ 0; stocked leaves get lots summing exactly to on-hand; plates /
lot numbers / serials per d017's conventions — serial-case units at quantity 1, vendor
batch on received stock and none on make stock, `manufacture_date` set, no `expiration_date`,
`quantity_allocated` 0). If decision 6 chose the "full-rocket story", this task also
UPDATEs the d017 rows.
**Tests:** extend the seeded-floor test in
`backend/tests/services/inventory_items_service_test.rs` (~lines 181–220) for the new
numbers and attributes — the design doc's Step-5 deferral note anticipated exactly this.
**Acceptance:** cargo test green including the lots-sum-to-on-hand assertion; psql: per
asset, lots sum to on-hand for every stocked asset.

### Task 5 — Cage + cage-lot seed (the "d019" the design doc's §9 reserved) `[x]`

**Goal:** the deferred cage seed, folded into the reseed (design doc §9): ~3 cages + the
lot catalog per Task 1 decision 7, **all unassigned**.
**Scope:** one d-migration — idempotent, `ON CONFLICT DO NOTHING`, cages resolved by code,
lots by `(cage_id, lot_number)`, never hardcoded ids; `down()` enumerates. The partial
unique index on `inventory_items.inventory_lot_id` stays untouched (seeded cage lots must
not be assigned).
**Tests:** extend the seeded-floor test: the seeded cage lots exist, are unassigned, and
lots-sum-to-on-hand still holds (the design doc's Step-5 deferral note).
**Acceptance:** cargo test green; `/api/cages` + `/api/inventory-lots` return the seeded
rows; the Cages page renders the catalog on first paint; the Edit-Lot dropdown offers them
(unassigned pool).

> **Amended 2026-12-14** (user: "make sure all purchased parts have a cage and a lot
> assigned", then "scale down the number of Lots and then have multiple Assets per Lot, so
> that there is less number of cages (3-4)"): `d20261213_022` ships as **4 cages + 12 bins**
> — a bin is a physical container holding several part numbers, not one tray per lot number
> `d017`/`d021` plant — and `d20261214_025` assigns all 41 ledger rows by **asset code**,
> since an item's own lot number is the vendor's batch (one per receipt) and cannot key a
> shared bin. The "all unassigned" goal above, the "must not be assigned" scope note (that
> partial unique index was dropped outright by `m20261214_024`), and the seeded-floor test's
> unassigned expectation are all superseded; the test now asserts every lot record *is*
> assigned and that every bin holds stock from more than one asset.

### Task 6 — End-to-end verification, manual pass, close-out `[~]` *(automated verification + doc close-out done; the manual UI pass stands with the user)*

**Goal:** prove the whole reseed on a fresh database and close the documents.
**Scope:**

- Throwaway `postgres:16` (the remaining-work §4 precedent): `cargo run --bin migrate -- up`
  then `down` — clean both ways; psql spot counts (assets, BOMs, items, inventory, lots,
  cages).
- Full `cargo test` + `npm run build` (no frontend code changes expected — the seed flows
  through the existing pages).
- Live API spot checks: `/api/xboms` totals + unpriced counts for the new BOMs
  (vehicle / first stage / engine), `/api/inventory`, `/api/cages`, `/api/inventory-lots`.
- Manual UI pass (user): genealogy shows the vehicle tree + the On Hand column; BOM-list
  cost chips; the Inventory page's new rows; `/cages`' seeded catalog; the Edit-Lot
  assignment flow demos on first use (design doc §2, v2 cut). This also clears the two
  carried manual passes: the design doc's §7 manual pass and
  `2026-12-08-rocket-factory-remaining-work.md` §4.
- Reindex Qdrant after the doc/migration edits (design doc §7); update this document's
  **Status** line and the design doc's; tick the task boxes.

**Acceptance:** every box ticked; the Status lines reflect the shipped state.

**Session hygiene (all tasks):** end each session with the repo green and this document's
boxes/Status updated; leave changes uncommitted unless the user asks for a commit; reindex
after file edits — note the 2026-12-09 SDD ledger recorded indexer DNS failures; if a
reindex fails, `qdrant-find` still serves and the gates clear, and the index stays stale
until the container network recovers.
