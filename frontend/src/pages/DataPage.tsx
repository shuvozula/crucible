import React from 'react';
import { ChevronDown } from 'lucide-react';
import { CATEGORY_MAP } from '../constants/categoryMap';
import { sortRows, type SortDir } from '../utils/sort';

// Sticky header cells. `bg` must match this component's root, or rows show through.
const TH = 'sticky top-0 z-10 bg-[#18181b] text-xs font-semibold text-[#a1a1aa] uppercase tracking-wider border-b border-[#27272a]';

/** Status pill — the one coloring rule shared by every list's default status
 *  column and the read-only detail views (Edit-BOM's Status row). */
export const renderBadge = (status: string) => {
  // Case-insensitive: some endpoints serialise enum variants as "Active".
  const key = status.toLowerCase();
  const isSuccess = key === 'active' || key === 'completed' || key === 'approved';
  const isWarning = key === 'pending' || key === 'in-progress';
  const isError = key === 'error' || key === 'failed' || key === 'reject';

  if (isSuccess) {
    return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#34d399] bg-[rgba(16,185,129,0.15)]">{status}</span>;
  }
  if (isWarning) {
    return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#fbbf24] bg-[rgba(245,158,11,0.15)]">{status}</span>;
  }
  if (isError) {
    return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#f87171] bg-[rgba(239,68,68,0.15)]">{status}</span>;
  }
  return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#60a5fa] bg-[rgba(59,130,246,0.15)]">{status}</span>;
};

/** The one plain-value cell: absent → a darker dash than data (absence shouldn't
 *  glow), else the value as text — shared by defaultRenderCell and custom renderCells. */
export const renderValue = (value: unknown) =>
  value == null ? <span className="text-[#52525b]">—</span> : <span>{String(value)}</span>;

interface DataPageProps {
  title: string;
  addButtonLabel?: string;
  onAddClick?: () => void;
  onRowClick?: (item: any) => void;
  loading: boolean;
  error: string | null;
  emptyMessage: string;
  columns: string[];
  /** Optional header text per column key; defaults to the key with `_` spaced out. */
  columnLabels?: Record<string, string>;
  items: any[];
  renderCell?: (col: string, item: any) => unknown;
  headerAction?: React.ReactNode;
  /** Optional panel between the header and the search box — a page's status strip. */
  headerPanel?: React.ReactNode;
  feedbackMessage?: string | null;
  infoMessage?: string;
  infoMessageType?: 'default' | 'blue' | 'green';
  onRowAction?: (item: any) => React.ReactNode;
  onDelete?: (id: number) => void;
  onEdit?: (item: any) => void;
  extraColumns?: Record<string, string | ((item: any) => React.ReactNode)>;
  /** Enables the search box; keystrokes are debounced before this fires. */
  onSearch?: (q: string) => void;
  searchPlaceholder?: string;
  /** Overrides the sort value for columns whose raw field is not what should
   *  order the list — a resolved asset name, a computed price. Return
   *  `undefined` to fall back to `item[col]`, so only the columns you name
   *  change behaviour. */
  sortValue?: (item: any, col: string) => string | number | null | undefined;
  /** Optional class per row — e.g. dimming rows whose stock is absent. */
  rowClassName?: (item: any) => string;
}

const DataPage: React.FC<DataPageProps> = ({
  title,
  addButtonLabel,
  onAddClick,
  onRowClick,
  loading,
  error,
  emptyMessage,
  columns,
  columnLabels,
  items,
  renderCell,
  headerAction,
  headerPanel,
  feedbackMessage,
  infoMessage,
  infoMessageType = 'default',
  onRowAction,
  onDelete,
  onEdit,
  extraColumns,
  onSearch,
  searchPlaceholder,
  sortValue,
  rowClassName,
}) => {
  const [searchText, setSearchText] = React.useState('');

  // Held in a ref so a parent's inline arrow doesn't re-fire the effect on
  // every render and turn the debounce into a fetch loop.
  const searchRef = React.useRef(onSearch);
  searchRef.current = onSearch;
  const skipFirstRun = React.useRef(true);
  React.useEffect(() => {
    if (!onSearch) return;
    // Skip mount: the page has already fetched the unfiltered list.
    if (skipFirstRun.current) { skipFirstRun.current = false; return; }
    const timer = setTimeout(() => searchRef.current?.(searchText.trim()), 300);
    return () => clearTimeout(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [searchText]);

  // Client-side sort. It lives here so it survives a search refetch and applies
  // after any consumer-side narrowing of `items` (BOMManagement's asset filter).
  const [sort, setSort] = React.useState<{ key: string; dir: SortDir } | null>(null);
  const toggleSort = (key: string) =>
    setSort((s) => (s?.key === key ? { key, dir: s.dir === 'asc' ? 'desc' : 'asc' } : { key, dir: 'asc' }));
  // Every column sorts on what it renders: the row's own field, or — for columns a
  // page resolves client-side (a price, a looked-up name) — `sortValue`.
  const colValue = (item: any, col: string) => sortValue?.(item, col) ?? item?.[col];
  const sortedItems = sort ? sortRows(items, (item) => colValue(item, sort.key), sort.dir) : items;
  // One glyph rotated, not `^`/`v`: two different characters never sit level.
  const caret = (key: string) => sort?.key === key && (
    <ChevronDown aria-hidden className={`ml-1 inline w-3 h-3 text-violet-400 ${sort.dir === 'asc' ? 'rotate-180' : ''}`} />
  );

  const categoryColors = CATEGORY_MAP;

  const renderCategoryBadge = (key: string) => {
    const c = categoryColors[key];
    if (!c) return <span>{key}</span>;
    return (
      <span>{c.label}</span>
    );
  };

  const defaultRenderCell = (col: string, item: any) => {
    const value = item[col];
    if (col === 'id') return null;
    const strVal = String(value ?? '—');
    if (col === 'status' || col === 'Status') {
      return renderBadge(strVal);
    }
    if (col === 'category' || col === 'Category') {
      return renderCategoryBadge(strVal);
    }
    return renderValue(value);
  };

  const cellRenderer = (col: string, item: any) => {
    const result = renderCell?.(col, item);
    // Sentinel from a consumer: delegate to defaultRenderCell
    if (typeof result === 'object' && result !== null && (result as any).__delegate) {
      return defaultRenderCell(col, item);
    }
    if (extraColumns && extraColumns[col]) {
      return <span className="text-[#a1a1aa]">{defaultRenderCell(col, item)}</span>;
    }
    // No custom render for this column: fall through to the default cell, so a
    // page can omit `renderCell` entirely and still show its values.
    return result === undefined ? defaultRenderCell(col, item) : (result as React.ReactNode);
  };

  return (
    <div className="p-6 bg-[#18181b]">
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-xl font-semibold text-[#e4e4e7]">{title}</h2>
        <div className="flex items-center gap-2">
          {headerAction}
          {addButtonLabel && onAddClick && (
            <button
              className="inline-flex items-center gap-2 px-4 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200"
              onClick={onAddClick}
            >
              + {addButtonLabel}
            </button>
          )}
        </div>
      </div>

      {headerPanel}

      {/* Search */}
      {onSearch && (
        <div className="mb-4 max-w-sm">
          <input
            type="text"
            value={searchText}
            onChange={(e) => setSearchText(e.target.value)}
            placeholder={searchPlaceholder ?? 'Search…'}
            className="w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]"
          />
        </div>
      )}

      {/* Row-click error feedback */}
      {feedbackMessage && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mt-4 mb-4">
          {feedbackMessage}
        </div>
      )}

      {/* Info box */}
      {infoMessage && (
        <div className={`p-4 border-l-2 ${
          infoMessageType === 'blue'
            ? 'border-violet-500 bg-violet-500/5 text-[#a1a1aa]'
            : infoMessageType === 'green'
            ? 'border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#a1a1aa]'
            : 'border-[#f59e0b] bg-[rgba(245,158,11,0.06)] text-[#a1a1aa]'
        } rounded-lg text-sm mt-4 mb-4`}>
          {infoMessage}
        </div>
      )}

      {/* Loading */}
      {loading && (
        <div className="flex justify-center py-12">
          <div className="w-8 h-8 border-2 border-[#334155] border-t-violet-500 rounded-full animate-spin" />
        </div>
      )}

      {/* Error */}
      {error && (
        <p className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm">
          Error: {error}
        </p>
      )}

      {/* Empty */}
      {!loading && !error && items.length === 0 && (
        <p className="text-[#71717a] py-12 text-center">{emptyMessage}</p>
      )}

      {/* No wrapper overflow: a scrollport that never scrolls silently kills a sticky
          <th>, so <main> is the scrollport. border-separate keeps the th's underline
          travelling with the cell — under border-collapse it stays behind. */}
      {!loading && items.length > 0 && (
        <div>
          <table className="w-full border-separate border-spacing-0">
            <thead>
              <tr>
                {columns.map((col) => (
                  <th
                    key={col}
                    onClick={() => toggleSort(col)}
                    onKeyDown={(e) => { if (e.key === 'Enter' || e.key === ' ') toggleSort(col); }}
                    tabIndex={0}
                    aria-sort={sort?.key === col ? (sort.dir === 'asc' ? 'ascending' : 'descending') : 'none'}
                    className={`${TH} text-left py-3 px-4 cursor-pointer hover:text-[#e4e4e7]`}
                  >
                    {columnLabels?.[col] ?? col.replace(/_/g, ' ')}
                    {caret(col)}
                  </th>
                ))}
                {extraColumns && Object.keys(extraColumns).map(
                  (key) => extraColumns[key] && (
                    <th
                      key={key}
                      onClick={() => toggleSort(key)}
                      onKeyDown={(e) => { if (e.key === 'Enter' || e.key === ' ') toggleSort(key); }}
                      tabIndex={0}
                      aria-sort={sort?.key === key ? (sort.dir === 'asc' ? 'ascending' : 'descending') : 'none'}
                      className={`${TH} text-left py-3 px-4 cursor-pointer hover:text-[#e4e4e7]`}
                    >
                      {typeof extraColumns[key] === 'function' ? <span /> : extraColumns[key]}
                      {caret(key)}
                    </th>
                  )
                )}
                {(onRowAction || (onDelete && onEdit)) && (
                  <th className={`${TH} py-3 px-2 w-24`} />
                )}
              </tr>
            </thead>
            <tbody>
              {sortedItems.map((item, idx) => (
                <tr key={(item.id as number) ?? idx} onClick={() => onRowClick?.(item)} className={`group cursor-pointer hover:bg-[#27272a] transition-colors duration-150 ${rowClassName?.(item) ?? ''}`}>
                  {columns.map((col) => (
                    <td key={col} className="py-3 px-4 text-sm text-[#e4e4e7]">
                      {cellRenderer(col, item)}
                    </td>
                  ))}
                  {extraColumns && Object.keys(extraColumns).map(
                    (key) => extraColumns[key] && (
                      <td key={key} className="py-3 px-4 text-sm text-[#e4e4e7]">
                        {typeof extraColumns[key] === 'function'
                          ? extraColumns[key](item)
                          : cellRenderer(key, item)}
                      </td>
                    )
                  )}
                  {(onRowAction || (onDelete && onEdit)) && (
                    <td className="py-3 px-2 text-sm text-[#e4e4e7] w-24 text-right">
                      {(onRowAction ? onRowAction(item) : null)}
                      {onEdit && (
                        <button
                          className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-amber-500/20 text-amber-400 hover:text-amber-500"
                          onClick={(e: React.MouseEvent) => { e.stopPropagation(); onEdit(item); }}
                          title="Edit"
                        >
                          <svg xmlns="http://www.w3.org/2000/svg" className="w-3 h-3" viewBox="0 0 20 20" fill="currentColor"><path d="M17.352 4.648a2.5 2.5 0 00-3.536 0l-9.124 9.124a1 1 0 00-.226.39l-1.145 3.716a.5.5 0 00.612.612l3.716-1.145a1 1 0 00.39-.226l9.124-9.124a2.5 2.5 0 000-3.536z" /></svg>
                        </button>
                      )}
                      {onDelete && (
                        <button
                          className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500"
                          onClick={(e: React.MouseEvent) => { e.stopPropagation(); onDelete((item as any).id); }}
                          title="Delete"
                        >
                          <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M3 6h18" /><path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" /><path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" /></svg>
                        </button>
                      )}
                    </td>
                  )}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};

export default DataPage;
