# Add Asset Wizard — Implementation Plan

Feature spec: `docs/add-asset-wizard.md`. This plan covers the schema, backend, and
frontend work needed to replace the old New-Asset form with a step-based Add-Asset
wizard supporting **Make** and **Buy** assets (Outsource is intentionally out of scope).

## Current state

- `assets` table already has `procurement_type` (`make` | `buy` | `outsource`),
  `vendor_id` (FK → `vendors`), `category`, `status`, `weight`, `dimensions`,
  `unit_of_measure_id`.
- `POST /api/assets` validates that Buy/Outsource requires `vendor_id`.
- Frontend `Assets.tsx` renders a flat `AssetForm` for both create and edit.
- `vendors` table is seeded with 10 generic vendors; Amazon / NewEgg / McMaster-Carr
  are not present.
- `xboms` (BOMs) already support an `asset_id` link on create/update.

## Phase 1 — Database (backend migrations)

1. **Schema migration `m20261206_007_asset_wizard_fields`** — add four columns to
   `assets` (idempotent `ADD COLUMN IF NOT EXISTS`, raw SQL per repo convention):
   - `cad_drawing BYTEA` — CAD drawing binary (Make flow; the "drawings BLOB"
     the spec asks for).
   - `cad_drawing_filename VARCHAR(255)` — original file name for download/UI.
   - `unit_cost DECIMAL(20,10)` — purchased item cost (Buy flow).
   - `product_url TEXT` — vendor product link pasted back into the wizard (Buy flow).
   `down()` drops all four columns.
2. **Data migration `d20261206_008_seed_cots_vendors`** — idempotently seed the
   three COTS vendors from the spec (Amazon, NewEgg, McMaster-Carr) into
   `vendors` (approved = true). `down()` only removes them when no asset
   references them (FK is `ON DELETE CASCADE`, so blind deletes are unsafe).

## Phase 2 — Backend (model / service / API)

3. **`Cargo.toml`** — add `base64 = "0.22"` (CAD drawings travel as base64 in the
   JSON body; avoids pulling in actix-multipart and keeps the API JSON-only).
4. **`models/assets.rs`** — add the four fields to `Model` (blob annotated
   `#[serde(skip_serializing)]` so list/detail responses never carry megabytes of
   binary) and to the `CreateAsset` / `UpdateAsset` helper structs.
5. **`services/assets_service.rs`**
   - Handle the new fields in `update_asset`.
   - New `get_asset_drawing(db, id)` returning `Option<(Vec<u8>, filename)>`.
6. **`api/assets.rs`**
   - `create_asset` / `update_asset`: parse `cadDrawing` (base64, data-URL prefix
     tolerated), `cadDrawingFilename`, `unitCost` (number or string),
     `productUrl` (must be http/https when present). Bad base64 → 400.
   - POST `/api/assets` and PUT `/api/assets/{id}` registered as `web::resource`s
     with a 10 MiB `JsonConfig` limit (default 256 KiB would reject CAD files).
   - New `GET /api/assets/{id}/drawing` → raw bytes with `Content-Disposition`.
   - camelCase mappings for the new fields on GET responses
     (`cadDrawingFilename`, `unitCost`, `productUrl`).

## Phase 3 — Frontend

7. **`constants/vendorSites.ts`** — the three COTS vendors from the spec with
   their storefront + search URLs (used for "shop around" deep links).
8. **`types/index.ts`** — extend `AssetFull` with `unitCost`, `productUrl`,
   `cadDrawingFilename`.
9. **New `pages/AddAssetWizard.tsx`** — the wizard itself:
   - **Step 1 — Asset type:** radio cards Make / Buy; Outsource shown but disabled
     ("requires the external-vendors module — planned").
   - **Make path:**
     - *Details:* Asset Code*, Name*, Description, CAD drawing upload (≤10 MiB,
       base64), optional Weight/Dimensions, Unit of Measure* (default EA).
       Category auto-set to `part_design`, status auto-set to `design_draft`
       (shown as read-only notes). Info banner: CAD metadata auto-population of
       weight/dimensions is roadmap (spec item 2.d research).
     - *BOM:* Skip | Link an existing BOM (dropdown) | Create a new BOM
       (navigates to `/boms/new?asset_id=…` after the asset is created).
   - **Buy path:**
     - *Vendor & product:* search box filtering the vendor list (Amazon, NewEgg,
       McMaster-Carr); select a vendor → "Open {vendor}" button (new tab) →
       paste the product link back in.
     - *Item details:* Asset Code*, Name*, Unit Cost*, optional Weight/Dimensions,
       UOM* (auto-fill from vendor data is roadmap — spec item 5 research).
   - **Review:** full summary of everything captured + Create button. On success,
     link/patch the BOM per the Make choice, then return to the list.
   - Vendor IDs: match the COTS vendor against the `vendors` table by name; if
     absent, create it on submit so the `vendor_id` requirement is always met.
10. **`pages/Assets.tsx`** — "New Asset" opens the wizard; the old create form is
    removed (`AssetForm` becomes edit-only).
11. **`pages/BOMManagement.tsx`** — `XBomCreateForm` reads `?asset_id=` from the
    URL, links the new BOM to that asset, and shows a banner saying so.

## Phase 4 — Verification

12. Backend: `cargo check` + `cargo test` in the devcontainer (testcontainers
    Postgres where available).
13. Frontend: `npm run build` (tsc + vite) in the devcontainer.
14. Apply migrations against the dev cluster if reachable; otherwise document.

## Out of scope (per spec)

- Outsource flow (needs the external-vendors table/module).
- Automated vendor product-data scraping / XML feeds (research item; the wizard
  captures the product URL and manual dimensions/cost for now).
- CAD metadata parsing for automatic weight/dimensions (research item).

## Post-implementation notes

- **Validation bug fixed en route:** `POST /api/assets` was supposed to reject
  Buy/Outsource assets without a `vendor_id`, but a missing `vendor_id` key
  parsed to `ActiveValue::NotSet` while the check only matched
  `ActiveValue::Set(None)` — so vendor-less Buy assets were silently accepted.
  Create now rejects both shapes (422). The PUT path is unchanged: an explicit
  `vendor_id: null` is indistinguishable from an omitted key (both become
  `NotSet`, and the service skips `NotSet` fields), so a Buy asset's vendor can
  never be cleared through the API.
- **Payload limit math:** drawings are capped at 10 MiB of binary client-side;
  base64 inflates that ~37%, so the backend JSON body limit for asset
  create/update is 14 MiB.
- **Verification performed:** full `cargo test` suite (99 tests, each spinning
  a fresh Postgres and running all migrations — this exercised both new
  migrations), `npm run build` (tsc + vite), plus a live smoke test against a
  throwaway Postgres: migrations applied, server booted, Make asset created
  with a base64 CAD drawing, drawing downloaded byte-identical via
  `GET /api/assets/{id}/drawing`, Buy asset created with vendor/cost/link,
  validation matrix (422/400 paths) confirmed, and BOM↔asset linking via
  `PUT /api/xboms/{id}` confirmed.

## Deploying

Apply the new migrations against the dev cluster database:

```sh
docker exec crucible-dev-container sh -c \
  "cd /workspace/backend && cargo run --bin migrate up"
```

(uses `DATABASE_URL` / `POSTGRES_*` env, falling back to the
`crucible-postgresql-svc` defaults). The backend and frontend then need a
normal rebuild/redeploy as usual.
