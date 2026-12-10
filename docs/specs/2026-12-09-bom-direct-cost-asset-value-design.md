# Design: direct BOM cost on Edit-BOM; rolled-up cost as the Asset's value

Date: 2026-12-09
Status: approved by the user in conversation ("yup go for it")

## Intent and why

The Edit-BOM page's top-right card showed the recursive subtree roll-up (>$6,869
for Rocket Upper Stage / ASSET-048), which the user read as wrong math. It is not
a bug: `rolled_up_costs()` faithfully computes Σ child roll-up × qty through nested
BOMs (verified against the live dev DB and the 2026-12-08 seed spec's hand table).
The user wants a different figure on that card: the sum of the BOM's own priced
direct rows, Σ quantity × unit_cost (>$596 for this BOM).

The recursive roll-up stays useful, but re-homed as the **Asset's value**:
shown in a panel on the Edit-Asset page and as a chip on each Asset-List row.
Asset value rule (user's words): BOM attached → that BOM's rolled-up cost;
otherwise a purchased item → its unit cost; neither → no value (`—`).

## Goals

- Edit-BOM card: direct sum (priced direct rows) + unpriced hint from direct rows.
- Asset surfaces: Edit-Asset right-column panel + Asset-List green chip, exactly
  the way BOMs used to be listed (`formatMoney(value, unpriced_count)`).
- Rolled-up cost removed from BOM surfaces (BOM list chip, BomPanel rows):
  it is an asset-only metric now.
- Backend stays the single source of truth; frontend renders served keys only.

## Non-goals

- No inventory/stock concept — the schema has none; "count" means
  `xbom_items.quantity`.
- No change to the recursive walk's semantics.
- No wire-key renames: `rolled_up_cost`/`unpriced_count` stay; the card's figures
  are new keys `direct_cost`/`direct_unpriced`.
- No future BOM-tree UI (it would re-serve per-BOM roll-ups from the same walk).

## Approaches considered

1. **Flip `rolled_up_costs` to direct everywhere** — rejected: destroys the roll-up
   the Asset surfaces (and the future tree UI) need; one metric would vanish.
2. **Additive direct field on the card, roll-up kept on every BOM surface** —
   rejected by the user: the rolled-up figure should only appear on Assets.
3. **Chosen:** direct fields for the Edit-BOM card; new `asset_values()` for the
   Asset surfaces; chips removed from BOM surfaces.

## Decisions (user)

| Question | Decision |
|---|---|
| Direct sum scope | Edit-BOM page only, nowhere else |
| Rolled-up scope | Asset surfaces only; BOM attached → roll-up, purchased → unit cost, neither → `—` |
| Asset-List presentation | green chip "exactly how BOMs are listed" |
| Edit-Asset presentation | new panel in the right column (above the BOM list); BOM rows lose their cost chips |

## How (builder discretion within the approved shape)

- `backend/src/services/xboms_service.rs`: add `direct_cost: Decimal` +
  `direct_unpriced: usize` to `RolledUpCost`; compute in the same per-BOM preload
  loop (priced component → `direct_cost += unit_cost × qty`; component NULL or
  unpriced → `direct_unpriced += 1`); new `pub async fn asset_values(db)` →
  `HashMap<i32, RolledUpCost>`: BOM-owning assets take their BOM's rolled-up
  entry, else `unit_cost` → `{ total, unpriced 0 }`, else omit the key. Doc
  comments updated to the new semantics.
- `backend/src/api/xboms.rs`: insert `direct_cost`/`direct_unpriced` beside the
  existing keys in `get_xboms` and `get_xbom_by_id` enrichment (keys omitted on
  roll-up error, same pattern).
- `backend/src/api/assets.rs`: enrich list + by-id rows with
  `rolled_up_cost`/`unpriced_count` from `asset_values`, same graceful-degradation
  pattern as the existing per-row enrichment.
- `frontend/src/pages/XBomItem.tsx`: prop type gains the two direct keys; card
  renders `formatMoney(bom.direct_cost, bom.direct_unpriced)`; label
  "Rolled-up Cost" → "Items Cost"; hint line uses `direct_unpriced`.
- `frontend/src/pages/BOMManagement.tsx`: remove the green chip span from the
  name cell (keep the item count); drop the `formatMoney` import if unused.
- `frontend/src/pages/Assets.tsx`: Asset list rows gain the green chip;
  Edit-Asset right column gains a "Rolled-up Cost" panel above `BomPanel`
  (Status-card styling from XBomItem.tsx ~589-601); BomPanel BOM rows lose their
  chips.
- `frontend/src/utils/money.ts`: comment-only updates.
- Tests (`backend/tests/services/xboms_service_test.rs`): extend
  `test_rolled_up_costs` with direct assertions (top → 20/2, sub → 15/2); new
  `test_asset_values` (BOM asset → fixture subtree total 35; purchased asset →
  unit cost; unpriced-no-BOM asset → key absent).

## Verification

```bash
docker exec crucible-dev-container sh -c "cd /workspace/backend && cargo test"
docker exec crucible-dev-container sh -c "cd /workspace/frontend && npm run build"
```

Plus the CLAUDE.md reindex step after edits.