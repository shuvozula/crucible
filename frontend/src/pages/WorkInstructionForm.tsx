import React, { useEffect, useMemo, useRef, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import SearchSelect, { type SearchSelectOption } from '../components/SearchSelect';
import { backButtonClass, backArrow, inputClass, labelClass } from './XBomItem';

/**
 * Detailed work-instruction authoring form (`/work-instructions/new`, spec
 * 2026-12-26). The asset is compulsory — CAD diagrams live on the asset, so
 * every instruction is grounded in one. Steps are composed here (root steps
 * in the house dialog, sub-steps in an inline indented editor, three tiers
 * max) and POSTed parents-first on save; the page then opens the new
 * instruction's detail view.
 */

const cardClass = 'rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-5';
const chipClass =
  'inline-flex items-center rounded px-1.5 py-0.5 text-xs bg-[#1c1c1f] text-[#a1a1aa] border border-[#3f3f46]';
const actionClass =
  'px-2 py-1 text-xs rounded border border-[#3f3f46] text-[#a1a1aa] hover:text-[#fafafa] hover:border-[#52525b] transition-colors duration-150';
const addBtnClass =
  'px-3 py-1.5 rounded-md border border-violet-500/50 text-sm font-medium text-violet-400 hover:bg-violet-500/10 hover:border-violet-500 transition-colors duration-150';
const saveBtnClass =
  'inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed';

interface CenterRow {
  id: number;
  code?: string;
  name?: string;
}
interface StationRow {
  id: number;
  code?: string;
  name?: string;
  is_cabinet?: boolean;
}
interface ToolRow {
  id: number;
  asset_name: string;
  serial_number?: string;
  work_center_id?: number | null;
}

/** One authored step (or sub-step) held in the form until save. `key` is a
 *  render id only; `children` nest to two levels (Step → sub → sub-sub). */
interface StepDraft {
  key: number;
  description: string;
  workCenterId: number | null;
  workStationId: number | null;
  estimatedTime: string;
  toolIds: number[];
  safety: string;
  checkpoints: string;
  deliverTo: string;
  children: StepDraft[];
}

/** The open inline step editor. `parentPath` locates the parent list ([] =
 *  the top-level Steps panel, [i] a root step's children, [i, j] deeper);
 *  `childIndex` null = append a new child, otherwise it replaces the
 *  existing child at that index. */
interface InlineEditor {
  parentPath: number[];
  childIndex: number | null;
  draft: StepDraft;
}

const centerLabel = (c: CenterRow): string => [c.code, c.name].filter(Boolean).join(' — ') || `Center #${c.id}`;
const stationLabel = (s: StationRow): string => [s.code, s.name].filter(Boolean).join(' — ') || `Station #${s.id}`;

/** Required-field check shared by the step dialog, the inline editor and save. */
const stepError = (d: StepDraft): string | null => {
  if (!d.description.trim()) return 'A step needs a name.';
  if (d.workCenterId == null) return 'Every step needs a work center.';
  if (!d.deliverTo.trim()) return 'Every step needs a deliver-to location.';
  return null;
};

const cloneDraft = (d: StepDraft): StepDraft => ({
  ...d,
  toolIds: [...d.toolIds],
  children: d.children.map(cloneDraft),
});

/** Walks a [rootIdx, childIdx?] path to the draft it names. */
const nodeAt = (steps: StepDraft[], path: number[]): StepDraft => {
  let node = steps[path[0]!]!;
  for (const i of path.slice(1)) node = node.children[i]!;
  return node;
};

/**
 * Controlled step field set — hosted by the inline step editor, which keeps
 * the draft in `editor` state and receives every change via `onChange`.
 */
function StepFields({
  initial,
  initialError,
  centers,
  tools,
  onChange,
}: {
  initial: StepDraft;
  initialError?: string | null;
  centers: CenterRow[];
  tools: ToolRow[];
  onChange: (next: StepDraft) => void;
}) {
  const [draft, setDraft] = useState<StepDraft>(initial);
  const [stations, setStations] = useState<StationRow[]>([]);
  const [toolQuery, setToolQuery] = useState('');

  // Stations follow the chosen center; cabinets are storage, never a work position.
  useEffect(() => {
    if (draft.workCenterId == null) {
      setStations([]);
      return;
    }
    let cancelled = false;
    api.workStations
      .getByCenter(draft.workCenterId)
      .then((rows) => {
        if (!cancelled) setStations((rows as StationRow[]).filter((s) => !s.is_cabinet));
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [draft.workCenterId]);

  const push = (patch: Partial<StepDraft>) => {
    const next = { ...draft, ...patch };
    setDraft(next);
    onChange(next);
  };

  /** The registry narrows to the step's work center once one is chosen; the
   *  search box then filters those rows by name or serial, case-insensitive. */
  const centerTools = useMemo(() => {
    const rows =
      draft.workCenterId == null ? tools : tools.filter((t) => t.work_center_id === draft.workCenterId);
    return [...rows].sort((a, b) => a.asset_name.localeCompare(b.asset_name));
  }, [tools, draft.workCenterId]);

  const toolQueryNorm = toolQuery.trim().toLowerCase();
  const visibleTools = toolQueryNorm
    ? centerTools.filter(
        (t) =>
          t.asset_name.toLowerCase().includes(toolQueryNorm) ||
          (t.serial_number ?? '').toLowerCase().includes(toolQueryNorm),
      )
    : centerTools;

  return (
    <div className="space-y-3">
      {initialError && <p className="text-sm text-red-400">{initialError}</p>}
      <div>
        <label className={labelClass}>Step name *</label>
        <input
          className={inputClass}
          value={draft.description}
          onChange={(e) => push({ description: e.target.value })}
          placeholder="e.g. Torque the engine-mount fasteners to 90 Nm"
        />
      </div>
      <div className="grid grid-cols-2 gap-3">
        <div>
          <label className={labelClass}>Work center *</label>
          <select
            className={inputClass}
            value={draft.workCenterId ?? ''}
            onChange={(e) => {
              const nextCenterId = e.target.value ? Number(e.target.value) : null;
              push({
                workCenterId: nextCenterId,
                workStationId: null,
                // The tool list narrows to the new center; drop selections it
                // can no longer show, or they would save invisibly.
                toolIds:
                  nextCenterId == null
                    ? draft.toolIds
                    : draft.toolIds.filter((id) =>
                        tools.some((t) => t.id === id && t.work_center_id === nextCenterId),
                      ),
              });
            }}
          >
            <option value="">Select a work center…</option>
            {centers.map((c) => (
              <option key={c.id} value={String(c.id)}>
                {centerLabel(c)}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label className={labelClass}>Work station</label>
          <select
            className={inputClass}
            value={draft.workStationId ?? ''}
            disabled={draft.workCenterId == null}
            onChange={(e) => push({ workStationId: e.target.value ? Number(e.target.value) : null })}
          >
            <option value="">None</option>
            {stations.map((s) => (
              <option key={s.id} value={String(s.id)}>
                {stationLabel(s)}
              </option>
            ))}
          </select>
        </div>
      </div>
      <div>
        <label className={labelClass}>Estimated time (minutes)</label>
        <input
          type="number"
          min="0"
          step="any"
          className={inputClass}
          value={draft.estimatedTime}
          onChange={(e) => push({ estimatedTime: e.target.value })}
          placeholder="e.g. 15"
        />
      </div>
      <div>
        <label className={labelClass}>Tools from inventory</label>
        {centerTools.length === 0 ? (
          <p className="text-xs text-[#71717a]">
            {draft.workCenterId != null
              ? 'No tool instances registered at this work center yet.'
              : 'No tool instances registered yet.'}
          </p>
        ) : (
          <>
            <input
              className={inputClass}
              value={toolQuery}
              onChange={(e) => setToolQuery(e.target.value)}
              placeholder="Search tools by name or serial…"
            />
            <div className="mt-2 max-h-40 space-y-1 overflow-y-auto rounded-md border border-[#3f3f46] bg-[#27272a] p-2">
              {visibleTools.length === 0 ? (
                <p className="text-xs text-[#71717a]">No tools match "{toolQuery.trim()}".</p>
              ) : (
                visibleTools.map((t) => (
                  <label key={t.id} className="flex items-center gap-2 text-sm text-[#fafafa]">
                    <input
                      type="checkbox"
                      checked={draft.toolIds.includes(t.id)}
                      onChange={() =>
                        push({
                          toolIds: draft.toolIds.includes(t.id)
                            ? draft.toolIds.filter((id) => id !== t.id)
                            : [...draft.toolIds, t.id],
                        })
                      }
                    />
                    <span>
                      {t.asset_name}
                      {t.serial_number ? <span className="text-xs text-[#71717a]"> · {t.serial_number}</span> : null}
                    </span>
                  </label>
                ))
              )}
            </div>
          </>
        )}
      </div>
      <div>
        <label className={labelClass}>Safety precautions</label>
        <textarea className={inputClass} rows={2} value={draft.safety} onChange={(e) => push({ safety: e.target.value })} />
      </div>
      <div>
        <label className={labelClass}>Quality checkpoints</label>
        <textarea
          className={inputClass}
          rows={2}
          value={draft.checkpoints}
          onChange={(e) => push({ checkpoints: e.target.value })}
        />
      </div>
      <div>
        <label className={labelClass}>Deliver to *</label>
        <select
          className={inputClass}
          value={draft.deliverTo}
          onChange={(e) => push({ deliverTo: e.target.value })}
        >
          <option value="">Select a location…</option>
          {centers.map((c) => (
            <option key={c.id} value={c.name || c.code || `Center #${c.id}`}>
              {centerLabel(c)}
            </option>
          ))}
          <option value="Complete">Complete</option>
        </select>
      </div>
    </div>
  );
}

const WorkInstructionForm: React.FC = () => {
  const keySeq = useRef(0);
  const [title, setTitle] = useState('');
  const [version, setVersion] = useState('1.0');
  const [description, setDescription] = useState('');
  const [asset, setAsset] = useState<SearchSelectOption | null>(null);
  const usedAssets = useRef<Set<number>>(new Set());
  const [centers, setCenters] = useState<CenterRow[]>([]);
  const [tools, setTools] = useState<ToolRow[]>([]);
  const [steps, setSteps] = useState<StepDraft[]>([]);
  const [editor, setEditor] = useState<InlineEditor | null>(null);
  const [editorError, setEditorError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.workCenters.getAll().then((rows) => setCenters(rows as CenterRow[])).catch(() => {});
    api.tools.getAll().then((rows) => setTools(rows as ToolRow[])).catch(() => {});
    // The picker offers only assets no instruction already uses; a failed
    // fetch degrades to the old show-everything behavior.
    api.workInstructions
      .getAll()
      .then((rows) => {
        for (const wi of Array.isArray(rows) ? rows : []) {
          if (wi?.asset_id != null) usedAssets.current.add(wi.asset_id);
        }
      })
      .catch(() => {});
  }, []);

  const emptyDraft = (): StepDraft => ({
    key: keySeq.current++,
    description: '',
    workCenterId: null,
    workStationId: null,
    estimatedTime: '',
    toolIds: [],
    safety: '',
    checkpoints: '',
    deliverTo: '',
    children: [],
  });

  const centerLabelById = (id: number | null): string | null => {
    if (id == null) return null;
    const c = centers.find((x) => x.id === id);
    return c ? centerLabel(c) : `Center #${id}`;
  };

  // ---- Inline step editor — every tier lives here ----
  /** `parentPath` [] edits the top-level Steps list; [i] a root step's
   *  children; [i, j] deeper. `childIndex` null appends a new child,
   *  otherwise it replaces the existing child at that index. */
  const openStepEditor = (parentPath: number[], childIndex: number | null) => {
    setEditorError(null);
    const existing = childIndex == null ? null : nodeAt(steps, [...parentPath, childIndex]);
    setEditor({
      parentPath,
      childIndex,
      draft: existing ? cloneDraft(existing) : emptyDraft(),
    });
  };

  const closeEditor = () => {
    setEditor(null);
    setEditorError(null);
  };

  const commitEditor = () => {
    if (!editor) return;
    const err = stepError(editor.draft);
    if (err) {
      setEditorError(err);
      return;
    }
    setSteps((prev) => {
      const next = prev.map(cloneDraft);
      if (editor.parentPath.length === 0) {
        if (editor.childIndex == null) next.push(editor.draft);
        else next[editor.childIndex] = editor.draft;
        return next;
      }
      const parent = nodeAt(next, editor.parentPath);
      if (editor.childIndex == null) parent.children.push(editor.draft);
      else parent.children[editor.childIndex] = editor.draft;
      return next;
    });
    closeEditor();
  };

  const removeAt = (path: number[]) => {
    setSteps((prev) => {
      const next = prev.map(cloneDraft);
      if (path.length === 1) next.splice(path[0]!, 1);
      else {
        const parent = nodeAt(next, path.slice(0, -1));
        parent.children.splice(path[path.length - 1]!, 1);
      }
      return next;
    });
  };

  /** The inline editor panel, keyed so switching between editors remounts
   *  `StepFields` instead of carrying stale field state across. */
  const editorPanel = (editorKey: string, confirmLabel: string) =>
    editor && (
      <div className="mt-2 rounded-md border border-violet-500/40 bg-[#1c1c1f] p-3">
        <StepFields
          key={editorKey}
          initial={editor.draft}
          initialError={editorError}
          centers={centers}
          tools={tools}
          onChange={(v) => setEditor((e) => (e ? { ...e, draft: v } : e))}
        />
        <div className="mt-3 flex items-center gap-2">
          <button type="button" className={addBtnClass} onClick={commitEditor}>
            {confirmLabel}
          </button>
          <button type="button" className={actionClass} onClick={closeEditor}>
            Cancel
          </button>
        </div>
      </div>
    );

  /** Renders one draft row and its nested children; `path` drives the
   *  depth-aware label (1 → 1.1 → 1.1.1) and the row's handlers. */
  const renderStep = (s: StepDraft, path: number[]): React.ReactNode => {
    const depth = path.length;
    const lastIdx = path[depth - 1]!;
    const pathMatches = (a: number[], b: number[]): boolean => a.length === b.length && a.every((p, i) => p === b[i]);
    const editorHere =
      editor != null &&
      editor.childIndex != null &&
      editor.childIndex === lastIdx &&
      pathMatches(editor.parentPath, path.slice(0, -1));
    const addingHere = editor != null && editor.childIndex == null && pathMatches(editor.parentPath, path);
    const centerName = centerLabelById(s.workCenterId);
    return (
      <li key={s.key}>
        <div className="rounded-md border border-[#3f3f46] bg-[#27272a] p-3">
          <div className="flex flex-wrap items-center gap-2">
            <span className="font-mono text-xs text-[#a1a1aa]">{path.map((p) => p + 1).join('.')}</span>
            <span className="text-sm text-[#fafafa]">
              {s.description.trim() || <em className="text-[#71717a]">Unnamed step</em>}
            </span>
            {centerName && <span className={chipClass}>{centerName}</span>}
            {s.estimatedTime.trim() && <span className={chipClass}>{Number(s.estimatedTime)} min</span>}
            {s.toolIds.length > 0 && (
              <span className={chipClass}>
                {s.toolIds.length} tool{s.toolIds.length === 1 ? '' : 's'}
              </span>
            )}
            <div className="ml-auto flex items-center gap-1">
              <button
                type="button"
                className={actionClass}
                onClick={() => openStepEditor(path.slice(0, -1), lastIdx)}
              >
                Edit
              </button>
              {depth < 3 && (
                <button type="button" className={actionClass} onClick={() => openStepEditor(path, null)}>
                  + sub-step
                </button>
              )}
              <button type="button" className={actionClass} onClick={() => removeAt(path)}>
                Remove
              </button>
            </div>
          </div>
          {editor && editorHere && editorPanel(`edit:${editor.parentPath.join('/')}:${lastIdx}`, depth === 1 ? 'Save step' : 'Save sub-step')}
        </div>
        {s.children.length > 0 && (
          <ul className="mt-2 ml-6 space-y-2">{s.children.map((c, j) => renderStep(c, [...path, j]))}</ul>
        )}
        {editor && addingHere && editorPanel(`add:${editor.parentPath.join('/')}`, 'Add sub-step')}
      </li>
    );
  };

  // ---- Save: POST the instruction, then its steps parents-first ----
  const save = async () => {
    setError(null);
    if (!title.trim()) {
      setError('The instruction needs a title.');
      return;
    }
    if (!asset) {
      setError('An asset is required — every instruction is based on one.');
      return;
    }
    setSaving(true);
    try {
      const wi = await api.workInstructions.create({
        title: title.trim(),
        version: version.trim() || undefined,
        description: description.trim() || undefined,
        asset_id: asset.id,
      });
      const wiId = wi.id as number;
      const postStep = async (d: StepDraft, parentId: number | null) => {
        const created = await api.workInstructionSteps.create(wiId, {
          description: d.description.trim(),
          work_center_id: d.workCenterId,
          work_station_id: d.workStationId ?? undefined,
          estimated_time: d.estimatedTime.trim() ? Number(d.estimatedTime) : undefined,
          tool_ids: d.toolIds,
          safety_precautions: d.safety.trim() || undefined,
          quality_checkpoints: d.checkpoints.trim() || undefined,
          deliver_to_location: d.deliverTo.trim(),
          parent_step_id: parentId ?? undefined,
        });
        for (const child of d.children) await postStep(child, created.id as number);
      };
      for (const s of steps) await postStep(s, null);
      moduleNavigator.navigateTo(`/work-instructions/${wiId}`);
    } catch (e) {
      // A mid-chain failure can leave a partial instruction (the save is
      // non-transactional, house precedent); the banner names the API error.
      setError(e instanceof Error ? e.message : 'Failed to save the work instruction.');
      setSaving(false);
    }
  };

  return (
    <div className="p-6 space-y-5 max-w-3xl">
      <div className="flex items-center gap-4">
        <button
          type="button"
          onClick={() => moduleNavigator.navigateTo('/work-instructions')}
          className={backButtonClass}
        >
          {backArrow}
          Back to Work Instructions
        </button>
        <h1 className="text-xl font-semibold text-[#fafafa]">New Work Instruction</h1>
      </div>

      {error && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm">
          {error}
        </div>
      )}

      <div className={cardClass}>
        <h2 className="text-sm font-semibold uppercase tracking-wide text-[#71717a] mb-3">Instruction</h2>
        <div className="space-y-3">
          <div>
            <label className={labelClass}>Title *</label>
            <input
              className={inputClass}
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder="e.g. Engine-mount torque procedure"
            />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className={labelClass}>Version</label>
              <input className={inputClass} value={version} onChange={(e) => setVersion(e.target.value)} />
            </div>
            <div>
              <label className={labelClass}>Asset *</label>
              {asset ? (
                <div className="inline-flex items-center gap-2 rounded-full border border-violet-500/40 bg-[#1c1c1f] px-3 py-2">
                  <svg className="h-4 w-4 shrink-0 text-violet-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                    <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" />
                    <path d="m3.3 7 8.7 5 8.7-5" />
                    <path d="M12 22V12" />
                  </svg>
                  <span className="truncate text-sm text-[#fafafa]">{asset.label}</span>
                  <button
                    type="button"
                    aria-label="Remove asset"
                    onClick={() => setAsset(null)}
                    className="shrink-0 text-[#a1a1aa] transition-colors hover:text-[#fafafa]"
                  >
                    <svg className="h-3.5 w-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
                      <path d="M18 6 6 18M6 6l12 12" />
                    </svg>
                  </button>
                </div>
              ) : (
                <SearchSelect
                  fetchQuery={(q) =>
                    api.assets
                      .getAll(q)
                      .then((data) =>
                        (Array.isArray(data) ? data : [])
                          // Assigned assets are hidden before the 20-row cap.
                          .filter((a: any) => !usedAssets.current.has(a.id))
                          .slice(0, 20)
                          .map((a: any) => ({
                            id: a.id as number,
                            label: `${a.assetCode} — ${a.name}`,
                          })),
                      )
                  }
                  onSelect={(o) => setAsset(o)}
                  placeholder="Search assets…"
                />
              )}
            </div>
          </div>
          <div>
            <label className={labelClass}>Description</label>
            <input
              className={inputClass}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
          </div>
        </div>
      </div>

      <div className={cardClass}>
        <div className="flex items-center justify-between mb-3">
          <h2 className="text-sm font-semibold uppercase tracking-wide text-[#71717a]">Steps</h2>
          <button type="button" className={addBtnClass} onClick={() => openStepEditor([], null)}>
            + Add step
          </button>
        </div>
        {steps.length === 0 ? (
          <p className="text-sm text-[#71717a]">
            No steps yet. Steps run in order; sub-steps nest under a step, up to three levels.
          </p>
        ) : (
          <ul className="space-y-2">{steps.map((s, i) => renderStep(s, [i]))}</ul>
        )}
        {editor && editor.childIndex == null && editor.parentPath.length === 0 && editorPanel('add:root', 'Add step')}
      </div>

      <div className="flex items-center gap-3">
        <button type="button" onClick={save} disabled={saving} className={saveBtnClass}>
          {saving ? 'Saving…' : 'Save instruction'}
        </button>
        <button
          type="button"
          onClick={() => moduleNavigator.navigateTo('/work-instructions')}
          disabled={saving}
          className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50 disabled:cursor-not-allowed"
        >
          Cancel
        </button>
      </div>
    </div>
  );
};

export default WorkInstructionForm;