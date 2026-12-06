# McMaster-Carr Product-Data Fetching — Research Brief (handoff)

Goal: when a user pastes a McMaster-Carr product link into the Add-Asset
wizard's Buy flow (e.g. `https://www.mcmaster.com/96659A116/`), fetch the
item's real details (name, cost, dimensions, weight, UOM, CAD/image links)
instead of asking for manual entry. Focus on McMaster first; Amazon/NewEgg
have no public product APIs and stay deferred.

## Current state (already shipped, deployed)

- `assets` table has `product_url TEXT` and `unit_cost DECIMAL(20,10)`
  (migration `m20261206_007_asset_wizard_fields` — applied to the cluster).
- Wizard Buy flow: `frontend/src/pages/AddAssetWizard.tsx` captures the
  pasted link + manual unit cost/dims/weight; COTS vendor list lives in
  `frontend/src/constants/vendorSites.ts` (McMaster-Carr entry has
  `siteUrl` + `searchUrl`).
- Backend: `backend/src/api/assets.rs` validates `productUrl` (http/https)
  on create/update; vendors are seeded (McMaster-Carr id per
  `d20261206_008_seed_cots_vendors`).
- The manual-entry fields remain the fallback; fetching should pre-fill them,
  never replace user correction.

## Research questions for the new session

1. **Official API** — locate the McMaster-Carr REST API docs (try
   mcmaster.com's site footer / "Developer" or "API" pages; search
   "McMaster-Carr REST API"). Confirm:
   - Base URL and endpoints (product lookup by part number? search? pricing?
     CAD models?).
   - Auth scheme: API key vs OAuth2 client-credentials; how to obtain
     credentials (application form? business account required? approval
     time/cost?).
   - Rate limits, caching clauses in the ToS.
2. **Part number extraction** — the URL path segment is the part number
   (`96659A116`). Verify the pattern (commonly `\d{5}A\d{3}`, but variants
   exist) and whether alternate URL shapes exist (slug-style
   `/products/<slug>/<part>/`, query params, redirects). Decide the regex +
   where parsing lives (backend, so the browser never talks to McMaster).
3. **Data mapping** — which API fields map to: asset `name`, `unit_cost`
   (watch for volume price tiers / price-per-UOM), `dimensions`, `weight`,
   `unit_of_measure_id` (match against our UOM table seeds: EA, BX, PK, …),
   plus optional CAD download / image URL (could feed the existing
   `cad_drawing` BLOB later — ask, don't auto-store big files).
4. **Fallbacks if API access is gated** — page metadata (JSON-LD/OpenGraph),
   or keep manual entry with a "verified link" chip. McMaster blocks
   scraping aggressively; do not build a scraper.

## What Shuvo needs to obtain (user action items)

- A McMaster-Carr account (business account preferred) and to apply for
  API/developer access — expect an approval process; ask how long.
- The issued credentials → store as backend env vars/secrets
  (e.g. `MCMASTER_API_KEY` or `MCMASTER_CLIENT_ID`/`MCMASTER_CLIENT_SECRET`);
  never in git, never sent to the browser. Backend already reads config via
  env (`DATABASE_URL` pattern in `backend/src/main.rs` / `server.rs`).
- 2–3 real test part numbers/URLs (96659A116 is one).

## Planned integration sketch (after research)

- **Backend**: new service + route, e.g. `GET
  /api/vendors/mcmaster/product?url=<paste>` → parse part number → call
  McMaster API server-side with auth → return normalized JSON
  `{ partNumber, name, unitCost, dimensions, weight, uomCode, cadUrl?,
  imageUrl? }`. Errors (not found / no access) map to clean 4xx messages
  the wizard can show.
- **Frontend**: in the wizard's Buy step, a "Fetch details" button next to
  the product link input (enabled for McMaster + valid URL) → auto-fills
  cost/dims/weight/UOM (still editable), with a "via McMaster API" chip.
- **Caching**: fetch-on-demand at creation time is enough for v1; the values
  land in existing asset columns. No new tables needed unless we decide to
  store fetched specs for existing assets later.
- Amazon/NewEgg: revisit only if they expose product APIs or an affiliate
  product API with approval.

## Status

Migrations applied and deployed; wizard live. This brief = starting point.
