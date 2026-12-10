/**
 * Renders asset values and BOM direct costs as whole dollars ("$6,869"),
 * prefixed with ">" when unpriced items remain — the total is then a lower
 * bound and the real cost can only grow.
 *
 * The backend Decimal may serialize as a JSON number or string, and the cost
 * keys are omitted entirely when the roll-up fails — both arrive as `unknown`
 * and coerce through `Number()`.
 */
export function formatMoney(value: unknown, unpricedCount?: number | null): string {
  // null/undefined would coerce to 0 — a missing cost must not read as $0.
  const n = value == null ? NaN : Number(value);
  if (!Number.isFinite(n)) return '—';
  const s = new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: 0,
  }).format(n);
  return (unpricedCount ?? 0) > 0 ? `>${s}` : s;
}

/**
 * Item-level prices (unit cost, line total): keeps cents ("$0.35", "$825")
 * and answers "?" for a missing price — the convention on the BOM-item pages.
 * Roll-up totals use formatMoney (whole dollars) instead.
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
