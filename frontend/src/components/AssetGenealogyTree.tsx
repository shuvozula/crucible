import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import {
  buildGenealogyForest,
  findGenealogyNode,
  visibleRows,
  type AssetGenealogyNode,
  type VisibleGenealogyRow,
} from '../utils/genealogy';
import {
  buildFilterPredicate,
  chipToText,
  filterGenealogy,
  parseExpressionList,
  readChips,
  storeChips,
  FIELD_LABELS,
  resolveEnumValue,
  suggestGenealogyQuery,
  type GenealogyChip,
  type GenealogyField,
} from '../utils/genealogySearch';
import { CATEGORY_MAP, EQUIPMENT_TAG } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';
import { PROCUREMENT_COLORS, PROCUREMENT_TYPES } from '../constants/assetOptions';
import { BOM_LEVEL_COLORS, BOM_LEVEL_LABELS } from '../constants/bomLevels';
import LabelBubble from './LabelBubble';
import { renderValue } from '../pages/DataPage';

// Grid templates shared by the sticky header and every row so columns align
// across depths. Widget (trimmed): Asset | BOM Level | BOM Qty | On Hand. Page
// adds Procurement | Category | Status between Asset and the level.
const WIDGET_GRID = 'minmax(0,1fr) 6rem 3rem 3.25rem';
// Category column carries two bubbles for equipment assets (fix 2026-12-18) — wider than Status.
const PAGE_GRID = 'minmax(0,1fr) 6rem 8.5rem 4.5rem 6rem 3rem 3.25rem';

// Committed filter chips survive page navigation under this localStorage key.
const CHIP_STORAGE_KEY = 'genealogy-filter-chips';

const flattenNodes = (nodes: AssetGenealogyNode[]): AssetGenealogyNode[] =>
  nodes.flatMap((n) => [n, ...flattenNodes(n.children)]);


interface TreeState {
  expanded: Set<string>;
  selectedUid: string | null;
  highlightUid: string | null;
  /** While a search filters the forest every survivor is force-expanded, so
   *  the chevrons freeze — there is nothing left to collapse. */
  filtering: boolean;
  /** Uids the active filter matches directly — those rows get the glow. */
  matchUids: Set<string>;
  toggle: (uid: string) => void;
  entryRef: (el: HTMLDivElement | null) => void;
  visitAsset: (id: number) => void;
}

/** Chip bubble palette per enum field — the same colors the table cells use. */
const paletteFor = (field: GenealogyField): Record<string, { text: string; bg: string }> | null =>
  field === 'procurement'
    ? PROCUREMENT_COLORS
    : field === 'category'
      ? CATEGORY_MAP
      : field === 'status'
        ? STATUS_COLORS
        : field === 'bomLevel'
          ? BOM_LEVEL_COLORS
          : null;

/**
 * One committed DSL expression as a chip: clicking the body moves its source
 * text back into the search box, × removes it. `>`/`>=` glyphs run green on
 * light-green, `<`/`<=` red; enum values ride LabelBubble with the table's
 * palettes, numeric and name/code values stay plain text.
 */
const GenealogyFilterChip: React.FC<{
  chip: GenealogyChip;
  onEdit: () => void;
  onRemove: () => void;
}> = ({ chip, onEdit, onRemove }) => {
  const palette = paletteFor(chip.field);
  const opStyle =
    chip.op === '>' || chip.op === '>='
      ? { color: '#34d399', backgroundColor: 'rgba(52,211,153,0.12)' }
      : chip.op === '<' || chip.op === '<='
        ? { color: '#f87171', backgroundColor: 'rgba(248,113,113,0.12)' }
        : undefined;
  return (
    <span className="inline-flex max-w-full items-center gap-1 rounded-full border border-[#3f3f46] bg-[#27272a] px-2 py-0.5 text-[11px]">
      <button type="button" onClick={onEdit} title="Click to edit" className="inline-flex min-w-0 items-center gap-1">
        {chip.field === 'name' ? (
          <span className="truncate">🔍 {chip.values.join(' | ')}</span>
        ) : (
          <>
            <span className="shrink-0 text-[#a1a1aa]">{FIELD_LABELS[chip.field]}</span>
            <span
              className={`shrink-0 rounded px-1 font-semibold ${opStyle ? '' : 'text-[#a1a1aa]'}`}
              style={opStyle}
            >
              {chip.op}
            </span>
            {chip.values.map((v, i) => {
              const opt = palette ? resolveEnumValue(chip.field, v) : null;
              const color = opt && palette ? palette[opt.key] : undefined;
              return opt && color ? (
                <LabelBubble key={i} label={opt.label} color={color} />
              ) : (
                <span key={i} className="truncate text-[#e4e4e7]">{v}</span>
              );
            })}
          </>
        )}
      </button>
      <button
        type="button"
        onClick={onRemove}
        aria-label={`Remove filter ${chipToText(chip)}`}
        className="shrink-0 text-[#71717a] transition-colors hover:text-[#f87171]"
      >
        ×
      </button>
    </span>
  );
};

/**
 * One row of the tree-table: tree cell (chevron + code + clickable name,
 * indented by depth) then the metadata columns. Collapse lives in
 * `visibleRows` — a collapsed subtree simply renders no rows.
 */
const GenealogyRow: React.FC<{
  row: VisibleGenealogyRow;
  st: TreeState;
  grid: string;
  full: boolean;
  vendorNames: Map<number, string>;
  /** On-hand inventory counts by asset id — an uncounted asset reads as 0. */
  stock: Map<number, number>;
}> = ({ row, st, grid, full, vendorNames, stock }) => {
  const { node, depth } = row;
  const open = st.expanded.has(node.uid);
  const hasKids = node.children.length > 0;
  const isEntry = st.highlightUid != null && node.uid === st.highlightUid;
  const isMatch = st.matchUids.has(node.uid);
  const isAsset = node.kind === 'asset';
  const isCloud = node.kind === 'cloud';
  const label = isAsset ? node.code : isCloud ? `${node.count} hidden` : node.title;

  // BOM level of the edge that references this asset, bubbled as the BOM
  // pages bubble it; roots — no referencing BOM item — carry none.
  const level =
    node.bomLevel != null
      ? { key: node.bomLevel, label: BOM_LEVEL_LABELS[node.bomLevel] ?? node.bomLevel }
      : undefined;
  const qty = isAsset ? node.quantity : undefined;
  // No inventory row reads as 0 — nothing on hand, same as a counted zero.
  const onHand = node.kind === 'asset' ? stock.get(node.id) ?? 0 : undefined;

  const statusKey = isAsset ? node.status : undefined;
  const statusLabel = (isAsset ? node.statusLabel ?? node.status : undefined) ?? '—';
  const statusShort = isAsset ? node.statusShort : undefined;
  const catKey = isAsset ? node.category : undefined;
  const categoryShort = isAsset ? node.categoryShort : undefined;
  const isEquipment = isAsset && node.isEquipment === true;
  const catLabel = (catKey ? CATEGORY_MAP[catKey]?.label : undefined) ?? catKey ?? '—';
  const ptKey = (isAsset ? node.procurementType : undefined) ?? '';
  const ptLabel = PROCUREMENT_TYPES.find((pt) => pt.key === ptKey)?.label ?? ptKey;
  const vendorName = isAsset && node.vendorId != null ? vendorNames.get(node.vendorId) : undefined;

  const metaCls = 'truncate text-xs text-[#a1a1aa]';
  return (
    <li>
      <div
        ref={node.uid === st.selectedUid ? st.entryRef : undefined}
        // Whole row opens the asset; the chevron stops propagation for collapse.
        // Cloud rows are static markers — never clickable.
        onClick={() => { if (isAsset) st.visitAsset(node.id); }}
        style={{ gridTemplateColumns: grid }}
        className={`grid items-center gap-1.5 border-b border-[#27272a]/50 px-1 py-1 ${
          isCloud
            ? ''
            : `cursor-pointer transition-colors ${
                node.uid === st.selectedUid
                  ? 'bg-violet-500/15 ring-1 ring-violet-400'
                  : isMatch
                    ? 'bg-emerald-400/10 hover:bg-emerald-400/20'
                    : isEntry
                      ? 'ring-1 ring-violet-500/60 hover:bg-[#27272a]'
                      : 'hover:bg-[#27272a]'
              }`
        } ${onHand === 0 ? 'opacity-50' : ''}`}
      >
        <div className="flex min-w-0 items-center gap-1.5" style={{ paddingLeft: depth * 12 }}>
          {hasKids && !st.filtering ? (
            <button
              type="button"
              aria-expanded={open}
              aria-label={`${open ? 'Collapse' : 'Expand'} ${label}`}
              onClick={(e) => { e.stopPropagation(); st.toggle(node.uid); }}
              className="shrink-0 text-[#71717a] transition-colors hover:text-[#e4e4e7]"
            >
              <svg
                className={`h-3.5 w-3.5 transition-transform ${open ? 'rotate-90' : ''}`}
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              >
                <path d="M9 18l6-6-6-6" />
              </svg>
            </button>
          ) : (
            <span className="w-3.5 shrink-0" />
          )}
          {isCloud ? (
            // Hidden-subtree marker: static, the count lives in the tooltip.
            <span
              className="truncate text-xs text-[#71717a]"
              title={`${node.count} hidden ${node.count === 1 ? 'node' : 'nodes'}`}
            >
              ☁ ({node.count} children)
            </span>
          ) : isAsset ? (
            <>
              <span className="shrink-0 text-[10px] uppercase tracking-wide text-[#71717a]">{node.code}</span>
              <button
                type="button"
                onClick={(e) => { e.stopPropagation(); st.visitAsset(node.id); }}
                className="truncate text-left text-xs font-medium text-[#fafafa] transition-colors hover:text-violet-300"
                title={`Open ${node.code} — ${node.name}`}
              >
                {node.name}
              </button>
            </>
          ) : (
            // Reserved artifact render path — the assembler never produces artifacts yet.
            <span className="truncate text-xs italic text-[#a1a1aa]">{node.title}</span>
          )}
        </div>
        {full && (
          <>
            <span className={metaCls}>
              {ptKey ? <LabelBubble label={ptLabel} color={PROCUREMENT_COLORS[ptKey]} tip={vendorName ?? ptLabel} /> : '—'}
            </span>
            <span className="flex min-w-0 items-center gap-1">
              {catKey && CATEGORY_MAP[catKey] ? <LabelBubble label={catLabel} short={categoryShort} color={CATEGORY_MAP[catKey]} /> : <span className="truncate text-xs text-[#a1a1aa]">{catLabel}</span>}
              {isEquipment && <LabelBubble label={EQUIPMENT_TAG.label} color={EQUIPMENT_TAG} />}
            </span>
            <span className={metaCls}>
              {statusKey ? <LabelBubble label={statusLabel} short={statusShort} color={STATUS_COLORS[statusKey]} /> : statusLabel}
            </span>
          </>
        )}
        <span className={metaCls}>
          {level ? (
            <LabelBubble label={level.label} short={level.label} color={BOM_LEVEL_COLORS[level.key]} />
          ) : (
            '—'
          )}
        </span>
        <span className="truncate text-right text-xs text-[#a1a1aa]">{qty != null ? `×${qty}` : '—'}</span>
        {onHand == null ? renderValue(null) : (
          <span className={`truncate text-right text-xs tabular-nums ${onHand === 0 ? 'font-semibold text-red-400' : 'text-[#34d399]'}`}>{onHand}</span>
        )}
      </div>
    </li>
  );
};

interface AssetGenealogyTreeProps {
  /** Widget mode: render only the subtree rooted at this asset (root expanded, deeper levels behind toggles). */
  rootId?: number | null;
  /** Full-page mode: highlight, scroll into view and select this asset (first occurrence). */
  highlightId?: number | null;
  /** Tailwind height class for the scroll area. */
  heightClass?: string;
}

const AssetGenealogyTree: React.FC<AssetGenealogyTreeProps> = ({
  rootId = null,
  highlightId = null,
  heightClass = 'max-h-72',
}) => {
  const [forest, setForest] = useState<AssetGenealogyNode[] | null>(null);
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const [selectedUid, setSelectedUid] = useState<string | null>(null);
  const [vendorNames, setVendorNames] = useState<Map<number, string>>(new Map());
  const [stock, setStock] = useState<Map<number, number>>(new Map());
  // Search (page mode only): committed chips plus the live box. Chips persist
  // across navigation as round-trip text; re-parsing on load drops stale ones.
  const [query, setQuery] = useState('');
  const [chips, setChips] = useState<GenealogyChip[]>(() => {
    try {
      return readChips(localStorage.getItem(CHIP_STORAGE_KEY));
    } catch {
      return []; // storage unavailable — filters just start empty
    }
  });
  const [parseError, setParseError] = useState(false);
  // Autocomplete dropdown: open while typing (Escape/blur closes it), plus the
  // highlighted option index (-1 = none).
  const [suggestOpen, setSuggestOpen] = useState(false);
  const [activeSuggest, setActiveSuggest] = useState(-1);
  const scrolledToEntry = useRef(false);
  const scrollRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    try {
      localStorage.setItem(CHIP_STORAGE_KEY, storeChips(chips));
    } catch {
      /* storage unavailable — chips just won't survive navigation */
    }
  }, [chips]);

  useEffect(() => {
    let cancelled = false;
    Promise.all([api.assets.getAll(), api.xboms.getAll(), api.xbomItems.getAll(), api.inventory.getAll()])
      .then(([assets, boms, items, inventory]) => {
        if (cancelled) return;
        setStock(new Map((Array.isArray(inventory) ? inventory : []).map((r: any): [number, number] => [r.asset_id, r.quantity])));
        const built = buildGenealogyForest(
          Array.isArray(assets) ? assets : [],
          Array.isArray(boms) ? boms : [],
          Array.isArray(items) ? items : [],
        );
        if (rootId != null) {
          const sub = findGenealogyNode(built, rootId);
          setForest(sub ? [sub] : []);
        } else {
          setForest(built);
        }
      })
      .catch(() => {
        if (!cancelled) setForest([]);
      });
    return () => { cancelled = true; };
  }, [rootId]);

  // Vendor lookup for the full-page Procurement column's tooltip; the endpoint
  // serializes snake_case. The widget shows no such column, so it skips this.
  useEffect(() => {
    if (rootId != null) return;
    let cancelled = false;
    api.vendors.getAll()
      .then((data: any) => {
        if (cancelled || !Array.isArray(data)) return;
        setVendorNames(new Map(data.map((v: any): [number, string] => [v.id, v.vendor_name])));
      })
      .catch(() => {});
    return () => { cancelled = true; };
  }, [rootId]);

  const highlightUid = useMemo(() => {
    if (!forest || highlightId == null) return null;
    return findGenealogyNode(forest, highlightId)?.uid ?? null;
  }, [forest, highlightId]);

  // Defaults: the widget opens its root; the page opens the whole forest and
  // selects + scrolls to the entry asset — or, in page mode, to the asset the
  // user last opened from this tree (visitAsset's sessionStorage memory).
  useEffect(() => {
    if (!forest) return;
    scrolledToEntry.current = false;
    setExpanded(
      rootId != null
        ? new Set(forest.length > 0 ? [forest[0].uid] : [])
        : new Set(flattenNodes(forest).map((n) => n.uid)),
    );
    let restored: string | null = null;
    if (rootId == null && highlightId != null) {
      const stored = Number(sessionStorage.getItem(`genealogy-focus:${highlightId}`));
      if (Number.isInteger(stored) && stored > 0) {
        restored = findGenealogyNode(forest, stored)?.uid ?? null;
      }
    }
    setSelectedUid(restored ?? highlightUid);
  }, [forest, rootId, highlightUid, highlightId]);

  const toggle = (uid: string) =>
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(uid)) next.delete(uid);
      else next.add(uid);
      return next;
    });

  const entryRef = useCallback((el: HTMLDivElement | null) => {
    if (!el || scrolledToEntry.current) return;
    scrolledToEntry.current = true;
    // Center inside the tree's own scroll box only: scrollIntoView also walks
    // ancestor scrollers, which desyncs the fixed app shell on same-module nav.
    const sc = scrollRef.current;
    if (!sc) return;
    const delta = el.getBoundingClientRect().top - sc.getBoundingClientRect().top;
    sc.scrollTop = Math.max(0, Math.min(sc.scrollTop + delta - (sc.clientHeight - el.clientHeight) / 2, sc.scrollHeight - sc.clientHeight));
  }, []);

  // Page mode remembers the last asset opened from this tree, per route entry;
  // the load effect above restores it. Widget mode just navigates.
  const visitAsset = useCallback((id: number) => {
    if (rootId == null && highlightId != null) {
      sessionStorage.setItem(`genealogy-focus:${highlightId}`, String(id));
    }
    moduleNavigator.navigateTo(`/asset/${id}`);
  }, [rootId, highlightId]);

  // Search (page mode): chips AND together; the live box parses as one more
  // chip, or — when it is not an expression — filters by name substring.
  const filtering = chips.length > 0 || query.trim() !== '';
  const suggestions = useMemo(() => suggestGenealogyQuery(query), [query]);
  const suggestVisible = suggestOpen && suggestions.length > 0;
  const activeIdx =
    suggestVisible && activeSuggest >= 0 && activeSuggest < suggestions.length ? activeSuggest : -1;
  const predicate = useMemo(() => buildFilterPredicate(chips, query, stock), [chips, query, stock]);
  const filteredForest = useMemo(
    () => (filtering && forest ? filterGenealogy(forest, predicate) : null),
    [filtering, forest, predicate],
  );
  // Survivors are force-expanded (the kept chain is already minimal) and the
  // chevrons freeze; clearing the filter restores the normal expanded state.
  const rows = useMemo(
    () =>
      filteredForest
        ? visibleRows(filteredForest, new Set(flattenNodes(filteredForest).map((n) => n.uid)))
        : visibleRows(forest ?? [], expanded),
    [forest, expanded, filteredForest],
  );
  // Matched asset occurrences in the unfiltered forest: the count beside the
  // chips, plus the uids whose rows get the gentle glow. Uids are path-joined,
  // so a diamond occurrence lands once per path — size equals the count.
  const { matchCount, matchUids } = useMemo(() => {
    const uids = new Set<string>();
    if (filtering && forest) {
      const walk = (nodes: AssetGenealogyNode[]): void => {
        for (const n of nodes) {
          if (n.kind === 'asset' && predicate(n)) uids.add(n.uid);
          walk(n.children);
        }
      };
      walk(forest);
    }
    return { matchCount: uids.size, matchUids: uids };
  }, [filtering, forest, predicate]);

  // Enter: box text commits as one or more chips — `&` joins expressions in a
  // single commit, `|` splits an OR list inside one, bare text becomes name
  // chips. Anything unparseable keeps the text and shows the inline error.
  const commitQuery = () => {
    const text = query.trim();
    if (!text) {
      setParseError(false);
      return;
    }
    const list = parseExpressionList(text);
    if (list) {
      setChips((cs) => [...cs, ...list]);
      setQuery('');
      setParseError(false);
    } else {
      setParseError(true);
    }
  };

  // Accept a suggestion: splice its text over the token the user was typing.
  const acceptSuggestion = (index: number) => {
    const s = suggestions[index];
    if (!s) return;
    setQuery(query.slice(0, s.replaceStart) + s.insert + query.slice(s.replaceEnd));
    setSuggestOpen(false);
    setActiveSuggest(-1);
  };

  const removeChip = (index: number) => setChips((cs) => cs.filter((_, i) => i !== index));
  // Chip click moves its source text back into the box for re-committing.
  const editChip = (index: number) => {
    setQuery(chipToText(chips[index]));
    removeChip(index);
  };

  const st: TreeState = { expanded, selectedUid, highlightUid, filtering, matchUids, toggle, entryRef, visitAsset };

  const mode = rootId != null
    ? {
        grid: WIDGET_GRID,
        headers: ['Asset', 'BOM Level', 'BOM Qty', 'On Hand'],
        right: [2, 3],
        full: false,
      }
    : {
        grid: PAGE_GRID,
        headers: ['Asset', 'Procurement', 'Category', 'Status', 'BOM Level', 'BOM Qty', 'On Hand'],
        right: [5, 6],
        full: true,
      };

  return (
    <aside className="w-full min-w-0 rounded-lg border border-[#27272a] bg-[#1c1c1f] p-4">
      {rootId != null && (
        <div className="mb-2 flex items-center justify-between gap-2">
          <h3 className="text-sm font-semibold text-[#e4e4e7]">Genealogy</h3>
          <button
            type="button"
            onClick={() => moduleNavigator.navigateTo(`/asset-genealogy/${rootId}`)}
            className="text-xs text-violet-400 transition-colors hover:text-violet-300"
          >
            Open full genealogy →
          </button>
        </div>
      )}
      {rootId == null && (
        <div className="mb-2 flex flex-col gap-1.5">
          <div className="relative">
            <input
              type="text"
              value={query}
              onChange={(e) => { setQuery(e.target.value); setParseError(false); setSuggestOpen(true); setActiveSuggest(-1); }}
              onKeyDown={(e) => {
                if (e.key === 'Enter') {
                  // An actively highlighted option is accepted; otherwise Enter commits.
                  if (suggestVisible && activeIdx >= 0) acceptSuggestion(activeIdx);
                  else commitQuery();
                } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
                  if (!suggestions.length) return;
                  e.preventDefault();
                  setSuggestOpen(true);
                  setActiveSuggest((i) =>
                    Math.min(Math.max(i + (e.key === 'ArrowDown' ? 1 : -1), -1), suggestions.length - 1),
                  );
                } else if (e.key === 'Tab') {
                  if (suggestVisible && activeIdx >= 0) { e.preventDefault(); acceptSuggestion(activeIdx); }
                } else if (e.key === 'Escape') {
                  setSuggestOpen(false);
                }
              }}
              onBlur={() => setSuggestOpen(false)}
              role="combobox"
              aria-expanded={suggestVisible}
              aria-controls={suggestVisible ? 'genealogy-suggest-list' : undefined}
              aria-activedescendant={activeIdx >= 0 ? `genealogy-suggest-${activeIdx}` : undefined}
              aria-autocomplete="list"
              autoComplete="off"
              placeholder="Search name, or filter — e.g. procurement = Buy | Make & status = released, bom qty >= 2"
              className="w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]"
            />
            {suggestVisible && (
              <ul
                id="genealogy-suggest-list"
                role="listbox"
                aria-label="Search suggestions"
                className="absolute z-20 mt-1 w-full rounded-md border border-[#3f3f46] bg-[#27272a] py-1 shadow-lg"
              >
                {suggestions.map((s, i) => (
                  <li
                    key={`${i}:${s.insert}`}
                    id={`genealogy-suggest-${i}`}
                    role="option"
                    aria-selected={i === activeIdx}
                    // mousedown (not click) + preventDefault: the input keeps focus, no blur race.
                    onMouseDown={(e) => { e.preventDefault(); acceptSuggestion(i); }}
                    className={`cursor-pointer truncate px-3 py-1.5 text-sm ${i === activeIdx ? 'bg-[#3f3f46] text-[#fafafa]' : 'text-[#e4e4e7]'}`}
                  >
                    {s.insert}
                  </li>
                ))}
              </ul>
            )}
          </div>
          {filtering && (
            <div className="flex flex-wrap items-center gap-1.5">
              {chips.map((chip, i) => (
                <GenealogyFilterChip key={i} chip={chip} onEdit={() => editChip(i)} onRemove={() => removeChip(i)} />
              ))}
              <span className="ml-auto shrink-0 text-xs text-[#71717a]">{matchCount} matches</span>
            </div>
          )}
          {parseError && (
            <p className="text-xs text-[#f87171]">Can't parse — e.g. procurement = Buy | Make</p>
          )}
        </div>
      )}
      <div ref={scrollRef} className={`${heightClass} overflow-y-auto`}>
        {forest === null ? null : forest.length === 0 ? (
          <p className="text-xs text-[#71717a]">No assets to show yet.</p>
        ) : (
          <>
            <div
              className="sticky top-0 z-10 grid gap-1.5 border-b border-[#27272a]/50 bg-[#1c1c1f] px-1 py-1"
              style={{ gridTemplateColumns: mode.grid }}
            >
              {mode.headers.map((h, i) => (
                <span
                  key={h}
                  className={`truncate text-[10px] uppercase tracking-wide text-[#71717a] ${mode.right.includes(i) ? 'text-right' : ''}`}
                >
                  {h}
                </span>
              ))}
            </div>
            <ul>
              {rows.map((r) => (
                <GenealogyRow
                  key={r.node.uid}
                  row={r}
                  st={st}
                  grid={mode.grid}
                  full={mode.full}
                  vendorNames={vendorNames}
                  stock={stock}
                />
              ))}
            </ul>
          </>
        )}
      </div>
    </aside>
  );
};

export default AssetGenealogyTree;