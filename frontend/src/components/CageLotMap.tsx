import React, { useCallback, useEffect, useRef, useState } from 'react';
import { ReactFlow, type Node, type NodeProps, type ReactFlowInstance } from '@xyflow/react';
import '@xyflow/react/style.css';
import { CAGE_HEADER, CAGE_PAD, LOT_GAP, LOT_H, LOT_W, layout } from '../utils/cageLayout';
import type { Cage, InventoryLot, LotItemRow } from '../types';

interface CageNodeData extends Record<string, unknown> {
  cageId: number;
  code: string;
  name: string;
  selected: boolean;
  /** Transient "+ New Cage" draft — always rendered selected, never a saved row. */
  isDraft: boolean;
  canDelete: boolean;
}

interface LotNodeData extends Record<string, unknown> {
  lotId: number;
  lotNumber: string;
  canDelete: boolean;
  /** Search-glass affordance — on whenever `fetchLotItems` is passed. */
  canShowItems: boolean;
  /** The open lot's fetched items; null for every other lot. */
  popover: LotItemsState | null;
}

/** Fetch state for the one open lot's items popover. */
interface LotItemsState {
  lotId: number;
  loading: boolean;
  error: string | null;
  items: LotItemRow[];
  /** The record a deep link came for — its popover row is tinted. */
  focusedItemId: number | null;
}

interface LotAddNodeData extends Record<string, unknown> {
  cageId: number;
  /** True while this cage's placeholder input is open for a new lot number. */
  adding: boolean;
}

/** Id of the transient draft cage — negative so it can never collide with a saved row. */
const DRAFT_CAGE_ID = -1;

const CageNode = ({ data }: NodeProps) => {
  const { cageId, code, name, selected, isDraft, canDelete } = data as CageNodeData;
  return (
    <div
      data-cage-id={cageId}
      className={`relative h-full w-full rounded-lg border bg-[#1c1c1f] ${selected ? 'border-violet-500 ring-2 ring-violet-500/40' : 'border-[#3f3f46]'}`}
    >
      <div
        className={`flex flex-col justify-center rounded-t-lg border-b border-[#27272a] bg-[#27272a]/70 px-3 ${selected ? 'pr-9' : ''}`}
        style={{ height: CAGE_HEADER }}
      >
        {selected ? (
          <>
            {/* Uncontrolled on purpose: rebuilding the node per keystroke would
                remount the input and steal focus mid-typing. */}
            <input
              data-role="cage-code"
              autoFocus
              defaultValue={code}
              placeholder="Code"
              aria-label="Cage code"
              className="nodrag w-full bg-transparent border-b border-transparent focus:border-violet-500/60 focus:outline-none text-xs font-semibold text-[#fafafa] placeholder:text-[#52525b]"
            />
            <input
              data-role="cage-name"
              defaultValue={name}
              placeholder="Name"
              aria-label="Cage name"
              className="nodrag w-full bg-transparent border-b border-transparent focus:border-violet-500/60 focus:outline-none text-xs text-[#a1a1aa] placeholder:text-[#52525b]"
            />
          </>
        ) : (
          <>
            <span className="truncate text-xs font-semibold text-[#fafafa]">{code}</span>
            <span className="truncate text-[10px] text-[#a1a1aa]">{name}</span>
          </>
        )}
      </div>
      {/* Only while selected. mousedown's preventDefault keeps focus in the
          fields, so clicking this doesn't blur-commit a half-typed draft first. */}
      {selected && canDelete && (
        <button
          type="button"
          data-action="delete-cage"
          data-id={cageId}
          onMouseDown={(e) => e.preventDefault()}
          title={isDraft ? 'Discard new cage' : 'Delete cage'}
          aria-label={isDraft ? 'Discard new cage' : 'Delete cage'}
          className="nodrag absolute right-1.5 top-1.5 inline-flex h-6 w-6 items-center justify-center rounded text-red-400 transition-colors duration-150 hover:bg-red-500/20 hover:text-red-500"
        >
          <svg className="w-3.5 h-3.5" viewBox="0 0 24 24" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" fill="none">
            <path d="M3 6h18" />
            <path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" />
            <path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" />
          </svg>
        </button>
      )}
    </div>
  );
};

const LotNode = ({ data }: NodeProps) => {
  const { lotId, lotNumber, canDelete, canShowItems, popover } = data as LotNodeData;
  return (
    // The lot itself is the trigger: clicking it — or Enter/Space while it's
    // focused — toggles the items popover. The search-glass button is gone.
    <div
      data-action={canShowItems ? 'show-lot-items' : undefined}
      data-id={canShowItems ? lotId : undefined}
      title={canShowItems ? 'Show items in this lot' : undefined}
      aria-label={canShowItems ? `Show items in lot ${lotNumber}` : undefined}
      tabIndex={canShowItems ? 0 : undefined}
      className={`group relative flex h-full w-full items-center rounded border ${popover ? 'border-violet-500 ring-2 ring-violet-500/40' : 'border-violet-500/40'} bg-[#27272a] px-2${canShowItems ? ' cursor-pointer' : ''}`}
    >
      <span className="min-w-0 flex-1 truncate text-xs text-[#e4e4e7]">{lotNumber}</span>
      {canDelete && (
        <button
          type="button"
          data-action="delete-lot"
          data-id={lotId}
          title="Delete lot"
          aria-label={`Delete lot ${lotNumber}`}
          className="nodrag ml-1 inline-flex h-5 w-5 shrink-0 items-center justify-center rounded text-red-400 opacity-0 transition-opacity duration-150 hover:bg-red-500/20 hover:text-red-500 group-hover:opacity-100 group-focus-within:opacity-100"
        >
          <svg className="w-3 h-3" viewBox="0 0 24 24" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" fill="none">
            <path d="M3 6h18" />
            <path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" />
            <path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" />
          </svg>
        </button>
      )}
      {/* Info-window popover to the lot's right, pointing back at it like a
          speech bubble: the tail is one rotated square straddling the panel's
          left edge — positioned children paint above the parent's border, so
          its bg covers the seam. Pans/zooms with the canvas, no RF hook APIs.
          shortcut: the canvas wrapper's overflow-hidden clips the panel at
          the right edge and it shrinks at minZoom; screen-space anchoring via
          useViewport is the upgrade path if that ever matters. */}
      {popover && (
        <div
          data-lot-popover
          className="nodrag absolute left-full top-1/2 z-20 ml-2 w-72 -translate-y-1/2 rounded-md border border-[#3f3f46] bg-[#18181b] shadow-lg"
        >
          <span
            aria-hidden
            className="absolute -left-1 top-1/2 h-2 w-2 -translate-y-1/2 rotate-45 border-b border-l border-[#3f3f46] bg-[#18181b]"
          />
          <div className="flex items-baseline justify-between border-b border-[#27272a] px-4 py-2">
            <p className="text-xs font-semibold text-[#fafafa]">Assets in Lot</p>
            {popover.loading && <span className="text-xs tabular-nums text-[#71717a]">…</span>}
            {!popover.loading && !popover.error && (
              <span className="text-xs tabular-nums text-[#71717a]">{popover.items.length}</span>
            )}
          </div>
          {!popover.loading && !popover.error && (
            <div className="flex justify-between px-4 py-1 text-[10px] uppercase text-[#71717a]">
              <span>Asset</span>
              <span>Qty</span>
            </div>
          )}
          <div className="max-h-56 overflow-auto">
            {popover.loading && <p className="px-4 py-2 text-sm text-[#71717a]">Loading…</p>}
            {!popover.loading && !popover.error && popover.items.length === 0 && (
              <p className="px-4 py-2 text-sm text-[#71717a]">No items in this lot.</p>
            )}
            {!popover.loading && !popover.error && popover.items.map((it) => (
              <button
                key={it.id}
                type="button"
                data-action="open-lot-item"
                data-id={it.id}
                className={`nodrag block w-full px-4 py-2 text-left text-sm text-[#e4e4e7] hover:bg-[#27272a]${it.id === popover.focusedItemId ? ' bg-violet-500/15' : ''}`}
              >
                <span className="flex items-baseline justify-between gap-2">
                  <span className="min-w-0 truncate">
                    {it.asset_code || `Asset #${it.asset_id}`}
                    {it.asset_name && <span className="ml-2 text-xs text-[#71717a]">{it.asset_name}</span>}
                  </span>
                  <span className="shrink-0 text-xs tabular-nums text-[#a1a1aa]">×{it.quantity}</span>
                </span>
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};

const LotAddNode = ({ data }: NodeProps) => {
  const { cageId, adding } = data as LotAddNodeData;
  if (adding) {
    return (
      <input
        data-role="lot-input"
        data-cage-id={cageId}
        autoFocus
        placeholder="Lot number · Enter to add"
        aria-label="New lot number"
        className="nodrag h-full w-full rounded border border-violet-500 bg-[#27272a] px-2 text-xs text-[#e4e4e7] placeholder:text-[#71717a] focus:outline-none"
      />
    );
  }
  return (
    <button
      type="button"
      data-action="add-lot"
      data-id={cageId}
      className="nodrag flex h-full w-full cursor-pointer items-center justify-center rounded border border-dashed border-[#3f3f46] text-xs text-[#71717a] transition-colors duration-150 hover:border-violet-500/50 hover:text-violet-400"
    >
      + New Lot
    </button>
  );
};

function buildNodes(
  cages: Cage[],
  lots: InventoryLot[],
  selectedCageId: number | null,
  draft: Cage | null,
  addingLotCageId: number | null,
  showPlaceholders: boolean,
  canDeleteCage: boolean,
  canDeleteLot: boolean,
  canShowItems: boolean,
  openLotId: number | null,
  lotItems: LotItemsState | null,
): Node[] {
  const placed = layout(draft ? [...cages, draft] : cages, lots);
  return [
    ...placed.cages.map(({ cage, x, y, width, height }): Node => {
      const isDraft = cage.id === DRAFT_CAGE_ID;
      return {
        id: `cage-${cage.id}`,
        type: 'cage',
        position: { x, y },
        data: {
          cageId: cage.id,
          code: cage.code,
          name: cage.name,
          selected: isDraft || cage.id === selectedCageId,
          isDraft,
          canDelete: canDeleteCage,
        },
        // The "+ New Lot" placeholder row needs room below the lots; the
        // allowance keeps it inside the cage even in the tallest grid row.
        style: { width, height: height + (showPlaceholders && !isDraft ? LOT_H + LOT_GAP : 0) },
        // Per-node draggable overrides the global prop — only the draft is pinned.
        ...(isDraft ? { draggable: false } : {}),
      };
    }),
    // Children after parents — React Flow requires it.
    ...placed.lots.map(({ lot, x, y, width, height }): Node => ({
      id: `lot-${lot.id}`,
      type: 'lot',
      position: { x, y },
      parentId: `cage-${lot.cage_id}`,
      extent: 'parent',
      // Lots ride along with their cage but never drag on their own — a click
      // on one means "open its items popover", not "move it".
      draggable: false,
      data: {
        lotId: lot.id,
        lotNumber: lot.lot_number,
        canDelete: canDeleteLot,
        canShowItems,
        // Only the open lot carries its fetched items; siblings render no panel.
        popover: lot.id === openLotId ? lotItems : null,
      },
      // The open lot's panel must paint above sibling lot nodes (DOM order
      // would otherwise bury it); React Flow applies node style to the wrapper.
      style: { width, height, ...(lot.id === openLotId ? { zIndex: 10 } : {}) },
    })),
    ...(showPlaceholders
      ? placed.cages
          .filter(({ cage }) => cage.id !== DRAFT_CAGE_ID)
          .map(({ cage, width }): Node => {
            const cageLots = placed.lots.filter((lp) => lp.lot.cage_id === cage.id);
            const y = cageLots.length
              ? Math.max(...cageLots.map((lp) => lp.y + lp.height)) + LOT_GAP
              : CAGE_HEADER + CAGE_PAD;
            return {
              id: `addlot-${cage.id}`,
              type: 'lot-add',
              position: { x: CAGE_PAD, y },
              parentId: `cage-${cage.id}`,
              extent: 'parent',
              draggable: false,
              data: { cageId: cage.id, adding: addingLotCageId === cage.id },
              style: { width: LOT_W, height: LOT_H },
            };
          })
      : []),
  ];
}

/** Deep-link focus: fitBounds over the union of every placed cage and the
 *  target lot's popover box, so the whole floor plan stays visible while the
 *  cage + lot + info-window are all in frame. */
function focusLotInView(
  instance: ReactFlowInstance,
  cages: Cage[],
  lots: InventoryLot[],
  lotId: number,
): void {
  const placed = layout(cages, lots);
  const tl = placed.lots.find((p) => p.lot.id === lotId);
  const tc = tl && placed.cages.find((p) => p.cage.id === tl.lot.cage_id);
  if (!tl || !tc) return;
  // Popover box: ml-2 (8px) right of the lot, w-72 (288px) wide; ~300px tall
  // (header + column header + a max-h-56 body), vertically centered on the lot.
  const popLeft = tc.x + tl.x + tl.width + 8;
  const popTop = tc.y + tl.y + tl.height / 2 - 150;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const c of placed.cages) {
    minX = Math.min(minX, c.x);
    minY = Math.min(minY, c.y);
    maxX = Math.max(maxX, c.x + c.width);
    maxY = Math.max(maxY, c.y + c.height);
  }
  minX = Math.min(minX, popLeft);
  minY = Math.min(minY, popTop);
  maxX = Math.max(maxX, popLeft + 288);
  maxY = Math.max(maxY, popTop + 300);
  instance.fitBounds({ x: minX, y: minY, width: maxX - minX, height: maxY - minY }, { padding: 0.1 });
}

const SNAP_GRID: [number, number] = [1, 1];

const nodeTypes = { cage: CageNode, lot: LotNode, 'lot-add': LotAddNode };
// Module scope: React Flow re-renders when nodeTypes identity changes.

interface CageLotMapProps {
  cages: Cage[];
  lots: InventoryLot[];
  /** Editable mode: drag-to-place persists via onPositionChange and the
   *  create/edit affordances appear. Omit for the read-only asset map. */
  editable?: boolean;
  /** A drag ended — integer canvas coords; lot coords are relative to the
   *  parent cage (React Flow's grouping convention). */
  onPositionChange?: (kind: 'cage' | 'lot', id: number, x: number, y: number) => void;
  /** The draft's fields blurred out filled — resolves true when the page
   *  saved it, and the map then drops the draft. */
  onCreateCage?: (code: string, name: string) => Promise<boolean>;
  /** An in-place cage edit committed on blur — fire-and-forget. */
  onUpdateCage?: (id: number, patch: { code: string; name: string }) => void;
  onDeleteCage?: (cage: Cage) => void;
  /** A placeholder lot's input committed with Enter — resolves true when the
   *  page saved it, and the map then closes the input. */
  onCreateLot?: (cageId: number, lotNumber: string) => Promise<boolean>;
  onDeleteLot?: (lot: InventoryLot) => void;
  /** Fetches the lot records one cage lot holds — when passed, clicking a lot
   *  (or Enter/Space on it) opens an items popover. Deliberately NOT gated on
   *  `editable`: a read-only map can opt in with this one prop. */
  fetchLotItems?: (lotId: number) => Promise<LotItemRow[]>;
  /** A popover row was clicked — the page deep-links to the item's lot page. */
  onOpenLotItem?: (item: LotItemRow) => void;
  /** Deep link (the stock-detail page's lot rows): open this cage lot's items
   *  popover on mount and select its cage. `focusItemId` tints that record's
   *  row. Both are read once per mount — later refetches don't re-trigger. */
  focusLotId?: number | null;
  focusItemId?: number | null;
  /** Validation messages go to the page's error banner (house pattern), never inside a node. */
  onValidationError?: (message: string) => void;
  /** Tailwind height class for the canvas container. */
  heightClass?: string;
  emptyMessage?: string;
}

const CageLotMap: React.FC<CageLotMapProps> = ({
  cages,
  lots,
  editable = false,
  onPositionChange,
  onCreateCage,
  onUpdateCage,
  onDeleteCage,
  onCreateLot,
  onDeleteLot,
  fetchLotItems,
  onOpenLotItem,
  focusLotId,
  focusItemId,
  onValidationError,
  heightClass = 'h-72',
  emptyMessage = 'No cages to show.',
}) => {
  const showPlaceholders = Boolean(editable && onCreateLot);
  const canDeleteCage = Boolean(editable && onDeleteCage);
  const canDeleteLot = Boolean(editable && onDeleteLot);
  const canShowItems = Boolean(fetchLotItems);

  const [flowNodes, setFlowNodes] = useState<Node[]>(() =>
    buildNodes(cages, lots, null, null, null, showPlaceholders, canDeleteCage, canDeleteLot, canShowItems, null, null),
  );
  const [selectedCageId, setSelectedCageId] = useState<number | null>(null);
  /** Half-typed new cage from "+ New Cage" — lives only until it commits or is discarded. */
  const [draft, setDraft] = useState<Cage | null>(null);
  /** Which cage's "+ New Lot" placeholder currently has its input open. */
  const [addingLotCageId, setAddingLotCageId] = useState<number | null>(null);
  /** The one lot whose items popover is open — one at a time. */
  const [openLotId, setOpenLotId] = useState<number | null>(null);
  /** Fetch state for the open lot's items; null when no popover is open. */
  const [lotItems, setLotItems] = useState<LotItemsState | null>(null);
  /** The React Flow instance, captured on init — the deep link drives the
   *  viewport (fitBounds) with it once the canvas exists. */
  const [rfInstance, setRfInstance] = useState<ReactFlowInstance | null>(null);

  /** Close the items popover — one helper for every dismissal path. */
  const closePopover = () => {
    setOpenLotId(null);
    setLotItems(null);
  };

  // Rebuild only when something meaningful changed — every dep is a primitive
  // or a stable prop, so this can't feed itself.
  useEffect(() => {
    setFlowNodes(
      buildNodes(cages, lots, selectedCageId, draft, addingLotCageId, showPlaceholders, canDeleteCage, canDeleteLot, canShowItems, openLotId, lotItems),
    );
  }, [cages, lots, selectedCageId, draft, addingLotCageId, showPlaceholders, canDeleteCage, canDeleteLot, canShowItems, openLotId, lotItems]);

  // Click-outside dismissal (SearchSelect's pattern): the panel itself and the
  // lot node that toggles it don't count as "outside".
  useEffect(() => {
    if (openLotId == null) return;
    const onMouseDown = (e: MouseEvent) => {
      const el = e.target as HTMLElement;
      if (el.closest('[data-lot-popover]') || el.closest('[data-action="show-lot-items"]')) return;
      closePopover();
    };
    document.addEventListener('mousedown', onMouseDown);
    return () => document.removeEventListener('mousedown', onMouseDown);
  }, [openLotId]);

  const handleDragStop = useCallback(
    (_e: MouseEvent, node: Node) => {
      if (!onPositionChange) return;
      const d = node.data as { cageId?: number; lotId?: number };
      const x = Math.round(node.position.x);
      const y = Math.round(node.position.y);
      if (node.parentId != null) onPositionChange('lot', d.lotId!, x, y);
      else onPositionChange('cage', d.cageId!, x, y);
    },
    [onPositionChange],
  );

  const handleNodeClick = useCallback((_e: React.MouseEvent, node: Node) => {
    if (node.type !== 'cage') return;
    const { cageId } = node.data as CageNodeData;
    if (cageId < 0) return; // The draft is already "selected" — nothing to select.
    setSelectedCageId(cageId);
  }, []);

  // One delegation layer for every in-canvas affordance: nodes stay dumb
  // (data-action / data-role attributes) and the wrapper reads the dataset.
  // Callbacks in node data would rebuild every node on each render.

  /** Open a lot's items popover and fetch its records. `focusedItemId` tints
   *  one row — the deep link passes it; a click doesn't. */
  const openLotItems = (id: number, focusedItemId: number | null = null) => {
    if (!fetchLotItems) return;
    setOpenLotId(id);
    setLotItems({ lotId: id, loading: true, error: null, items: [], focusedItemId });
    fetchLotItems(id)
      .then((items) => setLotItems((prev) => (prev?.lotId === id
        ? { lotId: id, loading: false, error: null, items: Array.isArray(items) ? items : [], focusedItemId }
        : prev)))
      .catch((err: unknown) => setLotItems((prev) => (prev?.lotId === id
        ? { lotId: id, loading: false, error: err instanceof Error ? err.message : String(err), items: [], focusedItemId }
        : prev)));
  };

  /** Click — or Enter/Space on a focused lot — toggles that lot's items popover. */
  const toggleLotItems = (id: number) => {
    if (openLotId === id) {
      closePopover();
      return;
    }
    openLotItems(id);
  };

  /** The deep link's one-shot: select the lot's cage and open its popover. The
   *  ref keeps a later refetch (new `lots` identity) from reopening a popover
   *  the user has since closed; an unknown lot id degrades to nothing. */
  const deepLinkDone = useRef(false);
  useEffect(() => {
    if (focusLotId == null || deepLinkDone.current || !rfInstance) return;
    const lot = lots.find((l) => l.id === focusLotId);
    if (!lot) return;
    deepLinkDone.current = true;
    setSelectedCageId(lot.cage_id);
    openLotItems(focusLotId, focusItemId ?? null);
    focusLotInView(rfInstance, cages, lots, focusLotId);
  }, [focusLotId, lots, focusItemId, rfInstance, cages]);

  // The `fitView` prop was removed — its queued fit ran after node measurement
  // and overrode the deep-link's immediate fitBounds. Drive the plain mount's
  // fit-to-all imperatively instead, so the two viewport fits can't race.
  const plainFitDone = useRef(false);
  useEffect(() => {
    if (!rfInstance || focusLotId != null || plainFitDone.current) return;
    plainFitDone.current = true;
    void rfInstance.fitView();
  }, [rfInstance, focusLotId]);

  const handleActionClick = (e: React.MouseEvent) => {
    const el = (e.target as HTMLElement).closest<HTMLElement>('[data-action]');
    if (!el) return;
    const id = Number(el.dataset.id);
    if (el.dataset.action === 'add-lot') {
      setAddingLotCageId(id);
    } else if (el.dataset.action === 'delete-cage') {
      if (id === DRAFT_CAGE_ID) setDraft(null);
      else {
        const cage = cages.find((c) => c.id === id);
        if (cage) onDeleteCage?.(cage);
      }
    } else if (el.dataset.action === 'delete-lot') {
      const lot = lots.find((l) => l.id === id);
      if (lot) onDeleteLot?.(lot);
    } else if (el.dataset.action === 'show-lot-items') {
      // The lot root now carries the action, so clicks on the open panel's own
      // chrome (not a row) would bubble here — they shouldn't toggle it shut.
      if ((e.target as HTMLElement).closest('[data-lot-popover]')) return;
      toggleLotItems(id);
    } else if (el.dataset.action === 'open-lot-item') {
      const item = lotItems?.items.find((it) => it.id === id);
      if (item) onOpenLotItem?.(item);
    }
  };

  const handleFocusOut = (e: React.FocusEvent) => {
    const target = e.target as HTMLElement;
    const role = target.dataset.role;
    if (role === 'lot-input') {
      // Blur cancels; Enter commits (and unmounts) before this can matter.
      setAddingLotCageId(null);
      return;
    }
    if (role !== 'cage-code' && role !== 'cage-name') return;
    const cageEl = target.closest<HTMLElement>('[data-cage-id]');
    // Tabbing between the two header fields is still editing — don't commit yet.
    if (e.relatedTarget instanceof Node && cageEl?.contains(e.relatedTarget)) return;
    const code = (cageEl?.querySelector<HTMLInputElement>('input[data-role="cage-code"]'))?.value.trim() ?? '';
    const name = (cageEl?.querySelector<HTMLInputElement>('input[data-role="cage-name"]'))?.value.trim() ?? '';
    const cageId = Number(cageEl?.dataset.cageId);
    if (cageId === DRAFT_CAGE_ID) {
      if (!code) {
        // Name-only is a validation error, not a discard — keep the draft so
        // nothing typed is lost; a fully empty draft blurs away silently.
        if (name) {
          onValidationError?.('Code is required — enter one, or discard the cage.');
          return;
        }
        setDraft(null);
        return;
      }
      if (onCreateCage) void onCreateCage(code, name).then((ok) => { if (ok) setDraft(null); });
      return;
    }
    const orig = cages.find((c) => c.id === cageId);
    if (!orig) return;
    if (code === orig.code.trim() && name === orig.name.trim()) return; // Nothing changed.
    if (!code) {
      // An emptied code is invalid — snap the field back instead of sending it.
      const codeInput = cageEl?.querySelector<HTMLInputElement>('input[data-role="cage-code"]');
      if (codeInput) codeInput.value = orig.code;
      return;
    }
    onUpdateCage?.(cageId, { code, name });
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    // Escape closes the items popover wherever focus sits inside the canvas.
    if (e.key === 'Escape' && openLotId != null) {
      closePopover();
      return;
    }
    const target = e.target as HTMLElement;
    // Keyboard path the search-glass button used to provide: Enter/Space on a
    // focused lot toggles its popover. Nearest data-action wins, so the delete
    // button inside a lot keeps its own Enter/Space behavior.
    const actionEl = target.closest<HTMLElement>('[data-action]');
    if (actionEl && actionEl.dataset.action === 'show-lot-items' && (e.key === 'Enter' || e.key === ' ')) {
      e.preventDefault();
      toggleLotItems(Number(actionEl.dataset.id));
      return;
    }
    if (target.dataset.role !== 'lot-input') {
      // Cage fields: Enter blurs, so the focusout path above commits it.
      const role = target.dataset.role;
      if ((role === 'cage-code' || role === 'cage-name') && e.key === 'Enter') {
        (target as HTMLInputElement).blur();
      }
      return;
    }
    if (e.key === 'Escape') {
      setAddingLotCageId(null);
      return;
    }
    if (e.key !== 'Enter') return;
    e.preventDefault();
    if (!onCreateLot) return;
    const lotNumber = (target as HTMLInputElement).value.trim();
    if (!lotNumber) {
      setAddingLotCageId(null); // Empty Enter cancels.
      return;
    }
    const cageId = Number(target.dataset.cageId);
    void onCreateLot(cageId, lotNumber).then((ok) => { if (ok) setAddingLotCageId(null); });
  };

  return (
    <div
      className={`relative ${heightClass} overflow-hidden rounded-lg border border-[#27272a] bg-[#18181b]`}
      onClick={handleActionClick}
      onBlur={handleFocusOut}
      onKeyDown={handleKeyDown}
    >
      {cages.length === 0 && !draft ? (
        <div className="flex h-full items-center justify-center">
          <p className="text-xs text-[#71717a]">{emptyMessage}</p>
        </div>
      ) : (
        <ReactFlow
          proOptions={{ hideAttribution: true }}
          onInit={setRfInstance}
          nodes={flowNodes}
          onNodesChange={(changes) => setFlowNodes((nds) => changes.applyTo(nds))}
          nodeTypes={nodeTypes}
          onNodeDragStop={editable ? handleDragStop : undefined}
          onNodeClick={editable ? handleNodeClick : undefined}
          onPaneClick={() => { setSelectedCageId(null); closePopover(); }}
          nodesDraggable={editable}
          nodesConnectable={false}
          elementsSelectable={false}
          deleteKeyCode={null}
          snapToGrid={editable}
          snapGrid={SNAP_GRID}
          minZoom={0.1}
          maxZoom={2}
        />
      )}

      {/* "+ New Cage" replaces the old drag palette — new lots now live inside
          each cage box, so cage creation is the only canvas-level affordance. */}
      {editable && onCreateCage && (
        <button
          type="button"
          className="absolute right-3 top-3 z-10 rounded-md border border-violet-500/50 px-3 py-1.5 text-sm font-medium text-violet-400 transition-colors duration-150 hover:border-violet-500 hover:bg-violet-500/10"
          onClick={() => {
            if (draft) return;
            setDraft({ id: DRAFT_CAGE_ID, code: '', name: '', pos_x: null, pos_y: null, created_at: '', updated_at: '' });
          }}
        >
          + New Cage
        </button>
      )}
    </div>
  );
};

export default CageLotMap;