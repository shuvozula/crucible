/**
 * Renders the "Created 2s ago" / "Updated 4m ago" audit label.
 *
 * Picks whichever of created_at / updated_at is newer and labels it accordingly,
 * so a row that has never been edited reads "Created ...".
 *
 * Returns null when neither timestamp parses, letting the caller fall back to
 * default cell rendering instead of showing a bogus label.
 */
export function formatAuditTimestamp(createdRaw: unknown, updatedRaw: unknown): string | null {
  // Backend sends chrono NaiveDateTime, which has no timezone suffix. Without
  // this the browser parses it as local time and the offset is wrong.
  const parseDate = (raw: unknown): Date | null => {
    if (!raw) return null;
    const utcString =
      typeof raw === 'string' && !/Z|[+-]\d{2}:\d{2}$/.test(raw)
        ? raw.replace(' ', 'T') + 'Z'
        : (raw as string);
    const date = new Date(utcString);
    return !isNaN(date.getTime()) ? date : null;
  };

  const createDt = parseDate(createdRaw);
  const updateDt = parseDate(updatedRaw);
  if (!createDt && !updateDt) return null;

  const formatRelative = (date: Date) => {
    const diffSec = Math.floor((Date.now() - date.getTime()) / 1000);
    if (diffSec < 0) return 'just now';
    if (diffSec < 60) return `${diffSec}s ago`;
    const diffMin = Math.floor(diffSec / 60);
    if (diffMin < 60) return `${diffMin}m ago`;
    const diffHr = Math.floor(diffMin / 60);
    if (diffHr < 24) return `${diffHr}h ago`;
    const diffDay = Math.floor(diffHr / 24);
    if (diffDay < 365) return `${diffDay}d ago`;
    return `${Math.floor(diffDay / 365)}y ago`;
  };

  const latest =
    createDt && updateDt ? (createDt >= updateDt ? createDt : updateDt) : (createDt || updateDt)!;
  const label = createDt && updateDt && createDt >= updateDt ? 'Created' : 'Updated';

  return `${label} ${formatRelative(latest)}`;
}

/**
 * The audit column's sort key: whichever of created_at / updated_at is newer,
 * which is the row `formatAuditTimestamp` labels. The assets endpoint camelCases
 * those two and the xboms endpoint does not, so read both spellings. The wire
 * format is `YYYY-MM-DD HH:MM:SS`, which orders chronologically as text.
 */
export function auditStamp(item: any): string | null {
  const stamps = [item.created_at ?? item.createdAt, item.updated_at ?? item.updatedAt]
    .filter((s): s is string => typeof s === 'string' && s !== '');
  return stamps.length ? stamps.sort().pop()! : null;
}