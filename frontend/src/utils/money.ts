/**
 * Renders asset values and BOM roll-up costs with real cents ("$6,869.35").
 * The lower-bound marker (unpriced items remain — the real cost can only
 * grow) is the caller's job: render <LowerBoundArrow /> beside the figure
 * when unpricedCount > 0 — a string can't carry the arrow's color filter.
 *
 * The backend Decimal may serialize as a JSON number or string, and the cost
 * keys are omitted entirely when the roll-up fails — both arrive as `unknown`
 * and coerce through `Number()`.
 */
export function formatMoney(value: unknown): string {
  // null/undefined would coerce to 0 — a missing cost must not read as $0.
  const n = value == null ? NaN : Number(value);
  if (!Number.isFinite(n)) return '—';
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: 2,
  }).format(n);
}

/**
 * Item-level prices (unit cost, line total): keeps cents ("$0.35", "$825")
 * and answers "?" for a missing price — the convention on the BOM-item pages.
 * Roll-up surfaces use formatMoney instead — same cents; the lower-bound
 * arrow (LowerBoundArrow) is rendered by the caller.
 */
export function formatPrice(value: unknown): string {
  const n = value == null ? NaN : Number(value);
  if (!Number.isFinite(n)) return '?';
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: 2,
  }).format(n);
}
