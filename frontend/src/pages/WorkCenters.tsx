import React, { useEffect, useMemo, useState } from 'react';
import { Pencil, Trash2, X } from 'lucide-react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import SearchSelect, { type SearchSelectOption } from '../components/SearchSelect';
import DataPage, { renderValue } from './DataPage';
import { backButtonClass, backArrow } from './XBomItem';
import WorkCenterMap, { STATION_KINDS } from '../components/WorkCenterMap';
import LabelBubble from '../components/LabelBubble';
import QueueBar from '../components/QueueBar';
import SideDrawer, { PanelField } from '../components/SideDrawer';
import { EQUIPMENT_TAG } from '../constants/categoryMap';
import {
  deliverTo,
  stepLabel,
  workOrdersQueuedAtCenter,
  workOrdersQueuedAtStation,
  type QueueOrder,
  type QueuedWorkOrder,
  type RoutingStep,
} from '../utils/workInstructionRouting';
import type { WorkCenter, WorkStation } from '../types';

/** `/work-centers/{id}` — App switches on the first path segment only, so this
 *  page owns the sub-path, exactly as Inventory owns `/inventory/{id}`. */
const readWorkCenterId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'work-centers' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

/** `?station={id}` — the deep link a work instruction's Workstation field
 *  carries (spec 2026-12-20): opens that station's drawer once on load. */
const readStationParam = (): number | null => {
  const raw = new URLSearchParams(window.location.search).get('station');
  if (raw == null) return null;
  const id = Number(raw);
  return Number.isInteger(id) && id > 0 ? id : null;
};

/** `?tool={id}` — the deep link a work instruction's tool bubble carries
 *  (spec 2026-12-20): opens this center's cabinet panel with that tool. */
const readToolParam = (): number | null => {
  const raw = new URLSearchParams(window.location.search).get('tool');
  if (raw == null) return null;
  const id = Number(raw);
  return Number.isInteger(id) && id > 0 ? id : null;
};

/** `?equipment={id}` — the deep link an Equipment instance's Location value
 *  carries (spec 2026-12-24): lights up that machine inside its station box. */
const readEquipmentParam = (): number | null => {
  const raw = new URLSearchParams(window.location.search).get('equipment');
  if (raw == null) return null;
  const id = Number(raw);
  return Number.isInteger(id) && id > 0 ? id : null;
};

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';

const msg = (e: unknown): string => (e instanceof Error ? e.message : 'Something went wrong');

/** Default created-station footprint (round 4.5): the draft card probes a free
 *  spot for this size and commits exactly this rect as an open ring. */
const STATION_SIZE = { width: 160, height: 100 };

/** One tools-registry row for the cabinet panel (spec 2026-12-20 round 3c):
 *  the tool type IS its asset (asset_name), the SN is server-generated. */
interface CabinetTool {
  id: number;
  asset_id: number;
  asset_name: string;
  serial_number: string;
  description?: string | null;
  work_center_id?: number | null;
  /** The cabinet this instance is shelved in; null = unshelved. */
  work_station_id?: number | null;
}

/** The house dialog always renders its footer Cancel/Confirm; custom children
 *  carry the fields and Confirm triggers the save. Field values live in a plain
 *  object captured by the (frozen) children element — no state needed. */
const Field: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <label className="block">
    <span className={labelClass}>{label}</span>
    {children}
  </label>
);

/** Label/value row for the read-only detail views — same shape as Edit-Asset's. */
const DetailRow: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <div>
    <div className="block text-sm font-medium text-[#a1a1aa] mb-1">{label}</div>
    <div className="text-sm text-[#e4e4e7] break-words">{children}</div>
  </div>
);

/** Queue bubbles share the WO-chip violet (WorkInstruction's woChip). */
const WO_BUBBLE = { text: '#c4b5fd', bg: 'rgba(139,92,246,0.15)' };

/** The queue bucket (spec 2026-12-20): WO bubbles stack top-down in route
 *  order. Derived from routing rows, never stored. Closed box since
 *  2026-12-22 — the open bottom read as a missing boundary against the
 *  next field's label. */
const QueueBucket: React.FC<{ orders: QueuedWorkOrder[] }> = ({ orders }) => (
  <div className="mt-2 space-y-1.5 rounded-lg border border-[#3f3f46] bg-[#18181b] p-2">
    {orders.map((o) => (
      <button
        key={o.id}
        type="button"
        onClick={() => moduleNavigator.navigateTo(`/work-orders/${o.id}`)}
        className="block text-left"
      >
        <LabelBubble
          label={o.work_order_number ?? `WO #${o.id}`}
          color={WO_BUBBLE}
          tip={o.instruction_title ?? undefined}
        />
      </button>
    ))}
  </div>
);

/** Station details slide in over the map — same side-window pattern as the
 *  swimlane board's card drawer (AssetBoard): backdrop + fixed right panel. */
const StationDrawer: React.FC<{
  station: WorkStation;
  /** Work orders queued at this bench — derived, spec 2026-12-20. */
  queued: QueuedWorkOrder[];
  onEdit: (st: WorkStation) => void;
  onDelete: (st: WorkStation) => void;
  onAssign: (stationId: number, assetId: number) => void;
  onUnassign: (assignmentId: number) => void;
  onClose: () => void;
  fetchEquipment: (q: string) => Promise<SearchSelectOption[]>;
}> = ({ station, queued, onEdit, onDelete, onAssign, onUnassign, onClose, fetchEquipment }) => (
  <>
    <div className="fixed inset-0 z-40 bg-black/50" onClick={onClose} />
    <aside className="fixed inset-y-0 right-0 z-50 flex w-[28rem] flex-col overflow-y-auto border-l border-[#3f3f46] bg-[#18181b] p-4 shadow-2xl">
      <div className="mb-3 flex items-center justify-between gap-2">
        <h3 className="truncate text-sm font-semibold text-[#fafafa]">{station.code}</h3>
        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            onClick={() => onEdit(station)}
            className="rounded-md border border-[#3f3f46] p-1.5 text-[#a1a1aa] transition-colors duration-150 hover:border-[#52525b] hover:text-[#fafafa]"
            title="Edit station"
            aria-label={`Edit station ${station.code}`}
          >
            <Pencil className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => onDelete(station)}
            className="rounded-md border border-[#3f3f46] p-1.5 text-red-400 transition-colors duration-150 hover:border-[#52525b] hover:text-red-500"
            title="Delete station"
            aria-label={`Delete station ${station.code}`}
          >
            <Trash2 className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md border border-[#3f3f46] p-1.5 text-[#a1a1aa] transition-colors duration-150 hover:border-[#52525b] hover:text-[#fafafa]"
            title="Close"
            aria-label="Close station details"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="mb-4 space-y-3">
        <DetailRow label="Name:">{station.name || '—'}</DetailRow>
        <DetailRow label="Description:">
          {station.description ? (
            <span className="whitespace-pre-wrap">{station.description}</span>
          ) : (
            '—'
          )}
        </DetailRow>
        <DetailRow label="Kind:">{station.kind}</DetailRow>
      </div>

      <p className="mb-1 text-[11px] font-semibold uppercase tracking-wide text-[#71717a]">
        Queued work orders{queued.length > 0 ? ` · ${queued.length}` : ''}
      </p>
      {queued.length > 0 ? (
        // mb-4: 8px still read as touching the Equipment label (2026-12-22).
        <div className="mb-4">
          <QueueBucket orders={queued} />
        </div>
      ) : (
        <p className="mb-2 text-xs text-[#71717a]">No work orders waiting at this station.</p>
      )}

      <p className="mb-1 text-[11px] font-semibold uppercase tracking-wide text-[#71717a]">Equipment</p>
      {station.equipment && station.equipment.length > 0 ? (
        <div className="mb-2 space-y-1.5 rounded-lg border border-[#3f3f46] bg-[#18181b] p-2">
          {/* Hand-rolled pill rather than <LabelBubble>: the house bubble takes
              no children, and the unassign X has to sit inside it. Shape, colour
              pair and the deliberate lack of a hover cue all match the WO bubbles. */}
          {station.equipment.map((eq) => (
            <div
              key={eq.id}
              className="flex w-fit max-w-full items-center gap-1 rounded-full px-1.5 py-0.5 text-[11px] font-semibold"
              style={{ color: EQUIPMENT_TAG.text, backgroundColor: EQUIPMENT_TAG.bg }}
              title={`${eq.serial_number} · ${eq.asset_code} — ${eq.asset_name}`}
            >
              <button
                type="button"
                onClick={() => moduleNavigator.navigateTo(`/equipment/${eq.id}`)}
                className="min-w-0 truncate"
              >
                {eq.asset_name}
              </button>
              <button
                type="button"
                onClick={() => onUnassign(eq.id)}
                className="shrink-0 hover:text-red-400"
                title={`Unassign ${eq.serial_number}`}
                aria-label={`Unassign ${eq.serial_number}`}
              >
                <X className="h-3 w-3" />
              </button>
            </div>
          ))}
        </div>
      ) : (
        <p className="mb-2 text-xs text-[#71717a]">No equipment assigned.</p>
      )}
      <SearchSelect
        placeholder="Assign equipment…"
        fetchQuery={fetchEquipment}
        onSelect={(o) => onAssign(station.id, o.id)}
      />
    </aside>
  </>
);

/** Tool cabinet panel (spec 2026-12-20): the cabinet node's side-panel. With a
 *  selected tool (?tool= deep link) it shows the tool card and its location;
 *  otherwise it lists the cabinet's tools as bubbles that open each tool's
 *  registry record. */
const ToolCabinetDrawer: React.FC<{
  center: WorkCenter;
  /** The open closet — names it in the title and the Location row. */
  cabinet: { id: number; name: string } | null;
  /** The tools shelved in it; the page does the narrowing. */
  tools: CabinetTool[];
  selected: CabinetTool | null;
  onClose: () => void;
  /** Opens a tool's registry record, stamping ?tool= so Back restores focus. */
  onOpen: (toolId: number) => void;
}> = ({ center, cabinet, tools, selected, onClose, onOpen }) => (
  <SideDrawer
    title={selected ? selected.asset_name : (cabinet?.name ?? 'Tool Cabinet')}
    onClose={onClose}
  >
    {selected ? (
      <div className="space-y-4">
        <PanelField label="Tool type">{selected.asset_name}</PanelField>
        <PanelField label="Serial number">
          <span className="font-mono text-[#e4e4e7]">{selected.serial_number}</span>
        </PanelField>
        <PanelField label="Description">{selected.description ?? '—'}</PanelField>
        <PanelField label="Location">
          {center.code} — {cabinet?.name ?? `${center.name} tool cabinet`}
        </PanelField>
        <button
          type="button"
          onClick={() => onOpen(selected.id)}
          className="text-sm font-medium text-violet-400 transition-colors duration-150 hover:text-violet-300"
        >
          Open in Tools registry →
        </button>
      </div>
    ) : tools.length > 0 ? (
      <div className="space-y-1.5">
        {tools.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => onOpen(t.id)}
            className="block text-left"
          >
            <LabelBubble
              label={t.asset_name}
              color={WO_BUBBLE}
              tip={`${t.serial_number}${t.description ? ` — ${t.description}` : ''}`}
            />
          </button>
        ))}
      </div>
    ) : (
      <p className="text-xs text-[#71717a]">No tools in this cabinet yet.</p>
    )}
  </SideDrawer>
);

const WorkCenters: React.FC = () => {
  const { openDialog, confirm: showConfirm } = useDialog();
  const [workCenterId, setWorkCenterId] = useState<number | null>(readWorkCenterId);

  // List state
  const [centers, setCenters] = useState<WorkCenter[]>([]);
  /** Routing rows + WO rows behind the list's derived Queue column. */
  const [queueSteps, setQueueSteps] = useState<RoutingStep[]>([]);
  const [queueOrders, setQueueOrders] = useState<QueueOrder[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Detail state
  const [detail, setDetail] = useState<{
    center: WorkCenter;
    stations: WorkStation[];
    /** Steps routed into this center (spec 2026-12-20); empty on failure. */
    routed: RoutingStep[];
    /** Every WO row — statuses filter the derived queue buckets. */
    orders: QueueOrder[];
    /** Registry tools; the cabinet lists those pinned to this center. */
    tools: CabinetTool[];
  } | null>(null);
  const [detailLoading, setDetailLoading] = useState(true);
  const [detailError, setDetailError] = useState<string | null>(null);
  const [selectedStationId, setSelectedStationId] = useState<number | null>(null);
  /** Inline create card position (round-3 fix) — null when no card is open. */
  const [draftStation, setDraftStation] = useState<{ x: number; y: number } | null>(null);
  /** Tooling cabinet (spec 2026-12-20): panel open + the ?tool= deep-link pick. */
  const [cabinetOpen, setCabinetOpen] = useState(false);
  const [selectedToolId, setSelectedToolId] = useState<number | null>(null);
  /** The `?equipment=` deep-link pick (spec 2026-12-24) — one machine lit up
   *  inside its station box, so the Location link lands somewhere you can see. */
  const [selectedEquipmentId, setSelectedEquipmentId] = useState<number | null>(null);

  const [refreshKey, setRefreshKey] = useState(0);

  /** Routed-work rows for the detail panel, each with its derived handoff. */
  const routedRows = useMemo(
    () => (detail?.routed ?? []).map((step) => ({ step, handoff: deliverTo(detail.routed, step.id) })),
    [detail],
  );

  /** The center's queue bucket — WOs whose route steps land in this center. */
  const centerQueue = useMemo(
    () => (detail ? workOrdersQueuedAtCenter(detail.routed, detail.orders, detail.center.id) : []),
    [detail],
  );

  /** Per-station queue buckets — the drawer's bubbles and the map's badges. */
  const stationQueues = useMemo(() => {
    const queues: Record<number, QueuedWorkOrder[]> = {};
    if (detail) {
      for (const st of detail.stations) {
        queues[st.id] = workOrdersQueuedAtStation(detail.routed, detail.orders, st.id);
      }
    }
    return queues;
  }, [detail]);

  /** Per-center queue counts for the list's Queue column. */
  const queueCounts = useMemo(() => {
    const counts = new Map<number, number>();
    for (const c of centers) {
      counts.set(c.id, workOrdersQueuedAtCenter(queueSteps, queueOrders, c.id).length);
    }
    return counts;
  }, [centers, queueSteps, queueOrders]);

  // App only re-renders the page on module change, so sync the sub-path here.
  useEffect(() => {
    const sync = () => {
      setWorkCenterId(readWorkCenterId());
    };
    window.addEventListener('popstate', sync);
    const unsubscribe = moduleNavigator.subscribe(sync);
    return () => {
      window.removeEventListener('popstate', sync);
      unsubscribe();
    };
  }, []);

  // Reset detail selections on center switch (not on mutation refetches).
  useEffect(() => {
    setSelectedStationId(null);
    setDraftStation(null);
    setCabinetOpen(false);
    setSelectedToolId(null);
    setSelectedEquipmentId(null);
  }, [workCenterId]);

  useEffect(() => {
    if (workCenterId == null) {
      setDetail(null);
      return;
    }
    let cancelled = false;
    setDetailLoading(true);
    Promise.all([
      api.workCenters.getById(workCenterId),
      api.workStations.getByCenter(workCenterId),
      api.workInstructionSteps.getAll({ workCenterId }).catch(() => [] as RoutingStep[]),
      api.workOrders.getAll().catch(() => [] as QueueOrder[]),
      // The center's tools (spec 2026-12-20); the cabinet panel lists them.
      api.tools.getAll().catch(() => [] as CabinetTool[]),
    ])
      .then(([center, stations, routed, orders, toolRows]) => {
        if (cancelled) return;
        setDetail({
          center,
          stations,
          routed: Array.isArray(routed) ? routed : [],
          orders: Array.isArray(orders) ? (orders as QueueOrder[]) : [],
          tools: Array.isArray(toolRows) ? toolRows : [],
        });
        // A ?station= deep link selects the station — the map node highlights
        // and its drawer opens. The param STAYS: it mirrors "drawer open"
        // (stamped on selection, stripped on close), so every Back from a WO
        // bubble reopens it — stripping it once lost the focus on the second
        // round-trip. A mutation refetch re-picks the same id: a no-op.
        const wanted = readStationParam();
        if (wanted != null && Array.isArray(stations) && stations.some((s) => s.id === wanted)) {
          setSelectedStationId(wanted);
        }
        // An Equipment instance's Location link carries both params: the station
        // opens its drawer and the machine's chip lights up inside it. Whether
        // the pair agrees is decided at render, not here.
        const wantedEquipment = readEquipmentParam();
        if (wantedEquipment != null) setSelectedEquipmentId(wantedEquipment);
        // A ?tool= deep link opens the cabinet panel; the id must belong to this
        // center or the panel falls back to the tool list. Unlike ?station= the
        // param persists until the panel closes, so a mutation refetch keeps the
        // selection.
        const wantedTool = readToolParam();
        if (wantedTool != null) {
          setCabinetOpen(true);
          // Focus the cabinet this tool is actually shelved in. With two
          // cabinets per center, "the first one" would name the wrong closet.
          const here = Array.isArray(toolRows)
            ? toolRows.find((t) => t.id === wantedTool && t.work_center_id === center.id)
            : undefined;
          const cab =
            stations.find((s) => s.isCabinet && s.id === here?.work_station_id) ??
            stations.find((s) => s.isCabinet);
          setSelectedStationId(cab?.id ?? null);
          setSelectedToolId(here ? wantedTool : null);
        }
        setDetailError(null);
      })
      .catch((e) => {
        if (!cancelled) setDetailError(msg(e));
      })
      .finally(() => {
        if (!cancelled) setDetailLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [workCenterId, refreshKey]);

  useEffect(() => {
    if (workCenterId != null) return;
    let cancelled = false;
    setLoading(true);
    // The Queue column is derived — routing rows × WO statuses, no queue table
    // (spec 2026-12-20). A failed extras fetch zeroes the column, not the page.
    Promise.all([
      api.workCenters.getAll(),
      api.workInstructionSteps.getAll().catch(() => [] as RoutingStep[]),
      api.workOrders.getAll().catch(() => [] as QueueOrder[]),
    ])
      .then(([rows, steps, orders]) => {
        if (cancelled) return;
        setCenters(rows);
        setQueueSteps(Array.isArray(steps) ? steps : []);
        setQueueOrders(Array.isArray(orders) ? (orders as QueueOrder[]) : []);
        setError(null);
      })
      .catch((e) => {
        if (cancelled) return;
        setError(msg(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [workCenterId, refreshKey]);

  const center = detail?.center ?? null;
  const stations = detail?.stations ?? [];
  // Cabinets belong to the tools cabinet panel — never open the station drawer.
  const selectedStation = stations.find((s) => s.id === selectedStationId && !s.isCabinet) ?? null;
  // The machine pick only means anything inside the station you have open. Gating
  // it here retires the highlight on drawer close and on clicking another station
  // alike, with no cleanup call sites to keep in sync — and a mismatched
  // ?station=/=?equipment= pair lights nothing rather than the wrong box.
  const highlightedEquipmentId =
    selectedStation?.equipment?.some((e) => e.id === selectedEquipmentId)
      ? selectedEquipmentId
      : null;
  /** The tools stored in this center's cabinet, and the ?tool= deep-link pick. */
  const cabinetTools = useMemo(
    () => (detail ? detail.tools.filter((t) => t.work_center_id === detail.center.id) : []),
    [detail],
  );
  // The open closet and its shelf. A tool is shelved in exactly one cabinet, so
  // the panel narrows to it; the center's first cabinet also takes the
  // unshelved leftovers a deleted one leaves (the FK is ON DELETE SET NULL), so
  // no tool can vanish from the map.
  const openCabinet = stations.find((s) => s.id === selectedStationId && s.isCabinet) ?? null;
  const firstCabinetId = stations.find((s) => s.isCabinet)?.id ?? null;
  const shelvedTools =
    openCabinet == null
      ? []
      : cabinetTools.filter(
          (t) =>
            t.work_station_id === openCabinet.id ||
            (t.work_station_id == null && openCabinet.id === firstCabinetId),
        );
  // Shelf-scoped, so switching closets can't leave the previous one's card up.
  const selectedTool = shelvedTools.find((t) => t.id === selectedToolId) ?? null;

  // Spec 2026-12-24: the picker offers *unplaced* instances of the equipment
  // registry. An installed machine is not available to move — un-place it first —
  // and neither picking nor un-picking touches inventory.
  const equipmentFetch = (q: string) =>
    api.equipment
      .getAll()
      .then((rows) => {
        const needle = q.trim().toLowerCase();
        return (Array.isArray(rows) ? rows : [])
          .filter((e) => e.work_station_id == null)
          .filter(
            (e) =>
              needle === '' ||
              e.serial_number.toLowerCase().includes(needle) ||
              e.asset_name.toLowerCase().includes(needle) ||
              e.asset_code.toLowerCase().includes(needle),
          )
          .slice(0, 20)
          .map((e) => ({
            id: e.id,
            label: `${e.asset_code} — ${e.asset_name}`,
            sublabel: e.serial_number,
          }));
      });

  /** Keep the open station's id in the URL (replaceState — no history entry)
   *  so Back from a WO bubble lands here and the ?station= pick on load
   *  reopens the same drawer, ring and canvas focus. */
  const stampStationParam = (id: number | null) => {
    const url = new URL(window.location.href);
    if (id == null) url.searchParams.delete('station');
    else url.searchParams.set('station', String(id));
    window.history.replaceState(null, '', url.toString());
  };

  // Clicking the floor/pane resets selection (fix 2026-12-18).
  const handleDeselect = () => {
    setSelectedStationId(null);
    stampStationParam(null);
    // Drop the machine pick too, param and all, or the next refetch relights it.
    setSelectedEquipmentId(null);
    const url = new URL(window.location.href);
    url.searchParams.delete('equipment');
    window.history.replaceState(null, '', url.toString());
    closeToolCabinet();
  };

  // Cabinet click (spec 2026-12-20): the tools side-panel replaces the station
  // drawer — only one overlay is up at a time. The clicked cabinet becomes the
  // selection so the map highlights and focuses on it.
  const openToolCabinet = (cabinetId: number) => {
    setSelectedStationId(cabinetId);
    setCabinetOpen(true);
    stampStationParam(null); // the param mirrors the station drawer, not this panel
  };

  const closeToolCabinet = () => {
    setCabinetOpen(false);
    setSelectedToolId(null);
    // Clear only a cabinet selection — onStationClick sets the new station in
    // the same tick before calling this, and a blind null would clobber it.
    setSelectedStationId((id) => (id != null && stations.find((s) => s.id === id)?.isCabinet ? null : id));
    const url = new URL(window.location.href);
    if (url.searchParams.has('tool')) {
      url.searchParams.delete('tool');
      window.history.replaceState(null, '', url.toString());
    }
  };

  // Inline create card (round-3 fix): "+ New Station" drops a Cages-style card
  // on the canvas instead of navigating to a create page.
  const startDraftStation = async () => {
    if (draftStation || !center) return;
    try {
      // Round 4: PostGIS computes the spot inside the floor polygon — the old
      // bbox scan could drop the card into the notch of an L-shaped floor.
      // Round 4.5: probe with the station's own footprint, not the bigger card.
      setDraftStation(await api.workCenters.getFreeSpot(center.id, STATION_SIZE.width, STATION_SIZE.height));
    } catch (e) {
      setDetailError(msg(e)); // 422 "No free spot fits" — no card is dropped
    }
  };

  const handleDraftCommit = async (code: string, name: string, kind: string) => {
    if (!center || !draftStation) return;
    try {
      // Round 4.5: the footprint goes as an open ring — PostGIS re-validates
      // containment and overlap server-side, so the card can't cheat placement.
      const { x, y } = draftStation;
      await api.workStations.create({
        workCenterId: center.id,
        code,
        name,
        kind,
        description: null,
        shape: [
          [x, y],
          [x + STATION_SIZE.width, y],
          [x + STATION_SIZE.width, y + STATION_SIZE.height],
          [x, y + STATION_SIZE.height],
        ],
      });
      setDraftStation(null);
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e)); // the card stays so the code can be corrected
    }
  };

  const handlePositionChange = async (stationId: number, shape: number[][]) => {
    try {
      await api.workStations.update(stationId, { shape });
      setDetail((d) =>
        d ? { ...d, stations: d.stations.map((s) => (s.id === stationId ? { ...s, shape } : s)) } : d,
      );
    } catch (e) {
      setDetailError(msg(e));
      setRefreshKey((k) => k + 1); // refetch snaps the station back to its stored polygon
    }
  };

  /** New cabinet (spec 2026-12-20 round 3c): POST a station with isCabinet —
   *  the backend places it wall-flush; drag/delete then reuse the station paths. */
  const openNewCabinet = () => {
    if (!center) return;
    const f = { code: '', name: '' };
    openDialog({
      type: 'custom',
      title: 'New Cabinet',
      message: null,
      icon: 'none',
      confirmLabel: 'Create',
      children: (
        <div className="space-y-3">
          <Field label="Code">
            <input className={inputClass} defaultValue="" placeholder="e.g. WS-CAB-01" onChange={(e) => { f.code = e.target.value; }} />
          </Field>
          <Field label="Name">
            <input className={inputClass} defaultValue="" placeholder="e.g. Tool cabinet" onChange={(e) => { f.name = e.target.value; }} />
          </Field>
        </div>
      ),
    })
      .then(async () => {
        try {
          await api.workStations.create({
            workCenterId: center.id,
            code: f.code.trim(),
            name: f.name.trim(),
            kind: 'cabinet',
            isCabinet: true,
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          setDetailError(msg(e)); // the 422 messages are user-facing
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  const openEditCenter = (c: WorkCenter) => {
    const f = {
      name: c.name,
      location: c.location ?? '',
      capacity: c.capacity != null ? String(c.capacity) : '',
      description: c.description ?? '',
    };
    openDialog({
      type: 'custom',
      title: `Edit ${c.code}`,
      message: null,
      icon: 'none',
      children: (
        <div className="space-y-3">
          <Field label="Name">
            <input className={inputClass} defaultValue={f.name} onChange={(e) => { f.name = e.target.value; }} />
          </Field>
          <Field label="Location">
            <input
              className={inputClass}
              defaultValue={f.location}
              onChange={(e) => { f.location = e.target.value; }}
            />
          </Field>
          <Field label="Capacity">
            <input
              type="number"
              className={inputClass}
              defaultValue={f.capacity}
              onChange={(e) => { f.capacity = e.target.value; }}
            />
          </Field>
          <Field label="Description">
            <input
              className={inputClass}
              defaultValue={f.description}
              onChange={(e) => { f.description = e.target.value; }}
            />
          </Field>
        </div>
      ),
    })
      .then(async () => {
        const capacity = f.capacity.trim() === '' ? null : Number(f.capacity);
        try {
          await api.workCenters.update(c.id, {
            name: f.name.trim() || undefined,
            location: f.location.trim() || null,
            capacity: capacity != null && Number.isNaN(capacity) ? null : capacity,
            description: f.description.trim() || null,
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          setDetailError(msg(e));
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  /** Open a tool's registry record keeping this page restorable: ?tool= is
   *  stamped onto the current history entry first, so Back lands here with the
   *  cabinet panel still focused (spec item 1). */
  const openToolPage = (toolId: number) => {
    const url = new URL(window.location.href);
    url.searchParams.set('tool', String(toolId));
    window.history.replaceState(null, '', url.toString());
    moduleNavigator.navigateTo(`/tools/${toolId}`);
  };

  const openEditStation = (st: WorkStation) => {
    const f = {
      code: st.code,
      name: st.name,
      kind: st.kind,
      description: st.description ?? '',
    };
    openDialog({
      type: 'custom',
      title: `Edit ${st.code}`,
      message: null,
      icon: 'none',
      children: (
        <div className="space-y-3">
          <Field label="Code">
            <input className={inputClass} defaultValue={f.code} onChange={(e) => { f.code = e.target.value; }} />
          </Field>
          <Field label="Name">
            <input className={inputClass} defaultValue={f.name} onChange={(e) => { f.name = e.target.value; }} />
          </Field>
          <Field label="Kind">
            <select className={inputClass} defaultValue={st.kind} onChange={(e) => { f.kind = e.target.value; }}>
              {STATION_KINDS.map((k) => (
                <option key={k} value={k}>
                  {k}
                </option>
              ))}
            </select>
          </Field>
          <Field label="Description">
            <input
              className={inputClass}
              defaultValue={f.description}
              onChange={(e) => { f.description = e.target.value; }}
            />
          </Field>
        </div>
      ),
    })
      .then(async () => {
        try {
          await api.workStations.update(st.id, {
            code: f.code.trim() || undefined,
            name: f.name.trim() || undefined,
            kind: f.kind,
            description: f.description.trim() || null,
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          setDetailError(msg(e));
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  const deleteStation = async (st: WorkStation) => {
    try {
      await showConfirm({
        title: `Delete ${st.code}?`,
        message: `"${st.name}" will be removed, and the machines standing at it unplaced.`,
        infoMessage: st.equipment?.length
          ? `This station currently holds ${st.equipment.length} machine(s). They stay in the registry, unplaced.`
          : undefined,
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
    } catch {
      return;
    }
    try {
      await api.workStations.remove(st.id);
      if (selectedStationId === st.id) setSelectedStationId(null);
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e));
    }
  };

  // Spec 2026-12-24 moved placement off `work_station_assets` onto the equipment
  // registry: assigning is a PUT that sets the station, unassigning clears it.
  // Both columns go together so the row never records a station in a center it
  // is not in. Any number of instances of one machine type may be assigned here —
  // the registry has no per-asset cap.
  const assignEquipment = async (stationId: number, equipmentId: number) => {
    try {
      await api.equipment.update(equipmentId, {
        work_center_id: workCenterId,
        work_station_id: stationId,
      });
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e));
    }
  };

  const unassignEquipment = async (equipmentId: number) => {
    try {
      await api.equipment.update(equipmentId, { work_station_id: null });
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e));
    }
  };

  if (workCenterId == null) {
    return (
      <DataPage
        title="Work Centers"
        loading={loading}
        error={error}
        emptyMessage="No work centers yet."
        columns={['code', 'name', 'location', 'stationCount', 'queue', 'is_active']}
        columnLabels={{
          code: 'Code',
          name: 'Name',
          location: 'Location',
          stationCount: 'Stations',
          queue: 'Queue',
          is_active: 'Active',
        }}
        items={centers}
        renderCell={(col, item) => {
          if (col === 'code') return <span className="font-medium text-[#fafafa]">{item.code}</span>;
          if (col === 'stationCount') return renderValue(item.stationCount);
          if (col === 'queue') return <QueueBar queue={queueCounts.get(item.id) ?? 0} capacity={item.capacity} />;
          if (col === 'is_active') {
            return (
              <span className={item.is_active ? 'text-emerald-400' : 'text-[#71717a]'}>
                {item.is_active ? 'Active' : 'Inactive'}
              </span>
            );
          }
          return undefined;
        }}
        onRowClick={(item: WorkCenter) => moduleNavigator.navigateTo(`/work-centers/${item.id}`)}
        sortValue={(item, col) => (col === 'queue' ? queueCounts.get(item.id) ?? 0 : undefined)}
      />
    );
  }

  return (
    <div className="bg-[#18181b] p-6">
      {detailError && (
        <div className="mb-4 rounded-lg border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] p-4 text-sm text-[#f87171]">
          {detailError}
        </div>
      )}
      {detailLoading && !detail && <p className="text-sm text-[#71717a]">Loading…</p>}
      {!detailLoading && !detail && !detailError && (
        <p className="text-sm text-[#71717a]">Work center not found.</p>
      )}
      {center && (
        <>
          {/* Header — Assets/BOM detail convention: plain back link + violet-piped title. */}
          <div className="mb-1 flex items-center gap-4">
            <button
              type="button"
              onClick={() => moduleNavigator.navigateTo('/work-centers')}
              className={backButtonClass}
            >
              {backArrow} Back to Work Centers
            </button>
            <h2 className="truncate text-xl font-semibold text-[#fafafa]">
              Work Centers
              <span className="text-violet-400">
                {' | '}
                {center.code} {center.name}
              </span>
            </h2>
            <div className="ml-auto flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={() => openEditCenter(center)}
                className="rounded-md border border-violet-500/50 px-4 py-1.5 text-sm font-medium text-violet-400 transition-colors duration-150 hover:border-violet-500 hover:bg-violet-500/10"
              >
                Edit
              </button>
              <button
                type="button"
                onClick={() => {
                  void startDraftStation();
                }}
                className="inline-flex items-center gap-2 rounded-md bg-violet-600 px-4 py-2 text-sm font-medium text-white transition-all duration-200 hover:-translate-y-0.5 hover:bg-violet-700 hover:shadow-md"
              >
                + New Station
              </button>
              <button
                type="button"
                onClick={openNewCabinet}
                className="rounded-md border border-violet-500/50 px-3 py-1.5 text-sm font-medium text-violet-400 transition-colors duration-150 hover:border-violet-500 hover:bg-violet-500/10"
              >
                + New Cabinet
              </button>
            </div>
          </div>
          <p className="mb-4 text-xs text-[#71717a]">
            {center.location || '—'} · capacity {center.capacity ?? '—'} · {stations.length} stations
          </p>

          <div className="h-[480px] min-w-0 lg:h-[620px]">
            <WorkCenterMap
              center={center}
              stations={stations}
              selectedStationId={selectedStationId}
              selectedEquipmentId={highlightedEquipmentId}
              draftStation={draftStation}
              stationQueues={stationQueues}
              centerQueueCount={centerQueue.length}
              onCabinetClick={openToolCabinet}
              onPositionChange={(id, shape) => {
                void handlePositionChange(id, shape);
              }}
              onStationClick={(id) => {
                setSelectedStationId(id);
                stampStationParam(id);
                closeToolCabinet(); // station and cabinet panels are exclusive
              }}
              onDeselect={handleDeselect}
              onDraftCommit={(code, name, kind) => {
                void handleDraftCommit(code, name, kind);
              }}
              onDraftDiscard={() => setDraftStation(null)}
              onDraftValidationError={(m) => setDetailError(m)}
            />
          </div>

          {/* Queue bucket — the WOs waiting at this center (derived). */}
          {centerQueue.length > 0 && (
            <div className="mt-3 rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-4">
              <h3 className="text-xs font-semibold uppercase tracking-wide text-[#71717a]">
                Queued work orders · {centerQueue.length}
              </h3>
              <QueueBucket orders={centerQueue} />
            </div>
          )}

          {/* Routed work — the steps other instructions hand into this center. */}
          {routedRows.length > 0 && (
            <div className="mt-3 rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-4">
              <h3 className="text-xs font-semibold uppercase tracking-wide text-[#71717a]">Routed work</h3>
              <ul className="mt-2 space-y-1.5">
                {routedRows.map(({ step, handoff }) => (
                  <li key={step.id} className="flex flex-wrap items-baseline gap-x-2 text-sm">
                    <span className="font-mono text-xs text-[#a1a1aa]">{stepLabel(step)}</span>
                    <span className="text-[#fafafa]">
                      {step.instruction_title ?? `Instruction #${step.work_instruction_id}`}
                    </span>
                    {step.work_order_number && (
                      <span className="text-xs text-[#71717a]">{step.work_order_number}</span>
                    )}
                    {handoff && (
                      <span className="text-xs text-[#71717a]">
                        → {handoff.work_center_name} (step {stepLabel(handoff)})
                      </span>
                    )}
                  </li>
                ))}
              </ul>
            </div>
          )}

          {selectedStation && (
            <StationDrawer
              station={selectedStation}
              queued={stationQueues[selectedStation.id] ?? []}
              onEdit={openEditStation}
              onDelete={(st) => {
                void deleteStation(st);
              }}
              onAssign={(stationId, assetId) => {
                void assignEquipment(stationId, assetId);
              }}
              onUnassign={(assignmentId) => {
                void unassignEquipment(assignmentId);
              }}
              onClose={() => {
                setSelectedStationId(null);
                stampStationParam(null);
              }}
              fetchEquipment={equipmentFetch}
            />
          )}

          {cabinetOpen && (
            <ToolCabinetDrawer
              center={center}
              cabinet={openCabinet}
              tools={shelvedTools}
              selected={selectedTool}
              onClose={closeToolCabinet}
              onOpen={openToolPage}
            />
          )}
        </>
      )}
    </div>
  );
};

export default WorkCenters;