import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import { buildGenealogyForest, findGenealogyNode, type AssetGenealogyNode } from '../utils/genealogy';

const flattenNodes = (nodes: AssetGenealogyNode[]): AssetGenealogyNode[] =>
  nodes.flatMap((n) => [n, ...flattenNodes(n.children)]);

interface TreeState {
  expanded: Set<string>;
  selectedUid: string | null;
  highlightUid: string | null;
  toggle: (uid: string) => void;
  select: (uid: string) => void;
  entryRef: (el: HTMLDivElement | null) => void;
}

/**
 * One row of the left-aligned file tree: chevron toggle, asset code, clickable
 * name (navigates to the asset), ×quantity suffix. Children render nested
 * under an indent guide when expanded.
 */
const GenealogyRow: React.FC<{ node: AssetGenealogyNode; st: TreeState }> = ({ node, st }) => {
  const open = st.expanded.has(node.uid);
  const hasKids = node.children.length > 0;
  const isEntry = st.highlightUid != null && node.uid === st.highlightUid;
  const label = node.kind === 'asset' ? node.code : node.title;
  return (
    <li>
      <div
        ref={isEntry ? st.entryRef : undefined}
        onClick={() => st.select(node.uid)}
        className={`flex cursor-pointer items-center gap-1.5 rounded px-1 py-1 transition-colors ${
          node.uid === st.selectedUid
            ? 'bg-violet-500/15 ring-1 ring-violet-400'
            : isEntry
              ? 'ring-1 ring-violet-500/60 hover:bg-[#27272a]'
              : 'hover:bg-[#27272a]'
        }`}
      >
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
        {node.kind === 'asset' ? (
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
        {node.quantity != null && (
          <span className="ml-auto shrink-0 pl-2 text-[10px] text-[#71717a]">×{node.quantity}</span>
        )}
      </div>
      {hasKids && open && (
        <ul className="ml-[0.7rem] border-l border-[#27272a] pl-1.5">
          {node.children.map((c) => (
            <GenealogyRow key={c.uid} node={c} st={st} />
          ))}
        </ul>
      )}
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

  const st: TreeState = { expanded, selectedUid, highlightUid, toggle, select: setSelectedUid, entryRef };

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
          <ul>
            {forest.map((n) => (
              <GenealogyRow key={n.uid} node={n} st={st} />
            ))}
          </ul>
        )}
      </div>
    </aside>
  );
};

export default AssetGenealogyTree;