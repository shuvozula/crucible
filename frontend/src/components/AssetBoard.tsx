import React, { useEffect, useMemo, useState } from 'react';
import { api } from '../services/api';
import AssetDetailPanel from './AssetDetailPanel';
import LabelBubble from './LabelBubble';
import { ASSET_CATEGORIES } from '../constants/assetOptions';
import { CATEGORY_MAP, EQUIPMENT_TAG } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';
import { formatMoney } from '../utils/money';
import { buildSwimlanes, categoryKeyOf, rowMatches, type BoardRow } from '../utils/swimlanes';
import { useEdgeAutoScroll } from '../utils/useEdgeAutoScroll';

/**
 * JIRA-style swimlane board — the Development page: one tab per
 * lifecycle category (Part Design, Order & Serialization — production is
 * work-order territory, see BOARD_CATEGORIES), one vertical lane per status
 * of that category, one card per asset. Dragging a card to another lane PUTs
 * the new status (optimistic, reverts on failure); a drop onto a bridge lane
 * also moves the category, and the bridge lane keeps showing the handed-off
 * card (mirrored from the next category's first status). Clicking a card
 * opens a short detail drawer with a link to the full asset page.
 *
 * The board fetches its own rows: the Assets list's items carry its
 * server-side search filter, which must not leak into the board.
 *
 * Dragging within the left or right 20% of the strip auto-scrolls it that way,
 * so a card can be carried to lanes past either viewport edge without a manual scroll.
 *
 * shortcut: native HTML5 drag events — mouse only; @dnd-kit is the upgrade
 * path if touch dragging ever matters.
 */

/** The board ends at the handoff: anything past Queued for Production is a
 *  work order's business, so production gets no tab — handed-off assets show
 *  as mirror cards in the Order & Serialization tab's bridge lane. */
const BOARD_CATEGORIES = ASSET_CATEGORIES.filter((c) => c.key !== 'production');

const AssetBoard: React.FC = () => {
  const [rows, setRows] = useState<BoardRow[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  // Remembered across navigation and hard refresh; a missing/invalid key falls
  // back to the first category.
  const [categoryKey, setCategoryKey] = useState(() =>
    BOARD_CATEGORIES.find((c) => c.key === localStorage.getItem('asset-board-category'))?.key ?? BOARD_CATEGORIES[0].key);
  /** Client-side filter over the board's own rows — the list's search box is server-side. */
  const [query, setQuery] = useState('');
  /** Optimistic status overrides from drags, keyed by asset id; deleted on PUT failure. */
  const [moved, setMoved] = useState<Record<number, string>>({});
  const [dragLane, setDragLane] = useState<string | null>(null);
  const [panelId, setPanelId] = useState<number | null>(null);

  useEffect(() => {
    let cancelled = false;
    api.assets
      .getAll()
      .then((data) => {
        if (cancelled) return;
        // Make only — this board feeds the work-order pipeline, and work orders
        // are in-house manufacturing instructions; Buy/Outsource items don't
        // belong here (the Work-Orders sidebar filters to Make for the same reason).
        setRows((data as BoardRow[]).filter((r) => r.procurementType === 'make'));
        setLoading(false);
      })
      .catch(() => {
        if (cancelled) return;
        setError('Failed to load assets.');
        setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const matches = useMemo(() => rows.filter((r) => rowMatches(r, query)), [rows, query]);

  const lanes = useMemo(
    () =>
      buildSwimlanes(
        matches.map((r) => (moved[r.id] ? { ...r, statusKey: moved[r.id] } : r)),
        categoryKey,
      ),
    [matches, moved, categoryKey],
  );

  const handleDrop = (laneKey: string, e: React.DragEvent) => {
    e.preventDefault();
    setDragLane(null);
    // The optimistic re-render below can detach the drag source, so dragend may
    // never reach React — stop the auto-scroll loop here instead of relying on it.
    stopAutoScroll();
    // "Other" is a display bucket, not a status to move an asset to.
    if (laneKey === 'other') return;
    const id = Number(e.dataTransfer.getData('text/plain'));
    const row = rows.find((r) => r.id === id);
    if (!row) return;
    if ((moved[id] ?? row.statusKey ?? '') === laneKey) return; // same lane: no-op
    setError(null);
    setMoved((m) => ({ ...m, [id]: laneKey }));
    // Bridge lanes hold the next category's first status — carry its category
    // so the asset really lands in that category. The PUT handler reads
    // asset_code/name with unwrap_or("") — carry both so a status-only change
    // can never blank them. Everything else stays NotSet.
    const bridge = lanes.find((l) => l.key === laneKey)?.bridgeOf;
    api.assets
      .update(id, {
        asset_code: row.assetCode ?? row.asset_code ?? '',
        name: row.name ?? '',
        status: laneKey,
        ...(bridge ? { category: bridge } : {}),
      })
      .then(() => {
        // The board fetches once on mount: fold the move back into local rows so
        // the card shows in its new lane without a reload.
        setRows((rs) =>
          rs.map((r) => (r.id === id ? { ...r, statusKey: laneKey, category: bridge ?? r.category } : r)),
        );
      })
      .catch(() => {
        setMoved((m) => {
          const next = { ...m };
          delete next[id];
          return next;
        });
        setError('Failed to update the asset status — the change was reverted.');
      });
  };

  // Drag auto-scroll (amendment 5): the shared edge-zone rAF loop — lanes'
  // dragover events steer it; the drag ending or leaving the strip stops it.
  const { stripRef, autoScrollOver, stopAutoScroll } = useEdgeAutoScroll();

  return (
    <div className="flex flex-col gap-4 p-6">
      <div className="flex items-center gap-2">
        {BOARD_CATEGORIES.map((c) => {
          const active = c.key === categoryKey;
          const tint = CATEGORY_MAP[c.key];
          return (
            <button
              key={c.key}
              type="button"
              onClick={() => { setCategoryKey(c.key); localStorage.setItem('asset-board-category', c.key); }}
              className={
                active
                  ? 'rounded-full border px-3 py-1.5 text-sm font-medium transition-colors'
                  : 'rounded-full border border-[#3f3f46] px-3 py-1.5 text-sm font-medium text-[#a1a1aa] transition-colors hover:border-[#52525b] hover:text-[#e4e4e7]'
              }
              style={active && tint ? { color: tint.text, borderColor: tint.text, backgroundColor: tint.bg } : undefined}
            >
              {c.label} ({matches.filter((r) => categoryKeyOf(r.category) === c.key).length})
            </button>
          );
        })}
        <span className="ml-auto text-xs text-[#71717a]">Drag a card to another lane to change its status</span>
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search by asset code or name…"
          className="w-64 px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]"
        />
      </div>

      {error && (
        <div className="rounded-lg border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] p-3 text-sm text-[#f87171]">
          {error}
        </div>
      )}

      {loading ? (
        <div className="flex justify-center py-16">
          <div className="h-8 w-8 animate-spin rounded-full border-2 border-[#334155] border-t-violet-500" />
        </div>
      ) : (
        // 100vh − shell chrome above and below (header, board padding, footer) so the strip ends at <main>'s bottom.
        <div
          ref={stripRef}
          onDragOver={(e) => autoScrollOver(e.clientX)}
          onDragLeave={(e) => {
            if (!e.currentTarget.contains(e.relatedTarget as Node | null)) stopAutoScroll();
          }}
          className="flex h-[calc(100vh-11.8rem)] gap-3 overflow-x-auto pb-2"
        >
          {lanes.map((lane) => {
            // Bridge lanes carry the next category's tint so the handoff reads at a glance.
            const tint = lane.bridgeOf ? CATEGORY_MAP[lane.bridgeOf as keyof typeof CATEGORY_MAP] : undefined;
            const nextLabel = lane.bridgeOf
              ? ASSET_CATEGORIES.find((c) => c.key === lane.bridgeOf)?.label
              : undefined;
            return (
            <div
              key={lane.key}
              onDragOver={(e) => {
                e.preventDefault();
                setDragLane(lane.key);
              }}
              onDragLeave={(e) => {
                if (e.currentTarget.contains(e.relatedTarget as Node | null)) return;
                setDragLane((cur) => (cur === lane.key ? null : cur));
              }}
              onDrop={(e) => handleDrop(lane.key, e)}
              className={`flex w-72 shrink-0 flex-col rounded-lg border transition-colors ${
                tint ? '' : `bg-[#1c1c1f] ${dragLane === lane.key ? 'border-violet-400' : 'border-[#3f3f46]'}`
              }`}
              style={tint ? { backgroundColor: tint.bg, borderColor: dragLane === lane.key ? '#a78bfa' : tint.text } : undefined}
            >
              <div className="flex items-center gap-2 border-b border-[#27272a] px-3 py-2.5">
                <span
                  className="h-2 w-2 shrink-0 rounded-full"
                  style={{ backgroundColor: tint?.text ?? STATUS_COLORS[lane.key]?.text ?? '#71717a' }}
                />
                <span className="truncate text-xs font-semibold uppercase tracking-wide text-[#a1a1aa]">
                  {lane.label}
                </span>
                <span className="ml-auto text-xs text-[#71717a]">{lane.cards.length}</span>
              </div>
              <div className="flex flex-1 flex-col gap-2 overflow-y-auto p-2">
                {lane.cards.map((card) => (
                  <button
                    key={card.id}
                    type="button"
                    draggable={!card.crossCategory}
                    title={
                      card.crossCategory
                        ? lane.bridgeOf === 'production'
                          ? 'Handed off — production is tracked by work orders'
                          : `Handed off — move this asset in the ${nextLabel} tab`
                        : undefined
                    }
                    onDragStart={(e) => {
                      e.dataTransfer.setData('text/plain', String(card.id));
                      e.dataTransfer.effectAllowed = 'move';
                    }}
                    onDragEnd={() => {
                      setDragLane(null);
                      stopAutoScroll();
                    }}
                    onClick={() => setPanelId(card.id)}
                    className="cursor-pointer rounded-md border border-[#3f3f46] bg-[#27272a] p-3 text-left transition-colors hover:border-violet-500"
                  >
                    <div className="flex items-center gap-1.5 text-xs text-[#a1a1aa]">
                      <span className="truncate">{card.code}</span>
                      {card.isEquipment && <LabelBubble label={EQUIPMENT_TAG.label} color={EQUIPMENT_TAG} />}
                    </div>
                    <div className="text-sm text-[#fafafa]">{card.name || '—'}</div>
                    {card.cost != null && (
                      <div className="mt-1 text-xs text-[#34d399]">{formatMoney(card.cost)}</div>
                    )}
                  </button>
                ))}
              </div>
            </div>
            );
          })}
        </div>
      )}

      {panelId != null && (
        <AssetDetailPanel assetId={panelId} onClose={() => setPanelId(null)} />
      )}
    </div>
  );
};

export default AssetBoard;