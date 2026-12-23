import React, { useEffect, useMemo, useState } from 'react';
import { Info } from 'lucide-react';
import { api, moduleNavigator } from '../services/api';
import AssetDetailPanel from '../components/AssetDetailPanel';
import SideDrawer, { PanelField } from '../components/SideDrawer';
import LabelBubble from '../components/LabelBubble';
import WorkOrderForm, { WI_STATUS_COLORS } from './WorkOrderForm';
import { STATUS_COLORS } from '../constants/statusColors';
import { buildWorkOrderLanes, WORK_ORDER_LANES, type WorkOrderRow } from '../utils/workOrderLanes';
import { centersForWorkOrder, type RoutingStep } from '../utils/workInstructionRouting';
import { useEdgeAutoScroll } from '../utils/useEdgeAutoScroll';
import { formatAuditTimestamp } from '../utils/relativeTime';

/**
 * Work-Orders page — the Production swimlanes behind the Assets board's
 * handoff: the left fifth is a vertical list of production-ready Make assets
 * (queued for production only; search on top; never equipment — equipment is
 * work-center territory), the right four fifths are the selected asset's
 * work-order lanes (ToDo → work in progress →
 * completed, plus the exception lanes). Clicking an asset shows its
 * swimlanes; dragging a WO card PUTs the new status (optimistic, reverts on
 * failure); "New Work-Order" opens the Create Work-Order page, where work
 * instructions are attached before the card may move to In Progress
 * (spec 2026-12-19). A WO card click opens its drawer on its own route
 * (`/work-orders/{woId}`), so Back from an instruction page restores it.
 */

/** Loose asset row — the assets list endpoint's shape (AssetRow-compatible). */
interface CloudAsset {
  id: number;
  assetCode?: string;
  name?: string;
  procurementType?: string | null;
  isEquipment?: boolean | null;
  statusKey?: string | null;
}

/** Loose instruction row — the work-instructions endpoint's shape (drawer list). */
interface InstructionRow {
  id: number;
  title?: string;
  version?: string;
  status?: string;
}

const inputClass =
  'px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const PRIORITY_COLORS: Record<string, string> = {
  high: '#f87171',
  medium: '#fbbf24',
  low: '#71717a',
};

/** `/work-orders/new/{assetId}` and `/work-orders/edit/{woId}` render the
 *  WorkOrderForm; `/work-orders/{woId}` is the board with that WO's drawer
 *  open; everything else is the bare board. App switches on the first
 *  segment only, so this page owns the sub-path (Assets.tsx precedent). */
type Route =
  | { mode: 'board' }
  | { mode: 'new'; assetId: number }
  | { mode: 'edit'; woId: number }
  | { mode: 'wo'; woId: number };

const readRoute = (): Route => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'work-orders') return { mode: 'board' };
  const id = Number(seg[2]);
  if (seg[1] === 'new' && Number.isInteger(id) && id > 0) return { mode: 'new', assetId: id };
  if (seg[1] === 'edit' && Number.isInteger(id) && id > 0) return { mode: 'edit', woId: id };
  // A bare numeric segment is the WO drawer's own route — board plus panel.
  const direct = Number(seg[1]);
  if (Number.isInteger(direct) && direct > 0) return { mode: 'wo', woId: direct };
  return { mode: 'board' };
};

const WorkOrders: React.FC = () => {
  const [route, setRoute] = useState<Route>(readRoute);
  const [cloud, setCloud] = useState<CloudAsset[]>([]);
  const [orders, setOrders] = useState<WorkOrderRow[]>([]);
  /** Every routed step, for the derived center chips (spec 2026-12-20). */
  const [routing, setRouting] = useState<RoutingStep[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState('');
  // Remembered across navigation; validated against the list, first asset wins.
  const [selectedId, setSelectedId] = useState<number | null>(() => {
    const saved = Number(localStorage.getItem('work-orders-asset'));
    return Number.isInteger(saved) && saved > 0 ? saved : null;
  });
  /** Optimistic status overrides from drags, keyed by WO id; dropped on PUT failure. */
  const [moved, setMoved] = useState<Record<number, string>>({});
  const [dragLane, setDragLane] = useState<string | null>(null);
  /** Detail drawers — one at a time: the asset sidebar (info icon) or a work-order card.
   *  The asset drawer id is remembered across navigation so a drawer link (View BOM,
   *  Open full asset page) reopens it on Back; an explicit close clears the key. */
  const [detailAssetId, setDetailAssetId] = useState<number | null>(() => {
    const saved = Number(localStorage.getItem('work-orders-asset-drawer'));
    return Number.isInteger(saved) && saved > 0 ? saved : null;
  });
  // The WO drawer is route-owned (`/work-orders/{woId}`), not local state:
  // Back from an instruction page restores it and the URL is shareable.
  const detailWoId = route.mode === 'wo' ? route.woId : null;
  // Closing the drawer route returns to the bare board (no-op otherwise).
  const closeWoRoute = () => {
    if (route.mode === 'wo') moduleNavigator.navigateTo('/work-orders');
  };
  /** The open WO's attached instructions — rows link to each instruction page
   *  (attaching happens on the edit page, spec 2026-12-19); refetched per open. */
  const [woInstructions, setWoInstructions] = useState<InstructionRow[]>([]);
  const { stripRef, autoScrollOver, stopAutoScroll } = useEdgeAutoScroll();

  useEffect(() => {
    if (detailAssetId != null) localStorage.setItem('work-orders-asset-drawer', String(detailAssetId));
    else localStorage.removeItem('work-orders-asset-drawer');
  }, [detailAssetId]);

  // The form route swaps inside this component (no remount), so the board
  // list fetched on mount goes stale behind it: refetch on the way out, or a
  // WO created on the form never shows up until a full reload.
  const onForm = route.mode === 'new' || route.mode === 'edit';
  useEffect(() => {
    if (onForm) return;
    let cancelled = false;
    Promise.all([
      api.assets.getAll(),
      api.workOrders.getAll(),
      // Derived chips only — a failed routing fetch must not sink the board.
      api.workInstructionSteps.getAll().catch(() => [] as RoutingStep[]),
    ])
      .then(([assets, wos, routingRows]) => {
        if (cancelled) return;
        setRouting(Array.isArray(routingRows) ? routingRows : []);
        // Production-ready only (spec 2026-12-19): Make, never equipment, and
        // Queued for Production — the board's terminal handoff status. Nothing
        // earlier in the lifecycle is ready for a work order.
        setCloud(
          (Array.isArray(assets) ? assets : []).filter(
            (a: CloudAsset) =>
              a.procurementType === 'make' &&
              a.isEquipment !== true &&
              a.statusKey === 'queued_for_production',
          ),
        );
        setOrders(Array.isArray(wos) ? (wos as WorkOrderRow[]) : []);
        setLoading(false);
      })
      .catch(() => {
        if (cancelled) return;
        setError('Failed to load work orders.');
        setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [onForm]);

  // The route is authoritative — back/forward and moduleNavigator re-read it.
  useEffect(() => {
    const sync = () => setRoute(readRoute());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => {
      window.removeEventListener('popstate', sync);
      unsub();
    };
  }, []);

  const tabs = useMemo(() => {
    const q = query.trim().toLowerCase();
    return cloud.filter(
      (a) =>
        !q ||
        (a.name ?? '').toLowerCase().includes(q) ||
        (a.assetCode ?? '').toLowerCase().includes(q),
    );
  }, [cloud, query]);

  const selected = useMemo(() => {
    if (tabs.length === 0) return null;
    return tabs.find((a) => a.id === selectedId) ?? tabs[0]!;
  }, [tabs, selectedId]);

  // Persist the remembered id (not the derived selection) so a search that
  // filters the saved asset out doesn't overwrite it.
  useEffect(() => {
    if (selectedId != null) localStorage.setItem('work-orders-asset', String(selectedId));
  }, [selectedId]);

  // Centers each work order's instruction steps route through. Additive:
  // `work_orders.work_center_id` stays the *owning* center.
  const woCenters = useMemo(() => {
    const byWo = new Map<number, RoutingStep[]>();
    for (const s of routing) {
      if (s.work_order_id == null) continue;
      const list = byWo.get(s.work_order_id);
      if (list) list.push(s);
      else byWo.set(s.work_order_id, [s]);
    }
    return new Map([...byWo].map(([id, steps]) => [id, centersForWorkOrder(steps)]));
  }, [routing]);

  const lanes = useMemo(() => {
    const visible = orders
      .filter((o) => o.asset_id === selected?.id)
      .map((o) => (moved[o.id] ? { ...o, status: moved[o.id]! } : o));
    return buildWorkOrderLanes(visible);
  }, [orders, selected, moved]);

  // The work-order drawer resolves against live state, so a drag made while
  // it is open shows the moved status.
  const woDetail = detailWoId != null ? orders.find((o) => o.id === detailWoId) ?? null : null;
  const woDetailStatus = woDetail ? moved[woDetail.id] ?? woDetail.status : '';
  const woDetailAsset = woDetail ? cloud.find((c) => c.id === woDetail.asset_id) : undefined;

  // The drawer's instruction list fetches per open WO; a failed fetch shows the
  // empty state rather than sinking the drawer (routing-chip precedent above).
  useEffect(() => {
    if (detailWoId == null) {
      setWoInstructions([]);
      return;
    }
    let cancelled = false;
    api.workInstructions
      .getAll(detailWoId)
      .then((rows) => {
        if (cancelled) return;
        setWoInstructions(Array.isArray(rows) ? (rows as InstructionRow[]) : []);
      })
      .catch(() => {
        if (!cancelled) setWoInstructions([]);
      });
    return () => {
      cancelled = true;
    };
  }, [detailWoId]);

  const handleDrop = (laneKey: string, e: React.DragEvent) => {
    e.preventDefault();
    setDragLane(null);
    // The optimistic re-render below can detach the drag source, so dragend may
    // never reach React — stop the auto-scroll loop here instead of relying on it.
    stopAutoScroll();
    // "Other" is a display bucket, not a status to move a card to.
    if (laneKey === 'other') return;
    // Only WO-card drags (`wo:{id}`) exist now — asset rows are no longer draggable.
    const id = Number(e.dataTransfer.getData('text/plain').slice(3));
    const order = orders.find((o) => o.id === id);
    if (!order) return;
    if ((moved[id] ?? order.status) === laneKey) return; // same lane: no-op
    setError(null);
    setMoved((m) => ({ ...m, [id]: laneKey }));
    api.workOrders
      .update(id, { status: laneKey })
      .then((updated) => {
        setOrders((os) => os.map((o) => (o.id === id ? { ...o, ...(updated as WorkOrderRow) } : o)));
      })
      .catch(() => {
        setMoved((m) => {
          const next = { ...m };
          delete next[id];
          return next;
        });
        setError('Failed to update the work order — the change was reverted.');
      });
  };

  // Create/edit routes render the form instead of the board (spec 2026-12-19).
  if (route.mode === 'new') return <WorkOrderForm mode="new" assetId={route.assetId} />;
  if (route.mode === 'edit') return <WorkOrderForm mode="edit" woId={route.woId} />;

  return (
    // Viewport calc, like every other full-height page: 91px = header 64 +
    // footer 27 (fixed height in MainLayout). No bottom padding: the lane
    // strip's horizontal scrollbar sits at the bottom of the screen — the
    // old p-6 left a ~24px dead band under it.
    <div className="flex h-[calc(100vh-91px)] gap-3 px-6 pt-6">
      {/* Left fifth: the Make-asset list — search on top, vertical rows below. */}
      <div className="flex w-1/5 shrink-0 flex-col gap-2 rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-3">
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search assets by name or code…"
          className={`w-full ${inputClass}`}
        />
        <div className="flex flex-1 flex-col gap-1 overflow-y-auto">
          {tabs.map((a) => {
            const active = selected?.id === a.id;
            const open = orders.filter((o) => o.asset_id === a.id).length;
            return (
              // The icon is a sibling, not a child: nested buttons are invalid HTML.
              <div key={a.id} className="flex items-center gap-1">
                <button
                  type="button"
                  onClick={() => setSelectedId(a.id)}
                  className={
                    active
                      ? 'min-w-0 flex-1 rounded-md border border-violet-400 bg-violet-500/15 px-3 py-2 text-left text-sm font-medium text-violet-300'
                      : 'min-w-0 flex-1 rounded-md border border-transparent px-3 py-2 text-left text-sm text-[#a1a1aa] transition-colors hover:bg-[#27272a] hover:text-[#e4e4e7]'
                  }
                >
                  <span className="flex items-center gap-2">
                    <span className="truncate">{a.assetCode ?? `#${a.id}`}</span>
                    {open > 0 && (
                      <span className="ml-auto shrink-0 rounded-full bg-[#27272a] px-1.5 text-xs text-[#a1a1aa]">
                        {open}
                      </span>
                    )}
                  </span>
                  <span className="block truncate text-xs text-[#71717a]">{a.name ?? ''}</span>
                </button>
                <button
                  type="button"
                  title="Asset details"
                  aria-label={`Asset details — ${a.assetCode ?? `#${a.id}`}`}
                  onClick={() => {
                    closeWoRoute();
                    setDetailAssetId(a.id);
                  }}
                  className="shrink-0 rounded-md p-1.5 text-[#71717a] transition-colors hover:bg-[#27272a] hover:text-violet-300"
                >
                  <Info size={14} />
                </button>
              </div>
            );
          })}
          {!loading && tabs.length === 0 && (
            <span className="text-sm text-[#71717a]">
              {cloud.length === 0 ? 'No Make assets to schedule.' : 'No assets match that search.'}
            </span>
          )}
        </div>
      </div>

      {/* Right: the selected asset's work-order swimlanes. */}
      <div className="flex min-w-0 flex-1 flex-col gap-3">
        {/* Toolbar above the swimlanes (spec 2026-12-19): the create action sits
            with the lanes it adds cards to, not with the asset list. */}
        <div className="flex shrink-0 items-center gap-2">
          <button
            type="button"
            onClick={() => selected && moduleNavigator.navigateTo(`/work-orders/new/${selected.id}`)}
            disabled={!selected}
            className="rounded-md bg-violet-600 px-3 py-2 text-sm font-medium text-white transition-colors hover:bg-violet-500 disabled:cursor-not-allowed disabled:opacity-50"
          >
            New Work-Order
          </button>
          <span className="ml-auto text-xs text-[#71717a]">
            Drag a card to change its status — or use New Work-Order to start one
          </span>
        </div>

        {error && (
          <div className="rounded-lg border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] p-3 text-sm text-[#f87171]">
            {error}
          </div>
        )}

        {loading ? (
          <div className="flex flex-1 justify-center py-16">
            <div className="h-8 w-8 animate-spin rounded-full border-2 border-[#334155] border-t-violet-500" />
          </div>
        ) : (
          <div
            ref={stripRef}
            onDragOver={(e) => autoScrollOver(e.clientX)}
            onDragLeave={(e) => {
              if (!e.currentTarget.contains(e.relatedTarget as Node | null)) stopAutoScroll();
            }}
            className="flex min-h-0 flex-1 gap-3 overflow-x-auto pb-2"
          >
            {selected ? (
              lanes.map((lane) => (
                <div
                  key={lane.key}
                  onDragOver={(e) => {
                    // "Other" is a display bucket — without preventDefault it
                    // shows no drop cursor and fires no drop.
                    if (lane.key === 'other') return;
                    e.preventDefault();
                    setDragLane(lane.key);
                  }}
                  onDragLeave={(e) => {
                    if (!e.currentTarget.contains(e.relatedTarget as Node | null)) return;
                    setDragLane((cur) => (cur === lane.key ? null : cur));
                  }}
                  onDrop={(e) => handleDrop(lane.key, e)}
                  className={`flex w-72 shrink-0 flex-col rounded-lg border bg-[#1c1c1f] transition-colors ${
                    dragLane === lane.key ? 'border-violet-400' : 'border-[#3f3f46]'
                  }`}
                >
                  <div className="flex items-center gap-2 border-b border-[#27272a] px-3 py-2.5">
                    <span
                      className="h-2 w-2 shrink-0 rounded-full"
                      style={{ backgroundColor: STATUS_COLORS[lane.key]?.text ?? '#71717a' }}
                    />
                    <span className="truncate text-xs font-semibold uppercase tracking-wide text-[#a1a1aa]">
                      {lane.label}
                    </span>
                    <span className="ml-auto text-xs text-[#71717a]">{lane.orders.length}</span>
                  </div>
                  <div className="flex flex-1 flex-col gap-2 overflow-y-auto p-2">
                    {lane.orders.map((order) => (
                      <div
                        key={order.id}
                        draggable={lane.key !== 'other'}
                        onDragStart={(e) => {
                          e.dataTransfer.setData('text/plain', `wo:${order.id}`);
                          e.dataTransfer.effectAllowed = 'move';
                        }}
                        onDragEnd={() => {
                          setDragLane(null);
                          stopAutoScroll();
                        }}
                        onClick={() => {
                          setDetailAssetId(null);
                          moduleNavigator.navigateTo(`/work-orders/${order.id}`);
                        }}
                        className="cursor-pointer rounded-md border border-[#3f3f46] bg-[#27272a] p-3 transition-colors hover:border-violet-500"
                      >
                        <div className="flex items-center gap-1.5 text-xs text-[#a1a1aa]">
                          <span className="truncate">{order.work_order_number}</span>
                          <span
                            className="ml-auto shrink-0 rounded-full px-1.5"
                            style={{ color: PRIORITY_COLORS[order.priority] ?? '#71717a' }}
                          >
                            {order.priority}
                          </span>
                        </div>
                        <div className="text-sm text-[#fafafa]">Qty {Number(order.quantity)}</div>
                        {/* Spans, not buttons: the card is the drag source. */}
                        {(woCenters.get(order.id)?.length ?? 0) > 0 && (
                          <div className="mt-1.5 flex flex-wrap gap-1">
                            {woCenters.get(order.id)?.map((c) => (
                              <span
                                key={c.id}
                                className="rounded-full bg-[#1c1c1f] px-1.5 py-0.5 text-[10px] text-[#a1a1aa]"
                              >
                                {c.name}
                              </span>
                            ))}
                          </div>
                        )}
                        {order.notes && (
                          <div className="mt-1 truncate text-xs text-[#71717a]" title={order.notes}>
                            {order.notes}
                          </div>
                        )}
                      </div>
                    ))}
                  </div>
                </div>
              ))
            ) : (
              <div className="flex flex-1 items-center justify-center text-sm text-[#71717a]">
                {cloud.length === 0
                  ? 'No Make assets to schedule — nothing to show.'
                  : 'Select a make asset on the left to see its work orders.'}
              </div>
            )}
          </div>
        )}
      </div>

      {/* Asset drawer (info icon) — the Development sidebar plus CAD/BOM links. */}
      {detailAssetId != null && (
        <AssetDetailPanel assetId={detailAssetId} showCadBom onClose={() => setDetailAssetId(null)} />
      )}
      {/* Work-order drawer — a card click shows the full row. */}
      {woDetail != null && (
        <SideDrawer title={woDetail.work_order_number} onClose={closeWoRoute}>
          <div className="flex flex-col gap-4">
            <PanelField label="Asset">
              {woDetail.asset_id != null ? (
                <button
                  type="button"
                  onClick={() => moduleNavigator.navigateTo(`/asset/${woDetail.asset_id}`)}
                  className="text-left text-violet-400 transition-colors duration-150 hover:text-violet-300"
                >
                  {woDetailAsset
                    ? `${woDetailAsset.assetCode ?? `#${woDetailAsset.id}`} — ${woDetailAsset.name ?? ''}`
                    : `Asset #${woDetail.asset_id}`}
                </button>
              ) : (
                '—'
              )}
            </PanelField>
            <PanelField label="Quantity">{String(Number(woDetail.quantity))}</PanelField>
            <PanelField label="Priority">
              <span style={{ color: PRIORITY_COLORS[woDetail.priority] ?? '#e4e4e7' }}>
                {woDetail.priority}
              </span>
            </PanelField>
            <PanelField label="Status">
              {/* Same bubble palette as the Assets-list status column: lane
                  label, STATUS_COLORS shade, raw key for unknown statuses. */}
              <LabelBubble
                label={WORK_ORDER_LANES.find((l) => l.key === woDetailStatus)?.label ?? woDetailStatus}
                color={STATUS_COLORS[woDetailStatus]}
              />
            </PanelField>
            {/* Rows link to the instruction page; attach still lives on the
                edit page (spec 2026-12-19) — the drawer never mutates. */}
            <PanelField label="Work Instructions">
              {woInstructions.length === 0 ? (
                <span className="text-xs text-[#71717a]">
                  None attached — add them from Edit Work-Order.
                </span>
              ) : (
                <div className="flex flex-col gap-1.5">
                  {woInstructions.map((i) => (
                    <button
                      key={i.id}
                      type="button"
                      title="Open this work instruction"
                      onClick={() => moduleNavigator.navigateTo(`/work-instructions/${i.id}`)}
                      className="flex w-full items-center gap-2 rounded-md border border-[#3f3f46] px-2 py-1.5 text-left transition-colors duration-150 hover:border-violet-500"
                    >
                      <span className="truncate text-sm text-[#e4e4e7]">
                        {i.title ?? `Instruction #${i.id}`}
                      </span>
                      <span className="ml-auto flex shrink-0 items-center gap-1.5">
                        {i.version != null && <span className="text-xs text-[#71717a]">v{i.version}</span>}
                        <LabelBubble label={i.status ?? 'draft'} color={WI_STATUS_COLORS[i.status ?? 'draft']} />
                      </span>
                    </button>
                  ))}
                </div>
              )}
            </PanelField>
            <PanelField label="Routed through">
              {(woCenters.get(woDetail.id) ?? []).map((c) => c.name).join(' → ') || '—'}
            </PanelField>
            <PanelField label="Notes">{woDetail.notes || '—'}</PanelField>
            <PanelField label="Audit">
              {formatAuditTimestamp(woDetail.created_at, woDetail.updated_at) ?? '—'}
            </PanelField>
            <button
              type="button"
              onClick={() => moduleNavigator.navigateTo(`/work-orders/edit/${woDetail.id}`)}
              className="rounded-md bg-violet-600 px-3 py-2 text-sm font-medium text-white transition-colors hover:bg-violet-500"
            >
              Edit Work-Order
            </button>
          </div>
        </SideDrawer>
      )}
    </div>
  );
};

export default WorkOrders;