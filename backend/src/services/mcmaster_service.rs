//! Client for the McMaster-Carr Product Information API.
//!
//! Official docs: <https://www.mcmaster.com/help/api/> (server-rendered page,
//! "Last updated 11/13/25"; researched 2026-12-06 — see
//! docs/mcmaster-api-research-brief.md for the full write-up). What the API
//! requires:
//!
//! * Base URL `https://api.mcmaster.com`. The host enforces **mTLS**: the TLS
//!   handshake fails without the client certificate McMaster issues to
//!   approved customers (verified 2026-12-06 — handshake alert with no cert).
//! * `POST /v1/login` exchanges `{UserName, Password}` (+ client cert) for a
//!   Bearer token valid ~24h; several tokens may coexist per user.
//! * Product data requires an active **subscription**: `PUT /v1/products` with
//!   `{"URL":"https://mcmaster.com/<part>"}` subscribes *and returns the
//!   product record*. Accounts have caps on total subscriptions and on
//!   adds-per-day (numbers not published), so by default we DELETE the
//!   subscription right after reading it. Set `MCMASTER_KEEP_SUBSCRIPTIONS=true`
//!   to keep subscriptions instead (needed later for a "sync spec changes"
//!   feature, which is the whole point of their subscription model).
//! * `GET /v1/products/<part>/price` returns quantity price tiers
//!   `[{Amount, MinimumQuantity, UnitOfMeasure}]`.
//! * `Links[]` on a product carry relative paths for Image / 2-D DWG /
//!   3-D STEP / datasheets. Those are fetched through this same authenticated
//!   API (CAD endpoints are rate-limited), so the browser can never call them
//!   directly — the backend proxies images (see api/mcmaster.rs).
//!
//! Credentials come from the environment (k8s secret → env; see
//! deployment/base/backend-deployment.yaml):
//!
//! * `MCMASTER_API_USERNAME`, `MCMASTER_API_PASSWORD`
//! * `MCMASTER_CLIENT_CERT_PEM` / `MCMASTER_CLIENT_KEY_PEM` (inline PEM via
//!   `secretKeyRef`) or `MCMASTER_CLIENT_CERT_PATH` / `MCMASTER_CLIENT_KEY_PATH`
//!   (mounted files). The cert env/file may also be a combined cert+key bundle.
//! * Optional: `MCMASTER_API_BASE_URL`, `MCMASTER_KEEP_SUBSCRIPTIONS`.
//!
//! When unconfigured, every request fails with a clear message and the API
//! layer answers 503 — the Add-Asset wizard falls back to manual entry.
//!
//! NOTE: like every other route in this API, the McMaster endpoints are
//! unauthenticated until the planned internal auth/RBAC feature lands.

use std::env;
use std::fs;
use std::time::{Duration, Instant};

use log::{debug, warn};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::{json, Value};

pub const DEFAULT_API_BASE: &str = "https://api.mcmaster.com";

// ──────────────────────────── Configuration ────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct McMasterConfig {
    pub api_base: String,
    pub username: String,
    pub password: String,
    /// Resolved client-certificate PEM (inline env value or file contents).
    pub client_cert_pem: Option<String>,
    /// Resolved private-key PEM, if issued separately.
    pub client_key_pem: Option<String>,
    /// Keep product subscriptions after fetching instead of deleting them.
    pub keep_subscriptions: bool,
}

impl McMasterConfig {
    pub fn from_env() -> Self {
        Self {
            api_base: env_str("MCMASTER_API_BASE_URL")
                .unwrap_or_else(|| DEFAULT_API_BASE.to_string()),
            username: env_str("MCMASTER_API_USERNAME").unwrap_or_default(),
            password: env_str("MCMASTER_API_PASSWORD").unwrap_or_default(),
            client_cert_pem: resolve_pem(
                &env_str("MCMASTER_CLIENT_CERT_PEM"),
                &env_str("MCMASTER_CLIENT_CERT_PATH"),
            ),
            client_key_pem: resolve_pem(
                &env_str("MCMASTER_CLIENT_KEY_PEM"),
                &env_str("MCMASTER_CLIENT_KEY_PATH"),
            ),
            keep_subscriptions: env_str("MCMASTER_KEEP_SUBSCRIPTIONS")
                .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
                .unwrap_or(false),
        }
    }

    /// True when we have everything needed to talk to api.mcmaster.com.
    pub fn is_configured(&self) -> bool {
        if self.username.is_empty() || self.password.is_empty() {
            return false;
        }
        match (&self.client_cert_pem, &self.client_key_pem) {
            (Some(_), Some(_)) => true,
            // A combined cert+key bundle in the cert slot is accepted as-is.
            (Some(cert), None) => cert.contains("PRIVATE KEY"),
            _ => false,
        }
    }

    /// PEM bundle for reqwest::Identity (cert followed by key, if separate).
    fn identity_pem(&self) -> Option<String> {
        let cert = self.client_cert_pem.as_deref()?;
        match self.client_key_pem.as_deref() {
            Some(key) => Some(format!("{}\n{}", cert.trim_end(), key.trim_start())),
            None => Some(cert.to_string()),
        }
    }
}

fn env_str(key: &str) -> Option<String> {
    env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Inline PEM wins; otherwise read the file at `path`.
fn resolve_pem(inline: &Option<String>, path: &Option<String>) -> Option<String> {
    if let Some(v) = inline {
        return Some(v.clone());
    }
    let p = path.as_ref()?;
    match fs::read_to_string(p) {
        Ok(s) if !s.trim().is_empty() => Some(s),
        Ok(_) => {
            warn!("McMaster credential file {p} is empty");
            None
        }
        Err(e) => {
            warn!("Could not read McMaster credential file {p}: {e}");
            None
        }
    }
}

// ─────────────────────────────── Errors ────────────────────────────────

#[derive(Debug, thiserror::Error)]
pub enum McMasterError {
    #[error("McMaster-Carr API access is not configured on this server — enter item details manually (see docs/mcmaster-api-research-brief.md)")]
    NotConfigured,
    #[error("config problem: {0}")]
    Config(String),
    #[error("'{0}' is not a McMaster-Carr product URL (expected https://www.mcmaster.com/<part-number>, e.g. .../96659A116/)")]
    InvalidUrl(String),
    #[error("'{0}' does not look like a McMaster-Carr part number (expected e.g. 96659A116, 4936K451)")]
    InvalidPartNumber(String),
    #[error("McMaster-Carr API rejected the configured credentials: {0}")]
    AuthFailed(String),
    #[error("McMaster-Carr has no product {0}")]
    ProductNotFound(String),
    #[error("McMaster-Carr API error (HTTP {code}, {message}): {description}")]
    Upstream {
        code: u16,
        message: String,
        description: String,
    },
    #[error("McMaster-Carr API request failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("McMaster-Carr API returned an unexpected response: {0}")]
    BadResponse(String),
}

// ─────────────────────── Part number extraction ────────────────────────

/// True when `s` matches the McMaster-Carr part-number shape observed in
/// their sitemaps and API docs: 3–5 digits, 1–2 letters (A/K/T/…), 2–4
/// digits — e.g. `96659A116`, `4936K451`, `1149A81`, `27075T72`.
/// Category-page slugs (`1"-square-drive-handles`) deliberately fail here.
pub fn is_part_number(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let lead = count_while(b, &mut i, |c| c.is_ascii_digit());
    if !(3..=5).contains(&lead) {
        return false;
    }
    let letters = count_while(b, &mut i, |c| c.is_ascii_alphabetic());
    if !(1..=2).contains(&letters) {
        return false;
    }
    let trail = count_while(b, &mut i, |c| c.is_ascii_digit());
    if !(2..=4).contains(&trail) {
        return false;
    }
    i == b.len()
}

fn count_while<F: Fn(u8) -> bool>(b: &[u8], i: &mut usize, pred: F) -> usize {
    let start = *i;
    while *i < b.len() && pred(b[*i]) {
        *i += 1;
    }
    *i - start
}

/// Extract the part number from a pasted product URL (or accept a bare part
/// number). Handles the shapes seen in the wild:
/// `https://www.mcmaster.com/96659A116/` (canonical, trailing slash
/// optional), `http://` + no-`www.` variants (the site 301s both to the
/// canonical form), query strings/fragments, and legacy multi-segment paths.
/// Rejects non-mcmaster.com hosts (note: mcmaster.ca is McMaster
/// *University*, not McMaster-Carr) and category/search URLs.
pub fn parse_part_number(raw: &str) -> Result<String, McMasterError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(McMasterError::InvalidUrl(raw.to_string()));
    }
    // Be lenient: someone may paste just the part number.
    if is_part_number(trimmed) {
        return Ok(trimmed.to_ascii_uppercase());
    }
    let parsed = url::Url::parse(trimmed)
        .map_err(|_| McMasterError::InvalidUrl(trimmed.to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(McMasterError::InvalidUrl(trimmed.to_string()));
    }
    let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    if host != "mcmaster.com" && host != "www.mcmaster.com" {
        return Err(McMasterError::InvalidUrl(trimmed.to_string()));
    }
    // path_segments() percent-decodes; ignore empties from leading/trailing slashes.
    let segs: Vec<&str> = parsed
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect();
    // Use the last segment that looks like a part number; this also covers
    // legacy `/products/<slug>/<part>/` shapes if they ever appear.
    if let Some(seg) = segs.iter().rev().find(|s| is_part_number(s)) {
        return Ok(seg.to_ascii_uppercase());
    }
    match segs.last() {
        Some(seg) => Err(McMasterError::InvalidPartNumber(seg.to_string())),
        None => Err(McMasterError::InvalidUrl(trimmed.to_string())),
    }
}

// ────────────────────────── UOM code mapping ───────────────────────────

/// Map a McMaster price-tier `UnitOfMeasure` string (e.g. "Each") onto the
/// `unit_of_measures` seed codes (EA, BX, PK, CT, PL, KG, LB, G, MT, M, FT,
/// IN, MM, L, ML — see migration m20240101_001). Unknown strings map to
/// None; the wizard then leaves the user's manual UOM selection alone.
pub fn map_uom_code(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "EACH" | "EA" => Some("EA"),
        "BOX" | "BOXES" | "BX" => Some("BX"),
        "PACK" | "PACKS" | "PKG" | "PK" => Some("PK"),
        "CARTON" | "CT" => Some("CT"),
        "PALLET" | "PL" => Some("PL"),
        "KILOGRAM" | "KILOGRAMS" | "KG" | "KGS" => Some("KG"),
        "POUND" | "POUNDS" | "LB" | "LBS" => Some("LB"),
        "GRAM" | "GRAMS" | "G" | "GM" | "GMS" => Some("G"),
        "METRIC TON" | "METRIC TONS" | "TONNE" | "TONNES" | "MT" => Some("MT"),
        "METER" | "METERS" | "M" => Some("M"),
        "FOOT" | "FEET" | "FT" => Some("FT"),
        "INCH" | "INCHES" | "IN" => Some("IN"),
        "MILLIMETER" | "MILLIMETERS" | "MM" => Some("MM"),
        "LITER" | "LITERS" | "LITRE" | "LITRES" | "L" => Some("L"),
        "MILLILITER" | "MILLILITERS" | "MILLILITRE" | "MILLILITRES" | "ML" => Some("ML"),
        _ => None,
    }
}

// ────────────────────────── Normalized output ──────────────────────────

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McMasterSpec {
    pub attribute: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McMasterCadLink {
    pub format: String,
    pub path: String,
}

/// Normalized product record for the Add-Asset wizard (camelCase JSON;
/// `unitCost` is a decimal *string* to avoid float round-trips — the asset
/// column is DECIMAL(20,10)).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McMasterProductInfo {
    pub part_number: String,
    pub name: String,
    pub family_description: Option<String>,
    /// "Active" | "Discontinued" (as reported by the API).
    pub product_status: Option<String>,
    pub discontinued: bool,
    /// Qty-1 (or lowest-tier) price, decimal string, e.g. "3.46".
    pub unit_cost: Option<String>,
    pub unit_cost_minimum_quantity: Option<u32>,
    /// Raw API unit-of-measure string, e.g. "Each".
    pub unit_of_measure: Option<String>,
    /// Mapped `unit_of_measures.code` (e.g. "EA") when we recognize it.
    pub uom_code: Option<String>,
    pub dimensions: Option<String>,
    /// Raw weight spec value, e.g. "2.5 lb" (may carry units).
    pub weight: Option<String>,
    pub specifications: Vec<McMasterSpec>,
    /// Relative API path from Links[] (fetch via /api/vendors/mcmaster/image).
    pub image_path: Option<String>,
    pub cad_links: Vec<McMasterCadLink>,
    pub datasheet_path: Option<String>,
    pub suggested_product_url: Option<String>,
    pub suggested_part_number: Option<String>,
}

/// Spec attributes that read like physical dimensions (the API does not
/// publish its attribute vocabulary, so match fuzzily; everything else is
/// still returned in `specifications` for user review).
const DIMENSION_KEYWORDS: &[&str] = &[
    "length", "width", "height", "diameter", "depth", "thickness", "thread",
];

/// Turn the raw `PUT /v1/products` record (+ optional price tiers) into the
/// wizard's normalized shape. Pure function — unit-tested against the
/// example payloads from the official docs.
pub fn normalize_product(
    part_number: &str,
    product: &Value,
    prices: Option<&Value>,
) -> Result<McMasterProductInfo, McMasterError> {
    let detail = nonempty_str(&product["DetailDescription"]);
    let family = nonempty_str(&product["FamilyDescription"]);
    let name = detail.or(family).unwrap_or(part_number).to_string();

    let pn = nonempty_str(&product["PartNumber"]).unwrap_or(part_number).to_string();

    let product_status = nonempty_str(&product["ProductStatus"]);
    let discontinued = product_status
        .map(|s| s.eq_ignore_ascii_case("discontinued"))
        .unwrap_or(false);

    let specifications: Vec<McMasterSpec> = product["Specifications"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|s| {
                    let attribute = s["Attribute"].as_str()?.to_string();
                    let values = s["Values"]
                        .as_array()
                        .map(|vs| {
                            vs.iter()
                                .filter_map(|v| v.as_str().map(str::to_string))
                                .collect()
                        })
                        .unwrap_or_default();
                    Some(McMasterSpec { attribute, values })
                })
                .collect()
        })
        .unwrap_or_default();

    let (unit_cost, min_qty, uom_raw) = pick_price_tier(prices);
    let uom_code = uom_raw.as_deref().and_then(map_uom_code).map(str::to_string);

    let mut image_path = None;
    let mut cad_links = Vec::new();
    let mut datasheet_path = None;
    let mut suggested_product_url = None;
    for link in product["Links"].as_array().into_iter().flatten() {
        let key = link["Key"].as_str().unwrap_or("");
        let value = link["Value"].as_str().unwrap_or("");
        if value.is_empty() {
            continue;
        }
        let k = key.to_ascii_uppercase();
        if k == "IMAGE" {
            image_path = Some(value.to_string());
        } else if k == "SUGGESTEDPRODUCT" {
            suggested_product_url = Some(value.to_string());
        } else if k.contains("DATASHEET") {
            datasheet_path = Some(value.to_string());
        } else if k.contains("DWG")
            || k.contains("STEP")
            || k.contains("SLDPRT")
            || k.contains("SAT")
            || k.contains("IGES")
            || k.starts_with('2')
            || k.starts_with('3')
            || k.contains("CAD")
        {
            cad_links.push(McMasterCadLink {
                format: key.to_string(),
                path: value.to_string(),
            });
        }
        // "Price" links are ignored — we call the price endpoint directly.
    }
    let suggested_part_number = suggested_product_url
        .as_deref()
        .and_then(|u| parse_part_number(u).ok());

    let weight = specifications
        .iter()
        .find(|s| s.attribute.to_ascii_lowercase().contains("weight"))
        .and_then(|s| s.values.first())
        .cloned();

    let dimension_parts: Vec<String> = specifications
        .iter()
        .filter(|s| {
            let a = s.attribute.to_ascii_lowercase();
            DIMENSION_KEYWORDS.iter().any(|k| a.contains(k))
        })
        .map(|s| format!("{} {}", s.attribute, s.values.join(", ")))
        .collect();
    let dimensions = if dimension_parts.is_empty() {
        None
    } else {
        Some(dimension_parts.join(", "))
    };

    Ok(McMasterProductInfo {
        part_number: pn,
        name,
        family_description: family.map(str::to_string),
        product_status: product_status.map(str::to_string),
        discontinued,
        unit_cost,
        unit_cost_minimum_quantity: min_qty,
        unit_of_measure: uom_raw,
        uom_code,
        dimensions,
        weight,
        specifications,
        image_path,
        cad_links,
        datasheet_path,
        suggested_product_url,
        suggested_part_number,
    })
}

fn nonempty_str(v: &Value) -> Option<&str> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty())
}

/// Choose the price tier for a single unit: prefer `MinimumQuantity == 1`,
/// else the lowest-quantity tier. Volume tiers are surfaced via
/// `unitCostMinimumQuantity` so the UI can explain what it picked.
fn pick_price_tier(prices: Option<&Value>) -> (Option<String>, Option<u32>, Option<String>) {
    let arr = match prices.and_then(|p| p.as_array()) {
        Some(a) if !a.is_empty() => a,
        _ => return (None, None, None),
    };
    let mut best: Option<(u32, Decimal, Option<String>)> = None;
    for tier in arr {
        let amount = match tier["Amount"].as_f64().and_then(|f| Decimal::try_from(f).ok()) {
            Some(d) => d,
            None => continue,
        };
        let qty = tier["MinimumQuantity"].as_u64().unwrap_or(1).max(1) as u32;
        let uom = tier["UnitOfMeasure"].as_str().map(str::to_string);
        let better = match &best {
            None => true,
            Some((best_qty, _, _)) => {
                if qty == 1 {
                    *best_qty != 1
                } else {
                    qty < *best_qty
                }
            }
        };
        if better {
            best = Some((qty, amount, uom));
        }
    }
    match best {
        Some((qty, amount, uom)) => (Some(amount.to_string()), Some(qty), uom),
        None => (None, None, None),
    }
}

// ──────────────────────────── HTTP client ──────────────────────────────

struct CachedToken {
    value: String,
    expires_at: Instant,
}

pub struct McMasterClient {
    cfg: McMasterConfig,
    http: reqwest::Client,
    token: tokio::sync::Mutex<Option<CachedToken>>,
}

impl McMasterClient {
    pub fn new(cfg: McMasterConfig) -> Result<Self, McMasterError> {
        if !cfg.is_configured() {
            return Err(McMasterError::NotConfigured);
        }
        let mut builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent(concat!("crucible-backend/", env!("CARGO_PKG_VERSION")));
        if let Some(pem) = cfg.identity_pem() {
            let identity = reqwest::Identity::from_pem(pem.as_bytes()).map_err(|e| {
                McMasterError::Config(format!("client certificate/key PEM is invalid: {e}"))
            })?;
            builder = builder.identity(identity);
        }
        let http = builder
            .build()
            .map_err(|e| McMasterError::Config(format!("could not build HTTP client: {e}")))?;
        Ok(Self {
            cfg,
            http,
            token: tokio::sync::Mutex::new(None),
        })
    }

    pub fn from_env() -> Result<Self, McMasterError> {
        Self::new(McMasterConfig::from_env())
    }

    /// Cached Bearer token; re-logins when missing or near expiry
    /// (tokens live ~24h per the docs).
    async fn auth_token(&self) -> Result<String, McMasterError> {
        {
            let guard = self.token.lock().await;
            if let Some(t) = guard.as_ref() {
                if Instant::now() < t.expires_at {
                    return Ok(t.value.clone());
                }
            }
        }
        self.login().await
    }

    async fn login(&self) -> Result<String, McMasterError> {
        let body = json!({ "UserName": self.cfg.username, "Password": self.cfg.password });
        let resp = self
            .http
            .post(format!("{}/v1/login", self.cfg.api_base))
            .json(&body)
            .send()
            .await?;
        if !resp.status().is_success() {
            let err = classify_error(None, resp).await;
            return Err(match err {
                McMasterError::AuthFailed(_) | McMasterError::Upstream { code: 401, .. } => {
                    McMasterError::AuthFailed(describe(&err))
                }
                other => other,
            });
        }
        let v: Value = resp
            .json()
            .await
            .map_err(|e| McMasterError::BadResponse(format!("login response was not JSON: {e}")))?;
        let token = nonempty_str(&v["AuthToken"])
            .ok_or_else(|| McMasterError::BadResponse("login response missing AuthToken".into()))?
            .to_string();
        // Docs: token expires ~24h after login (or on logout). Keep a 2-minute
        // safety margin; fall back to 24h if ExpirationTS is unparseable.
        let ttl = v["ExpirationTS"]
            .as_str()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| {
                (d.with_timezone(&chrono::Utc) - chrono::Utc::now())
                    .to_std()
                    .unwrap_or(Duration::from_secs(86_400))
            })
            .unwrap_or(Duration::from_secs(86_400));
        let expires_at = Instant::now()
            + ttl.saturating_sub(Duration::from_secs(120)).max(Duration::from_secs(30));
        debug!("McMaster API login ok; token valid until {expires_at:?}");
        *self.token.lock().await = Some(CachedToken { value: token.clone(), expires_at });
        Ok(token)
    }

    /// Subscribe to (and read) a product, then fetch its price. This is the
    /// wizard's single fetch entry point: `url_or_part` may be a pasted
    /// product URL or a bare part number.
    pub async fn fetch_product(
        &self,
        url_or_part: &str,
    ) -> Result<McMasterProductInfo, McMasterError> {
        let part = parse_part_number(url_or_part)?;
        let token = self.auth_token().await?;

        // PUT /v1/products subscribes *and* returns the product record.
        let sub_body = json!({ "URL": format!("https://mcmaster.com/{part}") });
        let mut resp = self
            .http
            .put(format!("{}/v1/products", self.cfg.api_base))
            .bearer_auth(&token)
            .json(&sub_body)
            .send()
            .await?;
        if resp.status().as_u16() == 403 {
            // Could be an expired/voided token — refresh once and retry.
            *self.token.lock().await = None;
            let token = self.login().await?;
            resp = self
                .http
                .put(format!("{}/v1/products", self.cfg.api_base))
                .bearer_auth(&token)
                .json(&sub_body)
                .send()
                .await?;
        }
        if !resp.status().is_success() {
            return Err(classify_error(Some(&part), resp).await);
        }
        let product: Value = resp.json().await.map_err(|e| {
            McMasterError::BadResponse(format!("product response was not JSON: {e}"))
        })?;

        // Price is best-effort: a pricing hiccup shouldn't sink the fetch.
        let prices = self.get_price(&part).await.ok();
        let info = normalize_product(&part, &product, prices.as_ref())?;

        if !self.cfg.keep_subscriptions {
            self.release_subscription(&token, &part).await;
        }
        Ok(info)
    }

    /// Best-effort `DELETE /v1/products` so repeated testing doesn't grind
    /// against the account's total-subscription cap. 404 (not subscribed) is
    /// fine; anything else is logged, not fatal.
    async fn release_subscription(&self, token: &str, part: &str) {
        let body = json!({ "URL": format!("https://mcmaster.com/{part}") });
        let result = self
            .http
            .delete(format!("{}/v1/products", self.cfg.api_base))
            .bearer_auth(&token)
            .json(&body)
            .send()
            .await;
        match result {
            Ok(r) if r.status().is_success() || r.status().as_u16() == 404 => {
                debug!("Released McMaster subscription for {part}");
            }
            Ok(r) => warn!(
                "Could not release McMaster subscription for {part}: HTTP {}",
                r.status()
            ),
            Err(e) => warn!("Could not release McMaster subscription for {part}: {e}"),
        }
    }

    async fn get_price(&self, part: &str) -> Result<Value, McMasterError> {
        let token = self.auth_token().await?;
        let resp = self
            .http
            .get(format!("{}/v1/products/{part}/price", self.cfg.api_base))
            .bearer_auth(&token)
            .send()
            .await?;
        if !resp.status().is_success() {
            return Err(classify_error(Some(part), resp).await);
        }
        resp.json()
            .await
            .map_err(|e| McMasterError::BadResponse(format!("price response was not JSON: {e}")))
    }

    /// Fetch a product image through the authenticated API (browser cannot:
    /// the API requires mTLS + Bearer). Only paths under `/v1/images/` —
    /// the ones the API's Links[] hands us — are accepted; never arbitrary
    /// URLs (no SSRF).
    pub async fn fetch_image(&self, path: &str) -> Result<(String, Vec<u8>), McMasterError> {
        let trimmed = path.trim();
        let prefix = "/v1/images/";
        let rel = trimmed
            .strip_prefix(&format!("{}/v1/images/", self.cfg.api_base))
            .or_else(|| trimmed.strip_prefix(prefix))
            .ok_or_else(|| McMasterError::InvalidUrl(trimmed.to_string()))?;
        if rel.is_empty() || rel.contains("..") {
            return Err(McMasterError::InvalidUrl(trimmed.to_string()));
        }
        let token = self.auth_token().await?;
        let resp = self
            .http
            .get(format!("{}{prefix}{rel}", self.cfg.api_base))
            .bearer_auth(&token)
            .send()
            .await?;
        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_string();
        if !resp.status().is_success() {
            return Err(classify_error(None, resp).await);
        }
        let bytes = resp.bytes().await?.to_vec();
        Ok((content_type, bytes))
    }
}

fn describe(e: &McMasterError) -> String {
    match e {
        McMasterError::AuthFailed(d) => d.clone(),
        other => other.to_string(),
    }
}

/// Map an upstream error response onto our error type, preferring the
/// documented `{ErrorCode, ErrorMessage, ErrorDescription}` envelope.
async fn classify_error(part: Option<&str>, resp: reqwest::Response) -> McMasterError {
    let code = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    let parsed: Option<Value> = serde_json::from_str(&text).ok();
    let message = parsed
        .as_ref()
        .and_then(|v| v["ErrorMessage"].as_str())
        .unwrap_or("")
        .to_string();
    let description = parsed
        .as_ref()
        .and_then(|v| v["ErrorDescription"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if text.trim().is_empty() {
                format!("HTTP {code}")
            } else {
                text.chars().take(300).collect()
            }
        });

    // "Invalid part number" upstream 400 → clean not-found for the user.
    if let (Some(p), true) = (
        part,
        description.to_ascii_lowercase().contains("invalid part number")
            || message.to_ascii_lowercase().contains("invalid part number"),
    ) {
        return McMasterError::ProductNotFound(p.to_string());
    }
    if code == 401 || message.eq_ignore_ascii_case("LOGIN_FAILED") {
        return McMasterError::AuthFailed(description);
    }
    McMasterError::Upstream {
        code,
        message: if message.is_empty() {
            format!("HTTP {code}")
        } else {
            message
        },
        description,
    }
}

// ─────────────────────── Process-wide singleton ────────────────────────

static SHARED_CLIENT: std::sync::OnceLock<Result<McMasterClient, String>> =
    std::sync::OnceLock::new();

/// Lazily build the process-wide client from env on first use. Env is read
/// once — after rotating credentials, restart the backend (k8s rollout).
pub fn shared_client() -> Result<&'static McMasterClient, &'static str> {
    SHARED_CLIENT.get_or_init(|| {
        McMasterClient::from_env()
            .map_err(|e| {
                warn!("McMaster-Carr API client unavailable: {e}");
                e.to_string()
            })
            .map(|c| {
                info_once();
                c
            })
    })
    .as_ref()
    .map_err(|s| -> &'static str { s.as_str() })
}

fn info_once() {
    static LOGGED: std::sync::Once = std::sync::Once::new();
    LOGGED.call_once(|| {
        log::info!("McMaster-Carr Product Information API client configured");
    });
}

// ─────────────────────────────── Tests ─────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── part number parsing ──

    #[test]
    fn parses_canonical_product_urls() {
        assert_eq!(
            parse_part_number("https://www.mcmaster.com/96659A116/").unwrap(),
            "96659A116"
        );
        assert_eq!(parse_part_number("https://www.mcmaster.com/96659A116").unwrap(), "96659A116");
        assert_eq!(parse_part_number("http://www.mcmaster.com/96659A116/").unwrap(), "96659A116");
        assert_eq!(parse_part_number("https://mcmaster.com/96659A116").unwrap(), "96659A116");
    }

    #[test]
    fn strips_query_and_fragment() {
        assert_eq!(
            parse_part_number("https://www.mcmaster.com/4936K451?utm_source=x#reviews").unwrap(),
            "4936K451"
        );
    }

    #[test]
    fn accepts_bare_and_lowercase_part_numbers() {
        assert_eq!(parse_part_number("96659A116").unwrap(), "96659A116");
        assert_eq!(parse_part_number("  4936k451 ").unwrap(), "4936K451");
    }

    #[test]
    fn accepts_legacy_multi_segment_paths() {
        assert_eq!(
            parse_part_number("https://www.mcmaster.com/products/pipes/27075T72/").unwrap(),
            "27075T72"
        );
    }

    #[test]
    fn rejects_category_and_search_urls() {
        // Category slugs share the URL shape but aren't part numbers.
        assert!(matches!(
            parse_part_number("https://www.mcmaster.com/1-square-drive-handles"),
            Err(McMasterError::InvalidPartNumber(_))
        ));
        // Search URLs have no product segment at all.
        assert!(matches!(
            parse_part_number("https://www.mcmaster.com/?q=screws"),
            Err(McMasterError::InvalidUrl(_))
        ));
        assert!(matches!(
            parse_part_number("https://www.mcmaster.com"),
            Err(McMasterError::InvalidUrl(_))
        ));
    }

    #[test]
    fn rejects_foreign_hosts_and_schemes() {
        // mcmaster.ca is McMaster *University* — not the vendor.
        assert!(matches!(
            parse_part_number("https://www.mcmaster.ca/96659A116"),
            Err(McMasterError::InvalidUrl(_))
        ));
        assert!(matches!(
            parse_part_number("https://www.evil.example/96659A116"),
            Err(McMasterError::InvalidUrl(_))
        ));
        assert!(matches!(
            parse_part_number("ftp://www.mcmaster.com/96659A116"),
            Err(McMasterError::InvalidUrl(_))
        ));
        assert!(matches!(
            parse_part_number(""),
            Err(McMasterError::InvalidUrl(_))
        ));
        assert!(matches!(
            parse_part_number("not a url at all"),
            Err(McMasterError::InvalidUrl(_))
        ));
    }

    #[test]
    fn part_number_shape() {
        for good in ["96659A116", "4936K451", "1149A81", "15185A41", "1204K32", "27075T72", "2901A508", "9665A11"] {
            assert!(is_part_number(good), "{good} should be a part number");
        }
        for bad in [
            "96659A", "A96659A116", "96659A116X", "12-A45", "1-square-drive-handles", "12345678901",
        ] {
            assert!(!is_part_number(bad), "{bad} should not be a part number");
        }
    }

    // ── UOM mapping ──

    #[test]
    fn maps_common_uom_strings() {
        assert_eq!(map_uom_code("Each"), Some("EA"));
        assert_eq!(map_uom_code("Box"), Some("BX"));
        assert_eq!(map_uom_code("Pack"), Some("PK"));
        assert_eq!(map_uom_code("pound"), Some("LB"));
        assert_eq!(map_uom_code("Millimeter"), Some("MM"));
        assert_eq!(map_uom_code("Gallon"), None); // not in our seed list
        assert_eq!(map_uom_code(""), None);
    }

    // ── price tier selection ──

    #[test]
    fn picks_single_unit_price_tier() {
        let prices = json!([
            {"Amount": 3.46, "MinimumQuantity": 1, "UnitOfMeasure": "Each"},
            {"Amount": 3.12, "MinimumQuantity": 10, "UnitOfMeasure": "Each"},
            {"Amount": 2.90, "MinimumQuantity": 100, "UnitOfMeasure": "Box"}
        ]);
        let (cost, qty, uom) = pick_price_tier(Some(&prices));
        assert_eq!(cost.as_deref(), Some("3.46"));
        assert_eq!(qty, Some(1));
        assert_eq!(uom.as_deref(), Some("Each"));
    }

    #[test]
    fn picks_lowest_tier_when_no_single_unit() {
        let prices = json!([
            {"Amount": 12.0, "MinimumQuantity": 50, "UnitOfMeasure": "Box"},
            {"Amount": 15.0, "MinimumQuantity": 10, "UnitOfMeasure": "Pack"}
        ]);
        let (cost, qty, uom) = pick_price_tier(Some(&prices));
        assert_eq!(cost.as_deref(), Some("15"));
        assert_eq!(qty, Some(10));
        assert_eq!(uom.as_deref(), Some("Pack"));
    }

    #[test]
    fn missing_prices_yield_none() {
        assert_eq!(pick_price_tier(None).0, None);
        assert_eq!(pick_price_tier(Some(&json!([]))).0, None);
    }

    // ── normalization against the official docs' example payloads ──

    #[test]
    fn normalizes_doc_example_product() {
        // "Add product" / "Product information" example from mcmaster.com/help/api/
        let product = json!({
            "PartNumber": "4936K451",
            "ProductStatus": "Active",
            "FamilyDescription": "Compact Extreme-Pressure Steel Pipe Fitting",
            "DetailDescription": "Adapter, 1/2 NPT Female, M20 x 1.5mm Male Thread",
            "Specifications": [
                {"Attribute": "Shape", "Values": ["Straight"]},
                {"Attribute": "For Use With", "Values": ["Water", "Air", "Hydraulic Fluid", "Oil"]}
            ],
            "Links": [
                {"Key": "Price", "Value": "/v1/products/4936K451/price"},
                {"Key": "Image", "Value": "/v1/images/contents/gfx/imagecache/493/4936k451p1-c01d-digitall@1x_636616342399401664.png"},
                {"Key": "2-D DWG", "Value": "/v1/cad/library/20180924/4936K451_FITTING.DWG"},
                {"Key": "3-D STEP", "Value": "/v1/cad/library/20180924/4936K451_FITTING.STEP"}
            ]
        });
        let prices = json!([{"Amount": 3.46, "MinimumQuantity": 1, "UnitOfMeasure": "Each"}]);

        let info = normalize_product("4936K451", &product, Some(&prices)).unwrap();
        assert_eq!(info.part_number, "4936K451");
        assert_eq!(info.name, "Adapter, 1/2 NPT Female, M20 x 1.5mm Male Thread");
        assert_eq!(info.family_description.as_deref(), Some("Compact Extreme-Pressure Steel Pipe Fitting"));
        assert_eq!(info.product_status.as_deref(), Some("Active"));
        assert!(!info.discontinued);
        assert_eq!(info.unit_cost.as_deref(), Some("3.46"));
        assert_eq!(info.uom_code.as_deref(), Some("EA"));
        assert_eq!(info.unit_of_measure.as_deref(), Some("Each"));
        assert_eq!(info.specifications.len(), 2);
        assert!(info.image_path.as_ref().unwrap().starts_with("/v1/images/"));
        assert_eq!(info.cad_links.len(), 2);
        assert_eq!(info.cad_links[0].format, "2-D DWG");
        assert_eq!(info.cad_links[1].format, "3-D STEP");
        // No dimension-like specs in this example → left for manual entry.
        assert_eq!(info.dimensions, None);
        assert_eq!(info.weight, None);
    }

    #[test]
    fn handles_discontinued_suggestion() {
        // "Product information" discontinued example from the docs.
        let product = json!({
            "PartNumber": "1149A81",
            "ProductStatus": "Discontinued",
            "Links": [
                {"Key": "SuggestedProduct", "Value": "https://www.mcmaster.com/15185A41"}
            ],
            "SuggestedProductDifferences": [
                {"Attribute": "Material", "DiscontinuedProductValue": "Plastic", "SuggestedProductValue": "Stainless Steel"}
            ]
        });
        let info = normalize_product("1149A81", &product, None).unwrap();
        assert!(info.discontinued);
        assert_eq!(info.product_status.as_deref(), Some("Discontinued"));
        assert_eq!(info.suggested_part_number.as_deref(), Some("15185A41"));
        assert_eq!(info.suggested_product_url.as_deref(), Some("https://www.mcmaster.com/15185A41"));
        // No descriptions in the payload → name falls back to the part number.
        assert_eq!(info.name, "1149A81");
        assert_eq!(info.unit_cost, None);
    }

    #[test]
    fn extracts_weight_and_dimensions_from_specs() {
        let product = json!({
            "PartNumber": "9144K12",
            "ProductStatus": "Active",
            "Specifications": [
                {"Attribute": "Weight", "Values": ["2.5 lb"]},
                {"Attribute": "Width", "Values": ["1-3/4\""]},
                {"Attribute": "Length", "Values": ["6 in"]},
                {"Attribute": "Material", "Values": ["Steel"]}
            ]
        });
        let info = normalize_product("9144K12", &product, None).unwrap();
        assert_eq!(info.weight.as_deref(), Some("2.5 lb"));
        let dims = info.dimensions.as_deref().unwrap();
        assert!(dims.contains("Width 1-3/4\""), "{dims}");
        assert!(dims.contains("Length 6 in"), "{dims}");
        assert!(!dims.contains("Material"), "{dims}");
    }

    // ── config ──

    #[test]
    fn config_requires_full_credentials() {
        let mut cfg = McMasterConfig::default();
        assert!(!cfg.is_configured());
        cfg.username = "u".into();
        cfg.password = "p".into();
        assert!(!cfg.is_configured());
        cfg.client_cert_pem = Some("-----BEGIN CERTIFICATE-----\nabc\n-----END CERTIFICATE-----\n-----BEGIN PRIVATE KEY-----\nk\n-----END PRIVATE KEY-----".into());
        assert!(cfg.is_configured(), "combined cert+key bundle should suffice");
        cfg.client_cert_pem = Some("-----BEGIN CERTIFICATE-----\nabc\n-----END CERTIFICATE-----".into());
        assert!(!cfg.is_configured(), "cert without key is not usable");
        cfg.client_key_pem = Some("-----BEGIN PRIVATE KEY-----\nk\n-----END PRIVATE KEY-----".into());
        assert!(cfg.is_configured());
    }

    #[test]
    fn identity_pem_concatenates_cert_and_key() {
        let cfg = McMasterConfig {
            client_cert_pem: Some("CERT\n".into()),
            client_key_pem: Some("KEY\n".into()),
            ..Default::default()
        };
        assert_eq!(cfg.identity_pem().as_deref(), Some("CERT\nKEY\n"));
    }
}
