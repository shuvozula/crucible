import React, { useEffect, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import LabelBubble from '../components/LabelBubble';
import { backButtonClass, backArrow } from './XBomItem';

/**
 * Create / Edit Work-Order page (spec 2026-12-19) — reached by the board's New
 * Work-Order button (`/work-orders/new/{assetId}`) or the card drawer's Edit
 * button (`/work-orders/edit/{woId}`). The asset is locked
 * (greyed): a work order belongs to exactly one asset. The Work Instructions
 * table attaches approved catalog entries picked from a dropdown — the pick
 * adds the row immediately, and an × on each row removes it again. The amber
 * banner states the board's gate: the backend refuses ToDo → In Progress
 * until every attached instruction is approved. The form caches its draft in
 * sessionStorage, so navigating to a work instruction and back restores what
 * was being edited.
 */

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';

const msg = (e: unknown): string => (e instanceof Error ? e.message : 'Something went wrong');

/** Instruction status bubbles — draft/obsolete block the gate, so they read
 *  muted/red; approved reads green. */
export const WI_STATUS_COLORS: Record<string, { text: string; bg: string }> = {
  draft: { text: '#a1a1aa', bg: 'rgba(161,161,170,0.15)' },
  approved: { text: '#4ade80', bg: 'rgba(74,222,128,0.15)' },
  obsolete: { text: '#f87171', bg: 'rgba(248,113,113,0.15)' },
};

interface InstructionRow {
  id: number;
  title: string;
  version: string;
  status: string;
  work_order_id?: number | null;
  /** True while the attach POST is still owed — create mode, or an add made
   *  on the edit page. Flips false once the attach succeeds. */
  pending?: boolean;
}

interface FormDraft {
  /** Written only after a successful load. Drafts without it (older builds,
   *  or a failed load) can be empty placeholders — ignoring them stops a
   *  stale empty draft from shadowing the server rows in this tab. */
  ok: true;
  quantity: string;
  priority: string;
  notes: string;
  attached: InstructionRow[];
  createdId: number | null;
}

/** The form remounts on every navigation (popstate re-renders App), so the
 *  editable state is cached per tab in sessionStorage and restored on the
 *  way back. Cleared on submit, Cancel and Back — a navigation to a work
 *  instruction is a peek, the draft survives it. sessionStorage outlives
 *  reloads and redeploys, hence the ok-marker: unmarked drafts are ignored. */
const readDraft = (key: string): FormDraft | null => {
  try {
    const draft = JSON.parse(sessionStorage.getItem(key) ?? 'null') as FormDraft | null;
    return draft && draft.ok === true ? draft : null;
  } catch {
    return null;
  }
};

type Props = { mode: 'new'; assetId: number } | { mode: 'edit'; woId: number };

const WorkOrderForm: React.FC<Props> = (props) => {
  const woId = props.mode === 'edit' ? props.woId : null;
  const isEdit = woId != null;
  const draftKey =
    props.mode === 'edit' ? `wo-form-draft:edit:${props.woId}` : `wo-form-draft:new:${props.assetId}`;
  const [loading, setLoading] = useState(true);
  /** True only after the initial fetch succeeded — a failed load must not
   *  cache a draft (an empty one would shadow the server rows on revisits). */
  const [loaded, setLoaded] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [assetLabel, setAssetLabel] = useState('');
  const [woNumber, setWoNumber] = useState<string | null>(null);
  const [quantity, setQuantity] = useState('1');
  const [priority, setPriority] = useState('medium');
  const [notes, setNotes] = useState('');
  const [attached, setAttached] = useState<InstructionRow[]>([]);
  const [catalog, setCatalog] = useState<InstructionRow[]>([]);
  /** The created WO's id — a failed attach must not re-create it on retry.
   *  Draft-cached, so it survives the navigation away and back too. */
  const [createdId, setCreatedId] = useState<number | null>(null);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const [assets, wos, catalogRows, attachedRows] = await Promise.all([
          api.assets.getAll(),
          woId != null ? api.workOrders.getAll() : Promise.resolve([]),
          api.workInstructions.getAll(),
          woId != null ? api.workInstructions.getAll(woId) : Promise.resolve([]),
        ]);
        if (cancelled) return;
        const wo = woId != null ? (wos as any[]).find((o) => o.id === woId) : null;
        const resolvedAssetId = wo?.asset_id ?? (props.mode === 'new' ? props.assetId : null);
        const asset = (assets as any[]).find((a) => a.id === resolvedAssetId);
        setAssetLabel(
          asset
            ? `${asset.assetCode ?? `#${asset.id}`} — ${asset.name ?? ''}`
            : resolvedAssetId != null
              ? `Asset #${resolvedAssetId}`
              : '',
        );
        // A cached draft (a navigation peek away) wins over the server values;
        // woNumber/assetLabel always come fresh from the server.
        const draft = readDraft(draftKey);
        if (wo) setWoNumber(wo.work_order_number);
        setQuantity(draft?.quantity ?? (wo ? String(Number(wo.quantity) || 1) : '1'));
        setPriority(draft?.priority ?? wo?.priority ?? 'medium');
        setNotes(draft?.notes ?? wo?.notes ?? '');
        const rows = draft?.attached ?? (attachedRows as InstructionRow[]).map((r) => ({ ...r }));
        setAttached(rows);
        setCreatedId(draft?.createdId ?? null);
        const attachedIds = new Set(rows.map((r) => r.id));
        // Approved AND free: the backend refuses an instruction that already
        // belongs to a work order, so offering one would only fail on save.
        setCatalog(
          (catalogRows as InstructionRow[]).filter(
            (r) => r.status === 'approved' && r.work_order_id == null && !attachedIds.has(r.id),
          ),
        );
        setLoaded(true);
      } catch (e) {
        if (!cancelled) setError(msg(e));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  // Cache the editable state on every change so a navigation away (and back)
  // restores the form. loaded: a failed load caches nothing — an empty draft
  // would shadow the server rows on every later visit in this tab. !saving:
  // a submitted form is cleared, not cached.
  useEffect(() => {
    if (!loaded || saving) return;
    sessionStorage.setItem(
      draftKey,
      JSON.stringify({ ok: true, quantity, priority, notes, attached, createdId }),
    );
  }, [loaded, saving, draftKey, quantity, priority, notes, attached, createdId]);

  const addInstruction = (id: number) => {
    const row = catalog.find((c) => c.id === id);
    if (!row) return;
    setAttached((rows) => [...rows, { ...row, pending: true }]);
    setCatalog((rows) => rows.filter((c) => c.id !== id));
    setError(null);
  };

  /** The × on an attached row: a pending row goes straight back to the
   *  dropdown; a saved one detaches server-side first (edit mode). */
  const removeInstruction = async (row: InstructionRow) => {
    if (!row.pending) {
      try {
        await api.workOrders.detachInstruction(woId!, row.id);
      } catch (e) {
        setError(msg(e));
        return;
      }
    }
    setAttached((rows) => rows.filter((r) => r.id !== row.id));
    setCatalog((rows) => [...rows, row].sort((a, b) => a.id - b.id));
  };

  /** Leaves the form for the board, discarding the cached draft. */
  const exit = () => {
    sessionStorage.removeItem(draftKey);
    moduleNavigator.navigateTo('/work-orders');
  };

  const submit = async () => {
    const qty = Number(quantity);
    if (!Number.isInteger(qty) || qty <= 0) {
      setError('Quantity must be a positive whole number.');
      return;
    }
    setSaving(true);
    setError(null);
    try {
      let targetId = createdId;
      if (props.mode === 'new') {
        if (targetId == null) {
          const created = (await api.workOrders.create({
            asset_id: props.assetId,
            quantity: qty,
            priority,
            notes: notes.trim() || undefined,
          })) as { id: number };
          targetId = created.id;
          setCreatedId(created.id);
        }
      } else if (woId != null) {
        await api.workOrders.update(woId, {
          quantity: qty,
          priority,
          notes: notes.trim() || undefined,
        });
        targetId = woId;
      }
      // Attach every owed instruction one at a time: a mid-loop failure keeps
      // the work order (no duplicate on retry) and leaves the rest pending.
      const failed: number[] = [];
      for (const ins of attached.filter((i) => i.pending)) {
        try {
          await api.workOrders.attachInstruction(targetId!, ins.id);
          setAttached((rows) => rows.map((r) => (r.id === ins.id ? { ...r, pending: false } : r)));
        } catch {
          failed.push(ins.id);
        }
      }
      if (failed.length > 0) {
        setError(
          `Work order saved, but instruction(s) #${failed.join(', #')} failed to attach — retry, or finish on the work order's Edit page.`,
        );
        setSaving(false);
        return;
      }
      if (props.mode === 'new') {
        // The board remembers the selected asset — land on it after creating.
        localStorage.setItem('work-orders-asset', String(props.assetId));
      }
      exit();
    } catch (e) {
      setError(msg(e));
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div className="flex h-[calc(100vh-91px)] items-center justify-center">
        <div className="h-8 w-8 animate-spin rounded-full border-2 border-[#334155] border-t-violet-500" />
      </div>
    );
  }

  return (
    <div className="h-[calc(100vh-91px)] overflow-y-auto px-6 py-4">
      <div className="mx-auto max-w-3xl pb-6">
        <button type="button" onClick={exit} className={backButtonClass}>
          {backArrow}
          Back to Work Orders
        </button>

        <h2 className="mb-4 truncate text-xl font-semibold text-[#fafafa]">
          Work Orders
          <span className="text-violet-400">
            {' | '}
            {isEdit ? `Edit ${woNumber ?? `Work-Order #${woId}`}` : 'New Work-Order'}
          </span>
        </h2>

        {/* The board's gate, made visible (spec 2026-12-19): the backend
            refuses ToDo → In Progress until every attached instruction is
            approved. */}
        <div className="mb-4 rounded-lg border border-[#f59e0b]/30 bg-[rgba(245,158,11,0.05)] p-3 text-sm text-[#fbbf24]">
          Work-Order's Work Instructions need to be approved, before it can be moved to "In Progress"
        </div>

        {error && (
          <div className="mb-4 rounded-lg border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] p-3 text-sm text-[#f87171]">
            {error}
          </div>
        )}

        <div className="rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-4">
          <div className="grid gap-4 md:grid-cols-2">
            <div className="md:col-span-2">
              <label className={labelClass}>Asset</label>
              {/* Locked: a work order belongs to exactly one asset. */}
              <input
                type="text"
                disabled
                value={assetLabel}
                className={`${inputClass} cursor-not-allowed opacity-60`}
              />
            </div>
            <div>
              <label className={labelClass}>Quantity</label>
              <input
                type="number"
                min={1}
                step={1}
                value={quantity}
                onChange={(e) => setQuantity(e.target.value)}
                className={inputClass}
              />
            </div>
            <div>
              <label className={labelClass}>Priority</label>
              <select
                value={priority}
                onChange={(e) => setPriority(e.target.value)}
                className={inputClass}
              >
                <option value="low">Low</option>
                <option value="medium">Medium</option>
                <option value="high">High</option>
              </select>
            </div>
            <div className="md:col-span-2">
              <label className={labelClass}>Notes</label>
              <textarea
                rows={3}
                value={notes}
                onChange={(e) => setNotes(e.target.value)}
                className={inputClass}
              />
            </div>
          </div>
        </div>

        <div className="mt-4 rounded-lg border border-[#3f3f46] bg-[#1c1c1f] p-4">
          <div className="mb-2 flex items-baseline gap-2">
            <h3 className="text-sm font-semibold text-[#fafafa]">Work Instructions</h3>
            <span className="text-xs text-[#71717a]">
              {attached.length} attached — all must be approved before In Progress
            </span>
          </div>
          {attached.length === 0 ? (
            <div className="rounded-md border border-dashed border-[#3f3f46] p-3 text-center text-xs text-[#71717a]">
              No work instructions attached — this work order cannot move to In Progress yet.
            </div>
          ) : (
            <table className="w-full text-left text-sm">
              <thead>
                <tr className="text-xs uppercase tracking-wide text-[#71717a]">
                  <th className="px-2 py-1.5 font-medium">ID</th>
                  <th className="px-2 py-1.5 font-medium">Title</th>
                  <th className="px-2 py-1.5 font-medium">Version</th>
                  <th className="px-2 py-1.5 font-medium">Status</th>
                  <th className="px-2 py-1.5 font-medium" aria-label="Remove" />
                </tr>
              </thead>
              <tbody>
                {attached.map((ins) => (
                  <tr
                    key={ins.id}
                    onClick={() => moduleNavigator.navigateTo(`/work-instructions/${ins.id}`)}
                    className="cursor-pointer border-t border-[#27272a] text-[#e4e4e7] transition-colors hover:bg-[#27272a]"
                  >
                    <td className="px-2 py-2">#{ins.id}</td>
                    <td className="px-2 py-2">
                      {ins.title}
                      {ins.pending && (
                        <span className="ml-2 text-xs text-[#71717a]">(attaches on save)</span>
                      )}
                    </td>
                    <td className="px-2 py-2">{ins.version}</td>
                    <td className="px-2 py-2">
                      <LabelBubble label={ins.status} color={WI_STATUS_COLORS[ins.status]} />
                    </td>
                    <td className="px-2 py-2 text-right">
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          removeInstruction(ins);
                        }}
                        className="text-[#71717a] transition-colors hover:text-[#f87171]"
                        aria-label={`Remove instruction #${ins.id}`}
                        title="Remove"
                      >
                        ×
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          {/* Select-to-add: picking a row adds it immediately — the controlled
              value stays "" so every pick fires and the select self-resets. */}
          <select
            value=""
            onChange={(e) => {
              const id = Number(e.target.value);
              if (id > 0) addInstruction(id);
            }}
            className={`${inputClass} mt-3`}
          >
            <option value="">Add work instruction…</option>
            {catalog.map((c) => (
              <option key={c.id} value={String(c.id)}>
                {`#${c.id} — ${c.title}`}
              </option>
            ))}
          </select>
        </div>

        <div className="mt-4 flex items-center gap-3">
          <button
            type="button"
            onClick={submit}
            disabled={saving}
            className="rounded-md bg-violet-600 px-4 py-2 text-sm font-medium text-white transition-colors hover:bg-violet-500 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {saving ? 'Saving…' : isEdit ? 'Save Changes' : 'Create Work-Order'}
          </button>
          <button
            type="button"
            onClick={exit}
            disabled={saving}
            className="px-4 py-2 text-sm text-[#a1a1aa] transition-colors hover:text-[#fafafa] disabled:opacity-50"
          >
            Cancel
          </button>
        </div>
      </div>
    </div>
  );
};

export default WorkOrderForm;