import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import {
  buildGenealogyForest,
  findGenealogyNode,
  visibleRows,
  type AssetGenealogyNode,
  type VisibleGenealogyRow,
} from '../utils/genealogy';
import { formatPrice } from '../utils/money';
import { CATEGORY_MAP } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';
import { PROCUREMENT_COLORS, PROCUREMENT_TYPES } from '../constants/assetOptions';
import LabelBubble from './LabelBubble';
import LowerBoundArrow from './LowerBoundArrow';

// Grid templates shared by the sticky header and every row so columns align
// across depths. Widget (trimmed): Asset | Unit | Total | BOM. Page adds
// Procurement | Category | Status | Version | Items between Asset and prices.
const WIDGET_GRID = 'minmax(0,1fr) 5.5rem 6rem 2.75rem';
const PAGE_GRID = 'minmax(0,1fr) 6rem 4.5rem 4.5rem 4.5rem 3rem 5.5rem 6rem 2.75rem';

const flattenNodes = (nodes: AssetGenealogyNode[]): AssetGenealogyNode[] =>
  nodes.flatMap((n) => [n, ...flattenNodes(n.children)]);


interface TreeState {
  expanded: Set<string>;
  selectedUid: string | null;
  highlightUid: string | null;
  toggle: (uid: string) => void;
  entryRef: (el: HTMLDivElement | null) => void;
}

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
  versionLabels: Map<number, string>;
}> = ({ row, st, grid, full, vendorNames, versionLabels }) => {
  const { node, depth } = row;
  const open = st.expanded.has(node.uid);
  const hasKids = node.children.length > 0;
  const isEntry = st.highlightUid != null && node.uid === st.highlightUid;
  const isAsset = node.kind === 'asset';
  const label = isAsset ? node.code : node.title;

  // Price pair mirrors XBomItem: lime unit roll-up, green unit × edge qty,
  // lower-bound arrow while the subtree still holds unpriced items.
  const unit = isAsset ? node.rolledUpCost : undefined;
  const unitNum = unit == null ? NaN : Number(unit);
  const lb = isAsset && (node.unpricedCount ?? 0) > 0;
  const qty = isAsset ? node.quantity : undefined;
  const totalNum = Number.isFinite(unitNum) && qty != null ? unitNum * qty : null;

  const statusKey = isAsset ? node.status : undefined;
  const statusLabel = (isAsset ? node.statusLabel ?? node.status : undefined) ?? '—';
  const statusShort = isAsset ? node.statusShort : undefined;
  const catKey = isAsset ? node.category : undefined;
  const categoryShort = isAsset ? node.categoryShort : undefined;
  const catLabel = (catKey ? CATEGORY_MAP[catKey]?.label : undefined) ?? catKey ?? '—';
  const ptKey = (isAsset ? node.procurementType : undefined) ?? '';
  const ptLabel = PROCUREMENT_TYPES.find((pt) => pt.key === ptKey)?.label ?? ptKey;
  const vendorName = isAsset && node.vendorId != null ? vendorNames.get(node.vendorId) : undefined;
  const versionLabel = isAsset && node.versionId != null ? versionLabels.get(node.versionId) : undefined;
  const bomItemCount = isAsset ? node.bomItemCount : null;

  const metaCls = 'truncate text-xs text-[#a1a1aa]';
  return (
    <li>
      <div
        ref={isEntry ? st.entryRef : undefined}
        // Whole row opens the asset; the chevron stops propagation for collapse.
        onClick={() => { if (isAsset) moduleNavigator.navigateTo(`/asset/${node.id}`); }}
        style={{ gridTemplateColumns: grid }}
        className={`grid cursor-pointer items-center gap-1.5 border-b border-[#27272a]/50 px-1 py-1 transition-colors ${
          node.uid === st.selectedUid
            ? 'bg-violet-500/15 ring-1 ring-violet-400'
            : isEntry
              ? 'ring-1 ring-violet-500/60 hover:bg-[#27272a]'
              : 'hover:bg-[#27272a]'
        }`}
      >
        <div className="flex min-w-0 items-center gap-1.5" style={{ paddingLeft: depth * 12 }}>
          {hasKids ? (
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
          {isAsset ? (
            <>
              <span className="shrink-0 text-[10px] uppercase tracking-wide text-[#71717a]">{node.code}</span>
              <button
                type="button"
                onClick={(e) => { e.stopPropagation(); moduleNavigator.navigateTo(`/asset/${node.id}`); }}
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
            <span className={metaCls}>
              {catKey && CATEGORY_MAP[catKey] ? <LabelBubble label={catLabel} short={categoryShort} color={CATEGORY_MAP[catKey]} /> : catLabel}
            </span>
            <span className={metaCls}>
              {statusKey ? <LabelBubble label={statusLabel} short={statusShort} color={STATUS_COLORS[statusKey]} /> : statusLabel}
            </span>
            <span className={metaCls}>{versionLabel ?? '—'}</span>
            <span className="text-right text-xs text-[#a1a1aa]">{bomItemCount ?? '—'}</span>
          </>
        )}
        <span className="truncate text-right text-xs text-[#a3e635]">{lb && <LowerBoundArrow small />}{formatPrice(unit)}</span>
        <span className="truncate text-right text-xs text-[#34d399]">
          {qty == null ? '—' : <>{lb && <LowerBoundArrow small />}{formatPrice(totalNum)}</>}
        </span>
        <span className="shrink-0 text-right text-[10px] text-[#71717a]">{qty != null ? `×${qty}` : ''}</span>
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
  const [versionLabels, setVersionLabels] = useState<Map<number, string>>(new Map());
  const scrolledToEntry = useRef(false);
  const scrollRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    let cancelled = false;
    Promise.all([api.assets.getAll(), api.xboms.getAll(), api.xbomItems.getAll()])
      .then(([assets, boms, items]) => {
        if (cancelled) return;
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

  // Vendor/version lookups for the full-page metadata columns; both endpoints
  // serialize snake_case. The widget shows neither column, so it skips these.
  useEffect(() => {
    if (rootId != null) return;
    let cancelled = false;
    api.vendors.getAll()
      .then((data: any) => {
        if (cancelled || !Array.isArray(data)) return;
        setVendorNames(new Map(data.map((v: any): [number, string] => [v.id, v.vendor_name])));
      })
      .catch(() => {});
    api.assetVersions.getAll()
      .then((data: any) => {
        if (cancelled || !Array.isArray(data)) return;
        // Same label expression as the Assets page.
        setVersionLabels(new Map(data.map((av: any): [number, string] => [
          av.id,
          av.format_type ? `${av.version_string} (${av.format_type})` : String(av.version_string),
        ])));
      })
      .catch(() => {});
    return () => { cancelled = true; };
  }, [rootId]);

  const highlightUid = useMemo(() => {
    if (!forest || highlightId == null) return null;
    return findGenealogyNode(forest, highlightId)?.uid ?? null;
  }, [forest, highlightId]);

  // Defaults: the widget opens its root; the page opens the whole forest and
  // selects + scrolls to the entry asset.
  useEffect(() => {
    if (!forest) return;
    scrolledToEntry.current = false;
    setExpanded(
      rootId != null
        ? new Set(forest.length > 0 ? [forest[0].uid] : [])
        : new Set(flattenNodes(forest).map((n) => n.uid)),
    );
    setSelectedUid(highlightUid);
  }, [forest, rootId, highlightUid]);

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

  const st: TreeState = { expanded, selectedUid, highlightUid, toggle, entryRef };

  const rows = useMemo(() => visibleRows(forest ?? [], expanded), [forest, expanded]);

  const mode = rootId != null
    ? {
        grid: WIDGET_GRID,
        headers: ['Asset', 'Unit Price', 'Total Price', 'BOM'],
        right: [1, 2, 3],
        full: false,
      }
    : {
        grid: PAGE_GRID,
        headers: ['Asset', 'Procurement', 'Category', 'Status', 'Version', 'Items', 'Unit Price', 'Total Price', 'BOM'],
        right: [5, 6, 7, 8],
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
                  versionLabels={versionLabels}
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