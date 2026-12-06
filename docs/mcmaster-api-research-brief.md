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

## Research findings (2026-12-06 session)

All four research questions answered via direct investigation of mcmaster.com.

### Q1 — Official API: it exists and is documented

- Docs: <https://www.mcmaster.com/help/api/> — "McMaster-Carr Product Information
  API", a server-rendered page linked from the site footer, marked **Last updated
  11/13/25**.
- Base URL: `https://api.mcmaster.com` (DNS confirmed; **mTLS enforced at the TLS
  layer** — handshake fails without the client certificate; verified 2026-12-06).
- Auth: McMaster issues a **client certificate + password** per approved customer.
  `POST /v1/login` `{UserName, Password}` → `AuthToken` Bearer token valid ~24 h
  (multiple concurrent tokens allowed; voided on logout).
- Endpoints:

  | Method | Path | Purpose |
  |---|---|---|
  | POST | `/v1/login` | obtain Bearer token |
  | POST | `/v1/logout` | expire the token |
  | PUT | `/v1/products` | **subscribe** to a product (required before any data read) — body `{"URL":"https://mcmaster.com/<part>"}` — and it *returns the product record* |
  | DELETE | `/v1/products` | unsubscribe |
  | GET | `/v1/products/<part>` | product info |
  | GET | `/v1/products/<part>/price` | price tiers `[{Amount, MinimumQuantity, UnitOfMeasure}]` |
  | GET | `/v1/images/<path>` | product image (relative path from `Links[]`) |
  | GET | `/v1/cad/<path>` | CAD file (rate-limited) |
  | GET | `/v1/datasheets/<path>` | datasheet |

- Access: **approved customers only** — contact **eprocurement@mcmaster.com** to
  begin integration (confirmed by the live `/eprocurement` page: a dedicated
  eProcurement team walks customers through implementation and testing; there is
  no self-service portal — the mTLS cert is issued by McMaster). The Postman
  collection referenced in the docs downloads without auth at
  <https://www.mcmaster.com/help/api/McMaster-Carr_Product_Info.postman_collection.json>
  (verified 2026-12-06; same 9 endpoints, no extra secrets).
- Limits: caps on **total subscriptions** and **adds per day** (numbers not
  published — ask); bandwidth-heavy endpoints (CAD) rate-limited. Error envelope
  `{ErrorCode, ErrorMessage, ErrorDescription}`; notable codes: 401 `LOGIN_FAILED` /
  "account not authorized", 403 `EXPIRED_AUTHORIZATION_TOKEN` /
  `NOT_SUBSCRIBED_TO_PRODUCT`, 400 "Invalid part number".
- robots.txt explicitly blocks AI-training and data-collection crawlers — validates
  the brief's "do not build a scraper" stance.

### Q2 — Part number extraction: verified

- Canonical shape `https://www.mcmaster.com/<PARTNUMBER>`; http→https and no-www→www
  are 301s; trailing slash optional.
- Real part numbers (sitemaps + doc examples): `96659A116`, `4936K451`, `1149A81`,
  `15185A41`, `1204K32`, `27075T72`, `2901A508` — middle letter codes include **A,
  K, T**, not just A. Pattern: `^\d{3,5}[A-Z]{1,2}\d{2,4}$`.
- Category pages share the single-segment URL shape with slugs
  (`/1"-square-drive-handles`) — the parser rejects those; McMaster also validates
  server-side.
- Parsing lives in the backend (`parse_part_number` in
  `backend/src/services/mcmaster_service.rs`): strips scheme/www/query/fragment,
  upper-cases, accepts bare part numbers and legacy multi-segment paths, rejects
  non-mcmaster.com hosts. Note: **mcmaster.ca is McMaster University, not the
  vendor** — explicitly rejected.

### Q3 — Data mapping (from the docs' example payloads)

| API field | Asset field | Notes |
|---|---|---|
| `DetailDescription` | `name` | falls back to `FamilyDescription`, then part number |
| price tier `Amount` (qty-1, else lowest tier) | `unit_cost` | tier info surfaced as `unitCostMinimumQuantity` |
| price tier `UnitOfMeasure` ("Each") | `unit_of_measure_id` | mapped to seed codes (EA, BX, PK, CT, PL, KG, LB, G, MT, M, FT, IN, MM, L, ML); unknown → leave manual selection |
| `Specifications[]` dimension-like attributes | `dimensions` | fuzzy match length/width/height/diameter/depth/thickness/thread — the API does **not** publish its attribute vocabulary; confirm once credentials exist |
| `Specifications[]` "Weight" | `weight` | raw value (e.g. "2.5 lb"); wizard extracts the leading number |
| `ProductStatus` / `SuggestedProduct` | (warning) | wizard shows a discontinued banner + suggested-replacement link |
| `Links[]` Image / 2-D DWG / 3-D STEP / Datasheet | (links only) | relative API paths; images proxied through the backend; **CAD files never auto-downloaded** (rate-limited; ask first) |

### Q4 — Fallback: page metadata is a dead end

Product URLs all serve the identical ~160 KB JS SPA shell — **no JSON-LD**, and
OpenGraph tags are site-wide generics only; even a Googlebot-UA fetch returned an
empty body. So if API access is delayed, manual entry (current behavior) is the
only fallback. No scraping (also against their robots.txt/ToS posture).

## Implementation status (2026-12-06)

Built end-to-end, gated on credentials:

- **Backend** (`backend/src/services/mcmaster_service.rs`, `backend/src/api/mcmaster.rs`):
  - `GET /api/vendors/mcmaster/product?url=<paste>` → normalized JSON
    `{partNumber, name, unitCost, dimensions, weight, uomCode, imagePath, cadLinks,
    productStatus, suggestedPartNumber, …}`.
  - `GET /api/vendors/mcmaster/image?path=<relative>` → backend-proxied image
    (the browser can't call the mTLS-gated API directly).
  - Flow: cached login token (refresh on expiry/403) → `PUT /v1/products`
    (subscribe + read) → `GET .../price` (best-effort) → normalize →
    **DELETE subscription** by default (`MCMASTER_KEEP_SUBSCRIPTIONS=true` keeps
    them, for a future spec-sync feature).
  - Error mapping: not-configured → 503 with human message; bad URL/part → 400;
    unknown part → 404; credentials rejected → 502; upstream failures → 502.
  - 16 unit tests (parser shapes, price-tier selection, the docs' example
    payloads, UOM mapping, config validation); no network in tests.
- **Frontend** (`AddAssetWizard.tsx`, `services/api.ts`): "Fetch details" button on
  the Buy step (McMaster + valid URL) → pre-fills name (if empty) / cost /
  dimensions / weight / UOM (all editable), "via McMaster API" chip with
  part/status/cost + thumbnail, discontinued warning with suggested replacement,
  inline errors (the 503 message guides to manual entry).
- **Deployment** (`deployment/base/backend-deployment.yaml`): optional `mcmaster-api`
  secret refs (username / password / client-cert / client-key) +
  `MCMASTER_KEEP_SUBSCRIPTIONS=false`. Feature stays off until the secret exists;
  see `deployment/README.md` § "McMaster-Carr API Credentials".
- Like all current routes, these endpoints are **unauthenticated** — internal
  auth/RBAC is a planned feature and should gate them before production hardening.

### Subscription-policy rationale

The caps live on McMaster's side, tied to the API account — not the cluster, so
redeploys don't reset or double-count. Subscribe-and-keep would consume the
*total-subscription* cap permanently per unique part; delete-after-fetch keeps the
total near zero and spends one *daily-add* per fetch. Default: delete-after-fetch.

## Remaining user action items (concrete)

> 📋 Standalone action checklist (email draft + onboarding runbook):
> **[`mcmaster-onboarding.md`](mcmaster-onboarding.md)** — use that one day-to-day.

### 1. Send the access-request email (ready to paste)

To: **eprocurement@mcmaster.com**

> Subject: Product Information API — integration access request
>
> Hello,
>
> I'd like to request access to the McMaster-Carr Product Information API
> (docs: https://www.mcmaster.com/help/api/).
>
> We are [COMPANY — one-liner, e.g. "a small manufacturing/engineering shop"].
> Our McMaster account: [ACCOUNT NUMBER / contact name, email, phone].
>
> Use case: our internal asset-management system pulls COTS (buy-flow) parts in
> automatically. When a purchased item is registered, the user pastes their
> McMaster product link and we import the part name, price, dimensions, weight,
> and CAD/image links instead of transcribing them. Expected volume is low —
> roughly [N] product lookups per day.
>
> Could you advise on:
> 1. The approval process and typical timeline?
> 2. Is there any fee for API access, or is it included with a business account?
> 3. What is issued — client certificate + private key (PEM?) plus a username
>    and password? Is the certificate bound to our account ID?
> 4. Our account's limits on total product subscriptions and adds per day?
> 5. Any rate limits on the image / CAD / datasheet endpoints?
> 6. Anything we need to set up on our side before integration begins?
>
> We're happy to work with your integration team through implementation and
> testing, as described on the eProcurement page.
>
> Thanks,
> [SHIVO — name, company, phone]

### 2. Onboarding runbook — when credentials arrive

```bash
# a) If issued as .p12/.pfx, convert to PEM first:
openssl pkcs12 -in mcmaster.p12 -clcerts -nokeys -out client-cert.pem   # cert
openssl pkcs12 -in mcmaster.p12 -nocerts -nodes  -out client-key.pem    # key
# (If they send a combined cert+key bundle, skip conversion and use it as-is —
#  the backend accepts a bundle in the client-cert slot with no separate key.)

# b) Create the secret (in the namespace deploy.sh targets):
kubectl create secret generic mcmaster-api \
  --from-literal=username='<issued username>' \
  --from-literal=password='<issued password>' \
  --from-file=client-cert=client-cert.pem \
  --from-file=client-key=client-key.pem

# c) Restart and verify the client came up:
kubectl rollout restart deployment crucible-backend
kubectl rollout status deployment crucible-backend
kubectl logs deploy/crucible-backend | grep -i mcmaster
# expect: "McMaster-Carr Product Information API client configured"

# d) Smoke-test against the real API (port-forward per deploy.sh):
kubectl port-forward svc/crucible-backend-svc 8080:8080 &
curl -s 'http://localhost:8080/api/vendors/mcmaster/product?url=https://www.mcmaster.com/96659A116/' | jq
# expect: {"status":"success","data":{"partNumber":"96659A116", ...}}
```

Then exercise the wizard: Buy → McMaster → paste the URL → **Fetch details**.
Repeat with 2–3 real part numbers (96659A116 + others from the shop).

If step (c) logs "not configured" or (d) returns 502 `LOGIN_FAILED` /
"account not authorized", the credentials aren't bound to the account yet —
reply to the eProcurement thread with the exact error (the API returns a
documented envelope: `{ErrorCode, ErrorMessage, ErrorDescription}`).

### 3. Until then

Nothing to do — the feature stays disabled by design (503 + manual-entry
fallback), and dev/deploys are unaffected.

## Status

Migrations applied and deployed; wizard live. **Research complete (2026-12-06):**
official API located and documented above; integration built and unit-tested,
**pending McMaster-issued API credentials** (eprocurement@mcmaster.com). Once the
secret exists, the wizard's "Fetch details" button works end-to-end.
