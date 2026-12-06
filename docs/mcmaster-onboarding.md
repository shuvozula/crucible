# McMaster-Carr API Onboarding — Next Steps

**Status (2026-12-06):** The integration is built, unit-tested, and deployed — but
**disabled** until McMaster-Carr issues API credentials. While waiting, the Add-Asset
wizard falls back to manual entry; nothing else is affected.

**The whole process is one email → one secret → one restart.**

Full research background: [`mcmaster-api-research-brief.md`](mcmaster-api-research-brief.md).

---

## Step 1 — Send the access-request email

There is **no self-service portal**: access requires a client certificate that
McMaster issues to approved customers (their API rejects TLS handshakes without it).
Contact: **eprocurement@mcmaster.com** — the team named on their
[eProcurement page](https://www.mcmaster.com/eprocurement) and in the
[API docs](https://www.mcmaster.com/help/api/).

Copy-paste draft — fill in the `[BRACKETED]` placeholders:

> **To:** eprocurement@mcmaster.com
> **Subject:** Product Information API — integration access request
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

**Tips:** include your business account number if you have one (their API errors
reference account-level authorization, so credentials are likely bound to it).
Reply to their thread keeps context if approval takes multiple rounds.

## Step 2 — Record their answers when they come back

| Item | Their answer |
|---|---|
| Approval timeline | _TBD_ |
| Fee (free vs paid) | _TBD_ |
| Total-subscription cap | _TBD_ |
| Daily-adds cap | _TBD_ |
| Image/CAD/datasheet rate limits | _TBD_ |

If the daily-adds cap turns out to be tight, tell me — we can add a lookup cache
so repeated fetches of the same part don't re-subscribe.

## Step 3 — When the credentials arrive (runbook)

Expect three pieces: **client certificate + private key** (PEM, possibly a
combined bundle or a `.p12`), **username**, **password**.

```bash
# a) Only if issued as .p12/.pfx — convert to PEM:
openssl pkcs12 -in mcmaster.p12 -clcerts -nokeys -out client-cert.pem   # cert
openssl pkcs12 -in mcmaster.p12 -nocerts -nodes  -out client-key.pem    # key
# Combined cert+key bundle? Skip conversion — the backend accepts a bundle in
# the client-cert slot with no separate key file.

# b) Create the k8s secret (in the namespace deploy.sh targets — never commit it):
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

# d) Smoke-test the real API:
kubectl port-forward svc/crucible-backend-svc 8080:8080 &
curl -s 'http://localhost:8080/api/vendors/mcmaster/product?url=https://www.mcmaster.com/96659A116/' | jq
# expect: {"status":"success","data":{"partNumber":"96659A116", ...}}
```

Then in the app: **Add Asset → Buy → McMaster-Carr** → paste a product URL →
**Fetch details**. Test with 2–3 real part numbers (96659A116 plus shop parts).

**Troubleshooting:**
- Log says *"not configured"* → secret keys/env didn't land; check `kubectl
  describe secret mcmaster-api` and that the restart happened after creating it.
- 502 with `LOGIN_FAILED` or *"This account ID is not authorized for the API"* →
  credentials exist but aren't bound to your account yet; reply to the eProcurement
  thread with the exact error (the API returns `{ErrorCode, ErrorMessage,
  ErrorDescription}`).
- 502 with `NOT_SUBSCRIBED_TO_PRODUCT` or TLS errors → unlikely by design (we
  subscribe before reading); forward the error text if seen.

## While waiting

- Nothing to do. The fetch route answers 503 with a friendly message and the
  wizard falls back to manual entry (by design).
- Dev deploys are unaffected — the deployment references the secret with
  `optional: true`.
- Optional (not built): a dev-only mock mode (`MCMASTER_MOCK=1`) that returns
  fixture data so the fetch UX can be exercised without credentials. Ask if wanted.

## References

- Official API docs: <https://www.mcmaster.com/help/api/>
- Postman collection (public, no auth needed):
  <https://www.mcmaster.com/help/api/McMaster-Carr_Product_Info.postman_collection.json>
- Research write-up: [`mcmaster-api-research-brief.md`](mcmaster-api-research-brief.md)
- Deployment docs: [`../deployment/README.md`](../deployment/README.md) § "McMaster-Carr API Credentials"
- Code: `backend/src/services/mcmaster_service.rs`, `backend/src/api/mcmaster.rs`,
  `frontend/src/pages/AddAssetWizard.tsx`
