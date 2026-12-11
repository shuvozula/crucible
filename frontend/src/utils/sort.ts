/**
 * Client-side row sorting for DataPage's table.
 *
 * Sorting is local on purpose: the lists are fetched whole and pagination has not
 * landed yet, so when it does, sorting moves to the backend alongside it. Missing
 * values sink to the bottom in BOTH directions — a blank cell is absent, not
 * "smaller than" a value.
 */
export type SortDir = 'asc' | 'desc';

/** True when a cell carries nothing to sort on: absent, blank, or non-finite. */
export const isMissingValue = (v: unknown): boolean =>
  v == null || v === '' || (typeof v === 'number' && !Number.isFinite(v));

/**
 * Copies `rows` and sorts them by `valueOf(row)`. Two numbers compare numerically;
 * everything else compares as case-insensitive text. The input is not mutated.
 */
export function sortRows<T>(rows: T[], valueOf: (row: T) => unknown, dir: SortDir): T[] {
  const sign = dir === 'asc' ? 1 : -1;
  return [...rows].sort((a, b) => {
    const av = valueOf(a);
    const bv = valueOf(b);
    const aGone = isMissingValue(av);
    const bGone = isMissingValue(bv);
    if (aGone || bGone) return aGone === bGone ? 0 : aGone ? 1 : -1;
    if (typeof av === 'number' && typeof bv === 'number') return (av - bv) * sign;
    return String(av).localeCompare(String(bv), undefined, { sensitivity: 'base' }) * sign;
  });
}
