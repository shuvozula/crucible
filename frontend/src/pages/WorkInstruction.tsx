import React, { Suspense, useEffect, useMemo, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import DataPage from './DataPage';
import LabelBubble from '../components/LabelBubble';
import { useDialog } from '../components/dialog';
import { backButtonClass, backArrow } from './XBomItem';
import { WI_STATUS_COLORS } from './WorkOrderForm';
import {
  deliverTo,
  groupStepsByCenter,
  nestChildSteps,
  resolveStepTools,
  stepLabel,
  type RoutingStep,
  type StepNode,
} from '../utils/workInstructionRouting';
import type { AssetFull } from '../types';

const CadViewer = React.lazy(() => import('../components/CadViewer'));

/**
 * Work-Instructions module (spec 2026-12-19). The catalog
 * (`/work-instructions`) is the house DataPage table — sortable columns, a
 * Work-Order bubble column for attached instructions, and a New button that
 * creates draft instructions. One instruction (`/work-instructions/{id}`)
 * opens the detail layout: a violet-headed details band on top, then a 30/70
 * split — the step list on the left, the selected step's panel on the right
 * (description, tools, safety, checkpoints, and the asset's CAD diagram).
 */

/** Loose catalog row — the work-instructions endpoint's shape. */
interface InstructionRow {
  id: number;
  title?: string;
  version?: string;
  description?: string | null;
  status?: string;
  asset_id?: number | null;
  work_order_id?: number | null;
}

/** One work_instruction_steps row (GET /work-instruction-steps). The routing
 *  endpoint enriches every row with its center, station and work-order labels
 *  (spec 2026-12-20), so nothing here needs a second fetch to name them. */
type StepRow = RoutingStep;

/** Work-order rows, for resolving bubble labels (id → work_order_number). */
interface WoRow {
  id: number;
  work_order_number?: string;
}

/** One tools row (GET /api/tools) — the registry the detail pane's bubbles resolve. */
interface ToolRow {
  id: number;
  asset_name: string;
  /** The cabinet the tool lives in; null/absent = Unassigned. */
  work_center_id?: number | null;
}

/** `/work-instructions/{id}` opens one instruction; the bare path lists the catalog. */
const readInstructionId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'work-instructions') return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) && id > 0 ? id : null;
};

/** `?step={id}` — the selected step. Selection writes it (replaced, not pushed)
 *  so Back from a work-center/station link restores the step's focus; a stale
 *  id is ignored by the load effect, which falls back to the first step. */
const readStepParam = (): number | null => {
  const raw = new URLSearchParams(window.location.search).get('step');
  if (raw == null) return null;
  const id = Number(raw);
  return Number.isInteger(id) && id > 0 ? id : null;
};

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';
const fieldLabelClass = 'text-xs uppercase tracking-wide text-[#71717a]';
const linkClass = 'text-violet-400 transition-colors duration-150 hover:text-violet-300';
const emptyNoteClass =
  'rounded-md border border-dashed border-[#3f3f46] px-4 py-6 text-center text-sm text-[#71717a]';
const cardClass = 'rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-4';
const toolBubbleClass =
  'rounded-full border border-[#3f3f46] bg-[#27272a] px-2.5 py-1 text-xs transition-colors duration-150';

const WorkInstruction: React.FC = () => {
  const { openDialog } = useDialog();
  const [instructionId, setInstructionId] = useState<number | null>(readInstructionId);
  const [catalog, setCatalog] = useState<InstructionRow[]>([]);
  const [wos, setWos] = useState<WoRow[]>([]);
  const [instruction, setInstruction] = useState<InstructionRow | null>(null);
  const [steps, setSteps] = useState<StepRow[]>([]);
  const [asset, setAsset] = useState<AssetFull | null>(null);
  /** The asset's BOM (an asset owns at most one) — the top band's BOM link. */
  const [bom, setBom] = useState<{ id: number; name?: string; version?: string } | null>(null);
  /** The tools registry — resolves the detail pane's Required-tools bubbles. */
  const [tools, setTools] = useState<ToolRow[]>([]);
  const [selectedStepId, setSelectedStepId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<string | null>(null);
  const [showCadViewer, setShowCadViewer] = useState(false);

  // Route sync — back/forward and moduleNavigator navigation (WorkOrders precedent).
  useEffect(() => {
    const sync = () => setInstructionId(readInstructionId());
    window.addEventListener('popstate', sync);
    const unsubscribe = moduleNavigator.subscribe(sync);
    return () => {
      window.removeEventListener('popstate', sync);
      unsubscribe();
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      setLoading(true);
      setError(null);
      setInstruction(null);
      setSteps([]);
      setAsset(null);
      setBom(null);
      setTools([]);
      setSelectedStepId(null);
      try {
        // The WO rows back the catalog's bubble column and the detail band's
        // "used by" line; a failed WO fetch must not sink the catalog.
        const [all, woRows] = await Promise.all([
          api.workInstructions.getAll(),
          api.workOrders.getAll().catch(() => [] as WoRow[]),
        ]);
        if (cancelled) return;
        setCatalog(all);
        setWos(Array.isArray(woRows) ? (woRows as WoRow[]) : []);
        if (instructionId === null) return;
        const ins = all.find((i) => i.id === instructionId) ?? null;
        setInstruction(ins);
        if (!ins) {
          setError(`Work instruction ${instructionId} not found`);
          return;
        }
        const [stepRows, assetRow, bomRow, toolRows] = await Promise.all([
          // The routing endpoint is the only one that enriches rows with center,
          // station and work-order labels — filter it to this instruction. It
          // orders by (step_number, sub_number, id) like the old endpoint, so
          // the first-step preselect below is unaffected.
          api.workInstructionSteps
            .getAll()
            .then((rows) => rows.filter((r) => r.work_instruction_id === instructionId)),
          ins.asset_id
            ? api.assets.getById(ins.asset_id).then((data) => data as AssetFull).catch(() => null)
            : Promise.resolve(null),
          // The asset's BOM for the top band's link — client-side filter like
          // BOMManagement's asset view; a failed fetch degrades to no link.
          ins.asset_id
            ? api.xboms
                .getAll()
                .then((rows) =>
                  (Array.isArray(rows) ? rows : []).find(
                    (b: { asset_id?: number | null }) => b.asset_id === ins.asset_id,
                  ) ?? null,
                )
                .catch(() => null)
            : Promise.resolve(null),
          // The tools registry resolves the Required-tools bubbles; a failed
          // fetch hides them — no instance, no entry.
          api.tools.getAll().catch(() => [] as ToolRow[]),
        ]);
        if (cancelled) return;
        setSteps(stepRows);
        setAsset(assetRow);
        setBom(bomRow);
        setTools(Array.isArray(toolRows) ? (toolRows as ToolRow[]) : []);
        // A ?step= deep link wins over the first-step default; an id from a
        // stale URL falls back so the panel never lands on nothing.
        const wanted = readStepParam();
        setSelectedStepId(
          wanted != null && stepRows.some((r) => r.id === wanted)
            ? wanted
            : stepRows.length > 0
              ? stepRows[0].id
              : null,
        );
      } catch (e) {
        if (!cancelled) setError(e instanceof Error ? e.message : 'Failed to load work instruction');
      } finally {
        if (!cancelled) setLoading(false);
      }
    };
    load();
    return () => {
      cancelled = true;
    };
  }, [instructionId]);

  // Grouping keeps every row, so the load's first-step preselect still resolves.
  const groups = useMemo(() => groupStepsByCenter(nestChildSteps(steps)), [steps]);
  // The routing rows arrive enriched, so the detail pane names center and
  // station without a second fetch.
  const selectedStep = steps.find((s) => s.id === selectedStepId) ?? null;
  const delivery = selectedStep ? deliverTo(steps, selectedStep.id) : null;

  // Selection is URL-owned (?step=) and replaced, not pushed: clicking through
  // steps must not spam Back, and the entry survives navigating away and back.
  const selectStep = (id: number) => {
    setSelectedStepId(id);
    const url = new URL(window.location.href);
    url.searchParams.set('step', String(id));
    window.history.replaceState(null, '', url.toString());
  };

  /** A step and its children, indented — nesting precedents: `AssetGenealogyTree`. */
  const renderSteps = (nodes: StepNode[], depth = 0): React.ReactNode =>
    nodes.map((node) => (
      <div key={node.id} className={depth > 0 ? 'ml-4' : undefined}>
        <button
          type="button"
          onClick={() => selectStep(node.id)}
          className={`w-full rounded-md border px-3 py-2 text-left transition-colors ${
            node.id === selectedStepId
              ? 'border-violet-500 bg-[rgba(139,92,246,0.08)]'
              : 'border-[#3f3f46] hover:border-violet-500/60'
          }`}
        >
          <div className="flex items-center gap-2">
            <span className="flex h-5 min-w-[20px] shrink-0 items-center justify-center rounded-full bg-[#27272a] px-1 text-xs text-[#a1a1aa]">
              {stepLabel(node)}
            </span>
            <span className="text-sm text-[#fafafa]">{node.description}</span>
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-3 pl-7 text-xs text-[#71717a]">
            {node.work_center_name && <span className="text-violet-300">{node.work_center_name}</span>}
            {node.required_tools && <span>Tools: {node.required_tools}</span>}
            {node.estimated_time != null && <span>Est. {Number(node.estimated_time)} min</span>}
          </div>
        </button>
        {node.children.length > 0 && <div className="mt-2 space-y-2">{renderSteps(node.children, depth + 1)}</div>}
      </div>
    ));
  const woLabel = (id: number | null | undefined) =>
    id == null ? '' : wos.find((w) => w.id === id)?.work_order_number ?? `WO #${id}`;

  /** A work order as a bubble chip — clickable, opens the WO edit page. */
  const woChip = (woId: number) => (
    <button
      type="button"
      title={`Open ${woLabel(woId)}`}
      onClick={(e) => {
        e.stopPropagation();
        moduleNavigator.navigateTo(`/work-orders/edit/${woId}`);
      }}
      className="rounded-full bg-[rgba(139,92,246,0.15)] px-2 py-0.5 text-[11px] font-semibold text-violet-300 transition-colors hover:bg-[rgba(139,92,246,0.3)]"
    >
      {woLabel(woId)}
    </button>
  );

  // ---- New-instruction dialog (the catalog's New button) ----
  const openNewDialog = () => {
    const f = { title: '', version: '1.0', description: '', assetId: '' };
    setFeedback(null);
    openDialog({
      type: 'custom',
      title: 'New Work Instruction',
      message: null,
      icon: 'none',
      confirmLabel: 'Create',
      children: (
        <div className="space-y-3">
          <div>
            <label className={labelClass}>Title</label>
            <input
              className={inputClass}
              defaultValue={f.title}
              onChange={(e) => { f.title = e.target.value; }}
              placeholder="e.g. Torque the engine-mount fasteners"
            />
          </div>
          <div>
            <label className={labelClass}>Version</label>
            <input
              className={inputClass}
              defaultValue={f.version}
              onChange={(e) => { f.version = e.target.value; }}
            />
          </div>
          <div>
            <label className={labelClass}>Description</label>
            <input
              className={inputClass}
              defaultValue={f.description}
              onChange={(e) => { f.description = e.target.value; }}
            />
          </div>
          <div>
            <label className={labelClass}>Asset ID</label>
            <input
              type="number"
              className={inputClass}
              defaultValue={f.assetId}
              onChange={(e) => { f.assetId = e.target.value; }}
              placeholder="Optional — links the instruction to an asset"
            />
          </div>
        </div>
      ),
    })
      .then(async () => {
        if (!f.title.trim()) {
          setFeedback('A work instruction needs a title.');
          return;
        }
        try {
          await api.workInstructions.create({
            title: f.title.trim(),
            version: f.version.trim() || undefined,
            description: f.description.trim() || undefined,
            asset_id: f.assetId.trim() ? Number(f.assetId) : undefined,
          });
          setCatalog(await api.workInstructions.getAll());
        } catch (e) {
          setFeedback(e instanceof Error ? e.message : 'Failed to create the work instruction.');
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  // ---- Catalog (bare /work-instructions): the house DataPage table ----
  if (instructionId === null) {
    return (
      <DataPage
        title="Work Instructions"
        addButtonLabel="New"
        onAddClick={openNewDialog}
        onRowClick={(item) => moduleNavigator.navigateTo(`/work-instructions/${item.id}`)}
        loading={loading}
        error={error}
        emptyMessage="No work instructions in the catalog yet."
        columns={['title', 'version', 'status', 'work_order']}
        columnLabels={{ work_order: 'Work Order' }}
        items={catalog}
        renderCell={(col, item) => {
          if (col === 'status') {
            return <LabelBubble label={item.status ?? 'draft'} color={WI_STATUS_COLORS[item.status ?? 'draft']} />;
          }
          if (col === 'work_order') {
            return item.work_order_id != null ? (
              woChip(item.work_order_id)
            ) : (
              <span className="text-[#52525b]">—</span>
            );
          }
          return undefined;
        }}
        sortValue={(item, col) => (col === 'work_order' ? item.work_order_id ?? -1 : undefined)}
        feedbackMessage={feedback}
      />
    );
  }

  // ---- One instruction: details band on top, 30/70 steps split below ----
  return (
    <div className="flex h-[calc(100vh-91px)] flex-col gap-3 px-6 pt-4 pb-4">
      <button
        type="button"
        className={backButtonClass}
        onClick={() => moduleNavigator.navigateTo('/work-instructions')}
      >
        {backArrow}
        Back to all Work Instructions
      </button>

      {error && (
        <div className="rounded-md border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] px-4 py-3 text-sm text-[#f87171]">
          {error}
        </div>
      )}

      {loading ? (
        <div className="flex flex-1 items-center justify-center text-sm text-[#a1a1aa]">Loading…</div>
      ) : (
        instruction && (
          <>
            {/* Top band: the instruction's details. */}
            <div className={`${cardClass} shrink-0`}>
              <h2 className="truncate text-xl font-semibold text-[#fafafa]">
                Work Instructions
                <span className="text-violet-400">
                  {' | '}
                  {instruction.title ?? `Instruction ${instruction.id}`}
                </span>
              </h2>
              <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-2 text-sm text-[#a1a1aa]">
                <span className="text-xs text-[#71717a]">v{instruction.version ?? '—'}</span>
                <LabelBubble
                  label={instruction.status ?? 'draft'}
                  color={WI_STATUS_COLORS[instruction.status ?? 'draft']}
                />
                <span className="flex items-center gap-1.5">
                  <span className={fieldLabelClass}>Asset</span>
                  {asset ? (
                    <button
                      type="button"
                      title={`Open ${asset.name}`}
                      onClick={() => moduleNavigator.navigateTo(`/asset/${asset.id}`)}
                      className={linkClass}
                    >
                      {asset.assetCode} — {asset.name}
                    </button>
                  ) : instruction.asset_id ? (
                    `Asset #${instruction.asset_id}`
                  ) : (
                    'No asset linked'
                  )}
                </span>
                <span className="flex items-center gap-1.5">
                  <span className={fieldLabelClass}>BOM</span>
                  {bom ? (
                    <button
                      type="button"
                      title={`Open ${bom.name ?? `BOM #${bom.id}`}`}
                      onClick={() => moduleNavigator.navigateTo(`/boms/${bom.id}`)}
                      className={linkClass}
                    >
                      {bom.name ?? `BOM #${bom.id}`}
                      {bom.version ? ` v${bom.version}` : ''}
                    </button>
                  ) : (
                    <span className="text-xs text-[#71717a]">No BOM</span>
                  )}
                </span>
                <span className="flex items-center gap-1.5">
                  <span className={fieldLabelClass}>Work Orders</span>
                  {instruction.work_order_id != null ? (
                    woChip(instruction.work_order_id)
                  ) : (
                    <span className="text-xs text-[#71717a]">Not attached to a work order</span>
                  )}
                </span>
              </div>
              {instruction.description && (
                <p className="mt-2 text-sm text-[#a1a1aa]">{instruction.description}</p>
              )}
            </div>

            {/* Bottom: 30% steps list | 70% step panel. */}
            <div className="flex min-h-0 flex-1 gap-3">
              <div className={`${cardClass} flex w-[30%] shrink-0 flex-col`}>
                <h3 className={fieldLabelClass}>Steps</h3>
                {steps.length === 0 ? (
                  <div className={`mt-3 ${emptyNoteClass}`}>No steps defined for this instruction yet.</div>
                ) : (
                  <div className="mt-3 flex-1 space-y-3 overflow-y-auto pr-1">
                    {groups.map((group) => (
                      <div key={group.centerId ?? 'unassigned'} className="space-y-2">
                        <div className={fieldLabelClass}>{group.centerName}</div>
                        {renderSteps(group.steps)}
                      </div>
                    ))}
                  </div>
                )}
              </div>

              <div className={`${cardClass} flex min-w-0 flex-1 flex-col`}>
                <h3 className={fieldLabelClass}>Step detail</h3>
                {selectedStep ? (
                  <div className="mt-3 min-h-0 flex-1 space-y-3 overflow-y-auto pr-1">
                    <div>
                      <div className={fieldLabelClass}>Step {stepLabel(selectedStep)}</div>
                      <p className="mt-1 text-sm text-[#fafafa]">{selectedStep.description}</p>
                    </div>
                    <div>
                      <div className={fieldLabelClass}>Work center</div>
                      {selectedStep.work_center_id != null ? (
                        <button
                          type="button"
                          title="Open this work center"
                          onClick={() => moduleNavigator.navigateTo(`/work-centers/${selectedStep.work_center_id}`)}
                          className={`mt-1 block text-sm ${linkClass}`}
                        >
                          {selectedStep.work_center_name ?? `Work Center #${selectedStep.work_center_id}`}
                        </button>
                      ) : (
                        <p className="mt-1 text-sm text-[#a1a1aa]">Unassigned</p>
                      )}
                    </div>
                    {selectedStep.work_station_id != null && (
                      <div>
                        <div className={fieldLabelClass}>Workstation</div>
                        {selectedStep.work_center_id != null ? (
                          <button
                            type="button"
                            title="Show this station on the work-center map"
                            onClick={() =>
                              moduleNavigator.navigateTo(
                                `/work-centers/${selectedStep.work_center_id}?station=${selectedStep.work_station_id}`,
                              )
                            }
                            className={`mt-1 block text-sm ${linkClass}`}
                          >
                            {selectedStep.work_station_name ?? `Work Station #${selectedStep.work_station_id}`}
                          </button>
                        ) : (
                          <p className="mt-1 text-sm text-[#a1a1aa]">
                            {selectedStep.work_station_name ?? `Work Station #${selectedStep.work_station_id}`}
                          </p>
                        )}
                      </div>
                    )}
                    <div>
                      <div className={fieldLabelClass}>Estimated time</div>
                      <p className="mt-1 text-sm text-[#a1a1aa]">
                        {selectedStep.estimated_time != null
                          ? `${Number(selectedStep.estimated_time)} min`
                          : '—'}
                      </p>
                    </div>
                    {resolveStepTools(selectedStep.required_tools, selectedStep.work_center_id, tools).length > 0 && (
                      <div>
                        <div className={fieldLabelClass}>Required tools</div>
                        <div className="mt-1.5 flex flex-wrap gap-1.5">
                          {resolveStepTools(selectedStep.required_tools, selectedStep.work_center_id, tools).map((b) => (
                            <button
                              key={b.id}
                              type="button"
                              title={`Show the ${b.name} in this center's cabinet`}
                              onClick={() => moduleNavigator.navigateTo(b.destination)}
                              className={`${toolBubbleClass} text-[#e4e4e7] hover:border-violet-500 hover:bg-[rgba(139,92,246,0.15)] hover:text-violet-300`}
                            >
                              {b.name}
                            </button>
                          ))}
                        </div>
                      </div>
                    )}
                    {selectedStep.safety_precautions && (
                      <div>
                        <div className={fieldLabelClass}>Safety precautions</div>
                        <p className="mt-1 text-sm text-[#fbbf24]">{selectedStep.safety_precautions}</p>
                      </div>
                    )}
                    {selectedStep.quality_checkpoints && (
                      <div>
                        <div className={fieldLabelClass}>Quality checkpoints</div>
                        <p className="mt-1 text-sm text-[#a1a1aa]">{selectedStep.quality_checkpoints}</p>
                      </div>
                    )}
                    {/* Derived handoff: the next top-level step in another center. */}
                    {delivery && (
                      <div>
                        <div className={fieldLabelClass}>Deliver to</div>
                        <p className="mt-1 text-sm text-[#a1a1aa]">
                          {delivery.work_center_id != null ? (
                            <button
                              type="button"
                              title="Open this work center"
                              onClick={() => moduleNavigator.navigateTo(`/work-centers/${delivery.work_center_id}`)}
                              className={linkClass}
                            >
                              {delivery.work_center_name ?? `Work Center #${delivery.work_center_id}`}
                            </button>
                          ) : (
                            delivery.work_center_name ?? 'Unassigned'
                          )}
                          {' — step '}
                          {stepLabel(delivery)}
                        </p>
                      </div>
                    )}

                    {/* The instruction's asset CAD — viewer modal on demand. The
                        schema has no step attachments; the drawing is the diagram. */}
                    <div className="border-t border-[#3f3f46] pt-3">
                      <div className={fieldLabelClass}>CAD diagram</div>
                      {asset?.cadDrawingFilename ? (
                        <button
                          type="button"
                          onClick={() => setShowCadViewer(true)}
                          className="mt-2 rounded-md border border-violet-500/50 px-3 py-1.5 text-sm font-medium text-violet-400 transition-colors hover:border-violet-500 hover:bg-violet-500/10"
                        >
                          View 3D — {asset.assetCode}
                        </button>
                      ) : (
                        <div className="mt-2 text-sm text-[#71717a]">
                          {asset
                            ? 'No CAD drawing for this asset.'
                            : instruction.asset_id
                              ? 'Asset not found.'
                              : 'No asset linked.'}
                        </div>
                      )}
                    </div>
                  </div>
                ) : (
                  <div className="mt-3 text-sm text-[#71717a]">Select a step to see its detail.</div>
                )}
              </div>
            </div>
          </>
        )
      )}

      {/* CAD Viewer modal — lazy-loaded, renders on top (house pattern) */}
      {showCadViewer && asset && (
        <Suspense
          fallback={
            <div className="fixed inset-0 z-50 flex items-center justify-center bg-black bg-opacity-75">
              <div className="text-white">Loading viewer...</div>
            </div>
          }
        >
          <CadViewer
            assetId={asset.id}
            assetCode={asset.assetCode}
            assetName={asset.name}
            assetDescription={asset.description}
            assetCategory={asset.category}
            onClose={() => setShowCadViewer(false)}
          />
        </Suspense>
      )}
    </div>
  );
};

export default WorkInstruction;