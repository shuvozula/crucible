import React, { useEffect, useRef, useState } from 'react';
import { ReactFlow, type Node, type NodeProps, type ReactFlowInstance } from '@xyflow/react';
import '@xyflow/react/style.css';
import { Cog, Laptop, Podium, Table, Trash2, Wind, Wrench } from 'lucide-react';
import { focusViewport, normalizePolygon, translateRing, type PolygonLayout } from '../utils/workCenterLayout';
import type { QueuedWorkOrder } from '../utils/workInstructionRouting';
import type { WorkCenter, WorkStation } from '../types';
import QueueBar from './QueueBar';

interface RoomNodeData extends Record<string, unknown> {
  code: string;
  name: string;
  shape: PolygonLayout;
  /** Center-level queued-WO count — the bar beside the room label. */
  queue: number;
  capacity?: number | null;
}

interface StationNodeData extends Record<string, unknown> {
  stationId: number;
  code: string;
  name: string;
  kind: string;
  /** Chip text is the machine *type* name only — the drawer carries the serial.
   *  `highlighted` = the `?equipment=` deep-link pick (spec 2026-12-24). */
  equipment: { id: number; name: string; highlighted: boolean }[];
  selected: boolean;
  /** Raw absolute ring `[[x,y],…]` — drag translates it, render normalizes it. */
  shape: number[][];
  /** Queued work orders (spec 2026-12-20) — badge shows when > 0. */
  queueCount?: number;
  /** Inline create card (round-3 fix) — renders inputs instead of values. */
  isDraft?: boolean;
}

/** Station kinds — the WorkCenters page's edit dialog shares this list. */
export const STATION_KINDS = ['desk', 'bench', 'table', 'machine', 'stand', 'hood'];

/** Inline create card geometry: bigger than the 160×100 station it creates so
 *  the code/name/kind inputs fit — the page probes free spots with the station
 *  size (round 4.5); the card is only the form around that spot. */
export const DRAFT_STATION_SIZE = { width: 220, height: 170 };
const DRAFT_STATION_ID = -1;


/** Station kind → glyph; unknown kinds fall back to the bench (wrench) icon. */
const KIND_ICONS: Record<string, React.ElementType> = {
  desk: Laptop,
  bench: Wrench,
  table: Table,
  machine: Cog,
  stand: Podium,
  hood: Wind,
};

const RoomNode = ({ data }: NodeProps) => {
  const { code, name, shape, queue, capacity } = data as RoomNodeData;
  const width = shape.width || 800;
  const height = shape.height || 600;
  return (
    <div className="relative h-full w-full">
      {shape.points.length >= 3 && (
        <svg width={width} height={height} className="absolute inset-0">
          <polygon
            points={shape.points.map((p) => `${p.x},${p.y}`).join(' ')}
            fill="#1c1c1f"
            stroke="#3f3f46"
            strokeWidth={2}
          />
        </svg>
      )}
      {/* Label above the floor's top edge — outside the polygon for any shape,
          at a uniform gap; only falls back inside the corner when no polygon. */}
      <div
        className={
          shape.points.length >= 3
            ? 'pointer-events-none absolute bottom-full left-1/2 mb-2 -translate-x-1/2'
            : 'pointer-events-none absolute left-3 top-2'
        }
      >
        <span className="flex items-center justify-center gap-2">
          <span className="text-lg font-semibold text-[#71717a]">{code}</span>
          <QueueBar queue={queue} capacity={capacity} />
        </span>
        <span className="block text-lg text-[#52525b]">{name}</span>
      </div>
    </div>
  );
};

const StationNode = ({ data }: NodeProps) => {
  const { code, name, kind, equipment, selected, shape, isDraft, queueCount } =
    data as StationNodeData;
  const Icon = KIND_ICONS[kind] ?? Wrench;
  if (isDraft) {
    // Inline create card — the Cages "+ New Cage" pattern: uncontrolled inputs,
    // the canvas wrapper commits on focus-out (round-3 fix: no create page).
    return (
      <div
        data-draft-station
        className="relative h-full w-full rounded-lg border border-violet-500 bg-[#1c1c1f] ring-2 ring-violet-500/40"
      >
        <div className="flex h-full w-full flex-col gap-1.5 overflow-hidden p-2.5">
          <div className="flex items-center justify-between gap-2">
            <span className="text-xs font-semibold uppercase tracking-wide text-[#71717a]">New Station</span>
            <button
              type="button"
              data-action="discard-station"
              onMouseDown={(e) => e.preventDefault()}
              className="rounded border border-[#3f3f46] p-1 text-red-400 transition-colors duration-150 hover:border-[#52525b] hover:text-red-500"
              title="Discard"
              aria-label="Discard new station"
            >
              <Trash2 className="h-3 w-3" />
            </button>
          </div>
          <input
            data-role="station-code"
            autoFocus
            defaultValue=""
            placeholder="Code"
            className="nodrag w-full border-b border-transparent bg-transparent text-sm text-[#fafafa] placeholder:text-[#52525b] focus:border-violet-500/60 focus:outline-none"
          />
          <input
            data-role="station-name"
            defaultValue=""
            placeholder="Name"
            className="nodrag w-full border-b border-transparent bg-transparent text-sm text-[#fafafa] placeholder:text-[#52525b] focus:border-violet-500/60 focus:outline-none"
          />
          <select
            data-role="station-kind"
            defaultValue="bench"
            className="nodrag w-full border-b border-transparent bg-transparent text-sm text-[#a1a1aa] focus:border-violet-500/60 focus:outline-none"
          >
            {STATION_KINDS.map((k) => (
              <option key={k} value={k}>
                {k}
              </option>
            ))}
          </select>
        </div>
      </div>
    );
  }
  // Round 4.5: the station is its polygon — an SVG ring fills the node's
  // bounding box, so U-shaped bays render as U-shaped.
  const layout = normalizePolygon(shape);
  return (
    <div className="relative h-full w-full">
      {layout.points.length >= 3 && (
        <svg width={layout.width} height={layout.height} className="absolute inset-0">
          <polygon
            points={layout.points.map((p) => `${p.x},${p.y}`).join(' ')}
            fill="#27272a"
            stroke={selected ? '#8b5cf6' : '#3f3f46'}
            strokeWidth={selected ? 3 : 2}
          />
        </svg>
      )}
      <div className="relative flex h-full w-full flex-col overflow-hidden px-2 py-1.5">
        <div className="flex items-center gap-1.5">
          <Icon className="h-6 w-6 shrink-0 text-violet-400" />
          <span className="truncate text-base font-semibold text-[#fafafa]">{code}</span>
          {(queueCount ?? 0) > 0 && (
            <span
              className="ml-auto shrink-0 rounded-full bg-[rgba(234,179,8,0.15)] px-1.5 py-0.5 text-[11px] font-semibold text-yellow-300"
              title={`${queueCount} work orders queued`}
            >
              {queueCount}
            </span>
          )}
        </div>
        <span className="truncate text-base text-[#a1a1aa]">{name}</span>
        {equipment.length > 0 && (
          <div className="mt-1 flex min-h-0 flex-wrap gap-1 overflow-hidden">
            {equipment.map((eq) => (
              <span
                key={eq.id}
                title={eq.highlighted ? 'The machine this page opened' : undefined}
                className={`max-w-full truncate rounded border px-1.5 py-0.5 text-[15px] ${
                  eq.highlighted
                    ? 'border-violet-500 bg-violet-500/20 text-[#fafafa] ring-1 ring-violet-500/50'
                    : 'border-[#3f3f46] bg-[#18181b] text-[#a1a1aa]'
                }`}
              >
                {eq.name}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
};

/** Tool cabinet (STI, spec 2026-12-20 round 3c): a work-station row with
 *  isCabinet, drawn as a wall-flush closet — two door-swing arcs over a dashed
 *  shelf line, sized by its stored polygon. Clicking it opens the page's tools
 *  side-panel; dragging reuses the station ring path. */
const CabinetNode = ({ data }: NodeProps) => {
  const { code, selected } = data as StationNodeData;
  return (
    <div
      className={`relative h-full w-full rounded-md bg-[#1c1c1f] transition-colors duration-150 ${
        selected ? 'border-2 border-violet-500' : 'border border-[#3f3f46] hover:border-violet-500/60'
      }`}
    >
      <svg className="absolute inset-0 h-full w-full" viewBox="0 0 160 44" preserveAspectRatio="none" aria-hidden="true">
        <line x1="8" y1="22" x2="152" y2="22" stroke="#52525b" strokeWidth="2" strokeDasharray="6 5" />
        <path d="M 8 6 A 32 32 0 0 1 40 38" fill="none" stroke="#71717a" strokeWidth="2" />
        <path d="M 152 6 A 32 32 0 0 0 120 38" fill="none" stroke="#71717a" strokeWidth="2" />
      </svg>
      <span className="absolute inset-x-0 top-0.5 truncate px-1.5 text-center text-[10px] font-semibold text-[#a1a1aa]">{code}</span>
    </div>
  );
};

// Module scope: React Flow re-renders whenever nodeTypes identity changes.
const nodeTypes = { room: RoomNode, station: StationNode, cabinet: CabinetNode };

const SNAP_GRID: [number, number] = [1, 1];

/** Zoom range — the ReactFlow props and the focus floor share one source. */
const MIN_ZOOM = 0.1;
const MAX_ZOOM = 2;

/** Focus pan/zoom ceiling: capped below MAX_ZOOM so a focused polygon fills
 *  only part of the visible area (2026-12-22: 1.76× felt too tight). */
const FOCUS_MAX_ZOOM = 1.2;

/** The house SideDrawer is w-[28rem] = 448px, fixed right — focus centers the
 *  selected node in the map area the drawer does not cover. */
const DRAWER_INSET = 448;

/** Vertical band above the floor reserved for the room label (gap + two text
 *  lines) — fitBounds includes it so the initial view never clips the label. */
const ROOM_LABEL_BAND = 72;

function buildNodes(
  center: WorkCenter,
  stations: WorkStation[],
  selectedStationId: number | null,
  /** The `?equipment=` deep-link pick — highlights one machine's chip. */
  selectedEquipmentId: number | null,
  draft: { x: number; y: number } | null,
  stationQueues?: Record<number, QueuedWorkOrder[]>,
  centerQueueCount?: number,
): Node[] {
  const shape = normalizePolygon(center.shape);
  const room: Node = {
    id: 'room',
    type: 'room',
    position: { x: 0, y: 0 },
    draggable: false,
    data: { code: center.code, name: center.name, shape, queue: centerQueueCount ?? 0, capacity: center.capacity },
    style: { width: shape.width || 800, height: shape.height || 600 },
  };
  const stationNodes: Node[] = stations.map((st) => {
    // Node origin = the ring's min corner; the raw ring rides in data so a
    // drag can translate the whole polygon (round 4.5).
    const layout = normalizePolygon(st.shape);
    const xs = st.shape.map((p) => p[0]);
    const ys = st.shape.map((p) => p[1]);
    return {
      id: `station-${st.id}`,
      type: st.isCabinet ? 'cabinet' : 'station',
      position: { x: xs.length ? Math.min(...xs) : 0, y: ys.length ? Math.min(...ys) : 0 },
      data: {
        stationId: st.id,
        code: st.code,
        name: st.name,
        kind: st.kind,
        // Node data stays camelCase; only the source shape moved (spec 2026-12-24).
        // `id` rides along so two instances of one machine type at the same
        // station keep distinct React keys — and so the `?equipment=` deep link
        // can light up the one machine it named.
        equipment: (st.equipment ?? []).map((eq) => ({
          id: eq.id,
          name: eq.asset_name,
          highlighted: eq.id === selectedEquipmentId,
        })),
        selected: st.id === selectedStationId,
        shape: st.shape,
        queueCount: stationQueues?.[st.id]?.length ?? 0,
      },
      style: { width: layout.width, height: layout.height },
    };
  });
  // Room first so the cabinets and stations render on top of it.
  const nodes: Node[] = [room, ...stationNodes];
  if (draft) {
    nodes.push({
      id: 'station-draft',
      type: 'station',
      position: draft,
      draggable: false,
      data: {
        stationId: DRAFT_STATION_ID,
        code: '',
        name: '',
        kind: 'bench',
        equipment: [],
        selected: true,
        shape: [],
        isDraft: true,
      },
      style: { width: DRAFT_STATION_SIZE.width, height: DRAFT_STATION_SIZE.height },
    });
  }
  return nodes;
}

interface WorkCenterMapProps {
  center: WorkCenter;
  stations: WorkStation[];
  selectedStationId?: number | null;
  /** The `?equipment=` deep-link pick (spec 2026-12-24): lights up that one
   *  machine's chip inside its station box. */
  selectedEquipmentId?: number | null;
  /** Drag ended — the station's whole ring translated to its new position. */
  onPositionChange?: (stationId: number, shape: number[][]) => void;
  onStationClick?: (stationId: number) => void;
  /** Floor/pane click — clears the current selection (fix 2026-12-18). */
  onDeselect?: () => void;
  /** Inline create card (round-3 fix): position inside the room, or null. */
  draftStation?: { x: number; y: number } | null;
  /** Per-station queue buckets (spec 2026-12-20) — badge per node. */
  stationQueues?: Record<number, QueuedWorkOrder[]>;
  /** Center-level queued-WO count — the bar beside the room label. */
  centerQueueCount?: number;
  /** Cabinet node click — opens the page's tools side-panel, cabinet focused. */
  onCabinetClick?: (stationId: number) => void;
  onDraftCommit?: (code: string, name: string, kind: string) => void;
  onDraftDiscard?: () => void;
  onDraftValidationError?: (message: string) => void;
}

const WorkCenterMap: React.FC<WorkCenterMapProps> = ({
  center,
  stations,
  selectedStationId = null,
  selectedEquipmentId = null,
  onPositionChange,
  onStationClick,
  onDeselect,
  draftStation = null,
  stationQueues,
  centerQueueCount,
  onCabinetClick,
  onDraftCommit,
  onDraftDiscard,
  onDraftValidationError,
}) => {
  const [flowNodes, setFlowNodes] = useState<Node[]>(() =>
    buildNodes(
      center,
      stations,
      selectedStationId,
      selectedEquipmentId,
      draftStation,
      stationQueues,
      centerQueueCount,
    ),
  );
  const [rfInstance, setRfInstance] = useState<ReactFlowInstance | null>(null);
  const wrapRef = useRef<HTMLDivElement | null>(null);
  const fittedFor = useRef<number | null>(null);
  const focusedFor = useRef<number | null>(null);

  useEffect(() => {
    setFlowNodes(
      buildNodes(
        center,
        stations,
        selectedStationId,
        selectedEquipmentId,
        draftStation,
        stationQueues,
        centerQueueCount,
      ),
    );
  }, [
    center,
    stations,
    selectedStationId,
    selectedEquipmentId,
    draftStation,
    stationQueues,
    centerQueueCount,
  ]);

  // Fit the view once per center, including stations dragged beyond the room.
  useEffect(() => {
    if (!rfInstance || fittedFor.current === center.id) return;
    fittedFor.current = center.id;
    const shape = normalizePolygon(center.shape);
    let maxX = shape.width || 800;
    let maxY = shape.height || 600;
    for (const st of stations) {
      for (const [x, y] of st.shape) {
        maxX = Math.max(maxX, x);
        maxY = Math.max(maxY, y);
      }
    }
    // fitBounds padding is in pixels — keep a visible gap around the room walls,
    // plus the label band above the floor so the label is never clipped.
    rfInstance.fitBounds(
      { x: 0, y: -ROOM_LABEL_BAND, width: maxX, height: maxY + ROOM_LABEL_BAND },
      { padding: 24 },
    );
  }, [rfInstance, center, stations]);

  // Focus effect: a selected station/cabinet (click or deep link) pans/zooms
  // into view, centered in the area the side drawer doesn't cover. Declared
  // after the fit effect so focus wins when a deep link arrives with the
  // selection already set.
  useEffect(() => {
    if (!rfInstance) return;
    if (selectedStationId == null) {
      focusedFor.current = null;
      return;
    }
    if (focusedFor.current === selectedStationId) return;
    const node = flowNodes.find((n) => n.id === `station-${selectedStationId}`);
    // Node not rendered yet — leave the guard unset so the next flowNodes
    // change retries.
    if (!node) return;
    const el = wrapRef.current;
    const visW = Math.max(200, (el?.offsetWidth ?? 800) - DRAWER_INSET);
    const visH = Math.max(200, el?.offsetHeight ?? 480);
    focusedFor.current = selectedStationId;
    rfInstance.setViewport(
      focusViewport(
        {
          x: node.position.x,
          y: node.position.y,
          width: (node.style?.width as number | undefined) ?? node.width ?? 0,
          height: (node.style?.height as number | undefined) ?? node.height ?? 0,
        },
        visW,
        visH,
        MIN_ZOOM,
        FOCUS_MAX_ZOOM,
      ),
    );
  }, [rfInstance, selectedStationId, flowNodes]);

  const handleDragStop = (_: unknown, node: Node) => {
    const data = node.data as StationNodeData;
    const x = Math.round(node.position.x);
    const y = Math.round(node.position.y);
    node.position = { x, y };
    // Translate the stored ring by the corner delta — the polygon moves whole.
    const xs = data.shape.map((p) => p[0]);
    const ys = data.shape.map((p) => p[1]);
    const dx = x - (xs.length ? Math.min(...xs) : 0);
    const dy = y - (ys.length ? Math.min(...ys) : 0);
    onPositionChange?.(data.stationId, translateRing(data.shape, dx, dy));
  };

  const handleNodeClick = (_: unknown, node: Node) => {
    // The room node covers the floor, so clicking it counts as "outside" too.
    if (node.type === 'room') {
      onDeselect?.();
      return;
    }
    if (node.type === 'cabinet') {
      onCabinetClick?.((node.data as StationNodeData).stationId);
      return;
    }
    if (node.type !== 'station') return;
    const data = node.data as StationNodeData;
    if (data.isDraft) return; // the create card handles its own clicks
    onStationClick?.(data.stationId);
  };

  // Cages inline-create pattern (CageLotMap): the wrapper owns commit/discard so
  // node rebuilds never steal focus mid-typing.
  const handleDraftFocusOut = (e: React.FocusEvent<HTMLDivElement>) => {
    const role = (e.target as HTMLElement).dataset.role;
    if (role !== 'station-code' && role !== 'station-name' && role !== 'station-kind') return;
    const root = (e.target as HTMLElement).closest('[data-draft-station]');
    if (!root) return;
    const related = e.relatedTarget as HTMLElement | null;
    if (related && root.contains(related)) return; // tabbing inside the card
    const val = (sel: string) =>
      (root.querySelector(sel) as HTMLInputElement | HTMLSelectElement | null)?.value.trim() ?? '';
    const code = val('[data-role="station-code"]');
    const name = val('[data-role="station-name"]');
    const kind = val('[data-role="station-kind"]');
    if (!code && !name) {
      onDraftDiscard?.(); // empty card = silent discard, like an empty cage
      return;
    }
    if (!code) {
      onDraftValidationError?.('Station code is required — enter one, or discard the station.');
      return;
    }
    if (!name) {
      onDraftValidationError?.('Station name is required — enter one, or discard the station.');
      return;
    }
    onDraftCommit?.(code, name, kind);
  };

  const handleDraftActionClick = (e: React.MouseEvent<HTMLDivElement>) => {
    const el = (e.target as HTMLElement).closest<HTMLElement>('[data-action]');
    if (el?.dataset.action === 'discard-station') onDraftDiscard?.();
  };

  const handleDraftKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    const role = (e.target as HTMLElement).dataset.role;
    if ((role === 'station-code' || role === 'station-name') && e.key === 'Enter') {
      (e.target as HTMLInputElement).blur();
    }
  };

  return (
    <div
      ref={wrapRef}
      className="relative h-full w-full overflow-hidden rounded-lg border border-[#27272a] bg-[#18181b]"
      onClick={handleDraftActionClick}
      onBlur={handleDraftFocusOut}
      onKeyDown={handleDraftKeyDown}
    >
      <ReactFlow
        proOptions={{ hideAttribution: true }}
        onInit={setRfInstance}
        nodes={flowNodes}
        onNodesChange={(changes) => setFlowNodes((nds) => changes.applyTo(nds))}
        nodeTypes={nodeTypes}
        onNodeDragStop={handleDragStop}
        onNodeClick={handleNodeClick}
        onPaneClick={onDeselect}
        nodesConnectable={false}
        elementsSelectable={false}
        deleteKeyCode={null}
        snapToGrid
        snapGrid={SNAP_GRID}
        minZoom={MIN_ZOOM}
        maxZoom={MAX_ZOOM}
      />
    </div>
  );
};

export default WorkCenterMap;