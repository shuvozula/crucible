import React, { useEffect, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import LabelBubble from '../components/LabelBubble';
import { backButtonClass, backArrow } from './XBomItem';

/**
 * Create / Edit Work-Order page (spec 2026-12-19) — reached by the board's New
 * Work-Order button (`/work-orders/new/{assetId}`) or the card drawer's Edit
 * button (`/work-orders/edit/{woId}`). The asset is locked
 * (greyed): a work order belongs to exactly one asset. The Work Instructions
 * table attaches seeded-catalog entries by ID; draft rows carry an Approve
 * button (the backend stamps `approved_at` server-side). The amber banner
 * states the board's gate: the backend refuses ToDo → In Progress until every
 * attached instruction is approved or active.
 */

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';

const msg = (e: unknown): string => (e instanceof Error ? e.message : 'Something went wrong');

/** Instruction status bubbles — only draft blocks the gate, so it reads
 *  muted; approved/active read green. */
export const WI_STATUS_COLORS: Record<string, { text: string; bg: string }> = {
  draft: { text: '#a1a1aa', bg: 'rgba(161,161,170,0.15)' },
  approved: { text: '#4ade80', bg: 'rgba(74,222,128,0.15)' },
  active: { text: '#34d399', bg: 'rgba(52,211,153,0.15)' },
  obsolete: { text: '#f87171', bg: 'rgba(248,113,113,0.15)' },
};

interface InstructionRow {
  id: number;
  title: string;
  version: string;
  status: string;
  /** True while the attach POST is still owed — create mode, or an add made
   *  on the edit page. Flips false once the attach succeeds. */
  pending?: boolean;
}

type Props = { mode: 'new'; assetId: number } | { mode: 'edit'; woId: number };

const WorkOrderForm: React.FC<Props> = (props) => {
  const woId = props.mode === 'edit' ? props.woId : null;
  const isEdit = woId != null;
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [assetLabel, setAssetLabel] = useState('');
  const [woNumber, setWoNumber] = useState<string | null>(null);
  const [quantity, setQuantity] = useState('1');
  const [priority, setPriority] = useState('medium');
  const [notes, setNotes] = useState('');
  const [attached, setAttached] = useState<InstructionRow[]>([]);
  const [catalog, setCatalog] = useState<InstructionRow[]>([]);
  const [pick, setPick] = useState('');
  /** The created WO's id — a failed attach must not re-create it on retry. */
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
        if (wo) {
          setWoNumber(wo.work_order_number);
          setQuantity(String(Number(wo.quantity) || 1));
          setPriority(wo.priority ?? 'medium');
          setNotes(wo.notes ?? '');
        }
        const rows = (attachedRows as InstructionRow[]).map((r) => ({ ...r }));
        setAttached(rows);
        const attachedIds = new Set(rows.map((r) => r.id));
        setCatalog((catalogRows as InstructionRow[]).filter((r) => !attachedIds.has(r.id)));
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

  const addInstruction = () => {
    const id = Number(pick);
    if (!Number.isInteger(id) || id <= 0) {
      setError('Enter a work-instruction ID from the catalog.');
      return;
    }
    const row = catalog.find((c) => c.id === id);
    if (!row) {
      setError(`Work-instruction #${id} is not in the catalog (or is already attached).`);
      return;
    }
    setAttached((rows) => [...rows, { ...row, pending: true }]);
    setCatalog((rows) => rows.filter((c) => c.id !== id));
    setPick('');
    setError(null);
  };

  const approveInstruction = async (id: number) => {
    try {
      await api.workInstructions.update(id, { status: 'approved' });
      setAttached((rows) => rows.map((r) => (r.id === id ? { ...r, status: 'approved' } : r)));
    } catch (e) {
      setError(msg(e));
    }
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
      moduleNavigator.navigateTo('/work-orders');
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
        <button
          type="button"
          onClick={() => moduleNavigator.navigateTo('/work-orders')}
          className={backButtonClass}
        >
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
            approved or active. */}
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
              {attached.length} attached — all must be approved or active before In Progress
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
                  <th className="px-2 py-1.5" />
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
                      {ins.status === 'draft' && (
                        <button
                          type="button"
                          onClick={(e) => {
                            e.stopPropagation();
                            approveInstruction(ins.id);
                          }}
                          className="rounded-md border border-[#3f3f46] px-2 py-1 text-xs text-[#a1a1aa] transition-colors hover:border-violet-500 hover:text-violet-300"
                        >
                          Approve
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          {/* Add by ID (spec 2026-12-19): the datalist suggests the unattached
              catalog; the input accepts any instruction ID. */}
          <div className="mt-3 flex items-center gap-2">
            <input
              type="text"
              list="wi-catalog"
              value={pick}
              onChange={(e) => setPick(e.target.value)}
              placeholder="Work-instruction ID…"
              className={inputClass}
            />
            <datalist id="wi-catalog">
              {catalog.map((c) => (
                <option key={c.id} value={String(c.id)}>
                  {`#${c.id} — ${c.title}`}
                </option>
              ))}
            </datalist>
            <button
              type="button"
              onClick={addInstruction}
              className="shrink-0 rounded-md border border-[#3f3f46] px-3 py-2 text-sm text-[#a1a1aa] transition-colors hover:border-violet-500 hover:text-violet-300"
            >
              Add
            </button>
          </div>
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
            onClick={() => moduleNavigator.navigateTo('/work-orders')}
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