import React, { useEffect, useRef, useState } from 'react';

export interface SearchSelectOption {
  id: number;
  label: string;
  /** Secondary line — a BOM version, an asset code, etc. */
  sublabel?: string;
  /** Right-aligned trailing text — a BOM's line-item count, say. */
  meta?: string;
}

interface SearchSelectProps {
  /** Server-backed substring search, called with the trimmed query. */
  fetchQuery: (q: string) => Promise<SearchSelectOption[]>;
  onSelect: (option: SearchSelectOption) => void;
  /** When set, a "Create new …" option appears once the results are empty. */
  onCreate?: (query: string) => void;
  createLabel?: string;
  placeholder?: string;
  disabled?: boolean;
  /** Label of an already-chosen option, shown above the input. */
  selectedLabel?: string | null;
  /** Clears that choice; omit to hide the clear button. */
  onClear?: () => void;
}

/**
 * Debounced substring-search combobox. Shared by the Edit-Asset BOM picker and
 * the BOM line-item asset picker; both search server-side because the
 * underlying tables grow.
 */
const SearchSelect: React.FC<SearchSelectProps> = ({
  fetchQuery,
  onSelect,
  onCreate,
  createLabel = 'Create new',
  placeholder = 'Search…',
  disabled = false,
  selectedLabel,
  onClear,
}) => {
  const [query, setQuery] = useState('');
  const [options, setOptions] = useState<SearchSelectOption[]>([]);
  const [loading, setLoading] = useState(false);
  const [open, setOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const boxRef = useRef<HTMLDivElement>(null);

  // Held in a ref so callers can pass an inline arrow without re-firing the
  // effect on every render.
  const fetchRef = useRef(fetchQuery);
  fetchRef.current = fetchQuery;

  // An empty query lists the first page, so the picker is usable before typing.
  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    const timer = setTimeout(() => {
      fetchRef.current(query.trim())
        .then((res) => { if (!cancelled) { setOptions(res); setError(null); } })
        .catch((err) => { if (!cancelled) { setOptions([]); setError(err instanceof Error ? err.message : String(err)); } })
        .finally(() => { if (!cancelled) setLoading(false); });
    }, 250);
    return () => { cancelled = true; clearTimeout(timer); };
  }, [query]);

  useEffect(() => {
    const onMouseDown = (e: MouseEvent) => {
      if (boxRef.current && !boxRef.current.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', onMouseDown);
    return () => document.removeEventListener('mousedown', onMouseDown);
  }, []);

  const trimmed = query.trim();

  return (
    <div ref={boxRef} className="relative">
      {selectedLabel && (
        <div className="mb-1.5 flex items-center justify-between gap-2 rounded-md border border-[#3f3f46] bg-[#27272a] px-3 py-2">
          <span className="text-sm text-[#fafafa] truncate" title={selectedLabel}>{selectedLabel}</span>
          {onClear && (
            <button
              type="button"
              onClick={onClear}
              className="shrink-0 text-xs text-[#a1a1aa] hover:text-[#f87171] transition-colors duration-150"
            >
              Clear
            </button>
          )}
        </div>
      )}
      <input
        type="text"
        value={query}
        disabled={disabled}
        onChange={(e) => { setQuery(e.target.value); setOpen(true); }}
        onFocus={() => setOpen(true)}
        placeholder={placeholder}
        className="w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a] disabled:opacity-50"
      />
      {open && (
        <div className="absolute z-20 mt-1 w-full max-h-64 overflow-auto rounded-md border border-[#3f3f46] bg-[#18181b] shadow-lg">
          {loading && <p className="px-3 py-2 text-sm text-[#71717a]">Searching…</p>}
          {!loading && error && <p className="px-3 py-2 text-sm text-[#f87171]">{error}</p>}
          {!loading && !error && options.map((o) => (
            <button
              key={o.id}
              type="button"
              onClick={() => { onSelect(o); setOpen(false); setQuery(''); }}
              className="block w-full text-left px-3 py-2 text-sm text-[#e4e4e7] hover:bg-[#27272a]"
            >
              <span className="flex items-baseline justify-between gap-2">
                <span className="min-w-0 truncate">
                  {o.label}
                  {o.sublabel && <span className="ml-2 text-xs text-[#71717a]">{o.sublabel}</span>}
                </span>
                {o.meta && <span className="shrink-0 text-xs text-[#a1a1aa]">{o.meta}</span>}
              </span>
            </button>
          ))}
          {!loading && !error && options.length === 0 && !onCreate && (
            <p className="px-3 py-2 text-sm text-[#71717a]">No matches.</p>
          )}
          {!loading && !error && options.length === 0 && onCreate && (
            <button
              type="button"
              onClick={() => { onCreate(trimmed); setOpen(false); }}
              className="block w-full text-left px-3 py-2 text-sm text-violet-400 hover:bg-[#27272a]"
            >
              + {createLabel} &ldquo;{trimmed}&rdquo;
            </button>
          )}
        </div>
      )}
    </div>
  );
};

export default SearchSelect;