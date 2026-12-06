import React, { useState, useEffect } from 'react';
import { api, moduleNavigator } from '../services/api';
import DataPage from './DataPage';
import XBomItem, { inputClass, labelClass, backButtonClass, backArrow } from './XBomItem';
import { formatAuditTimestamp } from '../utils/relativeTime';
import { useDialog } from '../components/dialog';

interface XbomRow {
  id: number;
  version: string;
  description: string | null;
  status: string;
  created_at?: string;
  updated_at?: string;
}

const columns = ['version', 'description', 'status'];

// /boms/{id}[/...] -> id; /boms/new -> 'new' (create form); anything else -> null (the list).
const parseBomRoute = (): number | 'new' | null => {
  const segs = window.location.pathname.split('/').filter(Boolean);
  if (segs[0] !== 'boms' || !segs[1]) return null;
  if (segs[1] === 'new') return 'new';
  return /^\d+$/.test(segs[1]) ? Number(segs[1]) : null;
};

/** Create page for a new BOM (/boms/new).
 *  Accepts an optional `?asset_id=` query param: when present (the Add Asset
 *  wizard hands off here after creating a Make asset), the new BOM is linked
 *  to that asset and a banner explains why.
 */
const XBomCreateForm: React.FC<{ onBack: () => void; onCreated: () => void }> = ({ onBack, onCreated }) => {
  const [statuses, setStatuses] = useState<Array<{ key: string; label: string }>>([]);
  const [form, setForm] = useState({ version: '', description: '', status: 'draft' });
  const [saving, setSaving] = useState(false);
  const [formErrors, setFormErrors] = useState<string | null>(null);
  // Asset this BOM will be linked to (set by the Add Asset wizard hand-off).
  const linkedAssetId = React.useMemo(() => {
    const raw = new URLSearchParams(window.location.search).get('asset_id');
    const id = raw ? Number(raw) : NaN;
    return Number.isInteger(id) && id > 0 ? id : null;
  }, []);

  useEffect(() => {
    api.xboms.getStatuses().then(setStatuses).catch(() => {
      /* Dropdown stays empty rather than blocking the page. */
    });
  }, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormErrors(null);
    setSaving(true);
    try {
      await api.xboms.create(linkedAssetId ? { ...form, asset_id: linkedAssetId } : form);
      onCreated();
    } catch (err: unknown) {
      setFormErrors(err instanceof Error ? err.message : 'Failed to create BOM');
      setSaving(false);
    }
  };

  return (
    <div className="p-6">
      <div className="flex items-center gap-4 mb-4">
        <button onClick={onBack} className={backButtonClass}>
          {backArrow}
          Back to BOMs
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">New BOM</h2>
      </div>

      {linkedAssetId !== null && (
        <div className="p-4 border-l-2 border-violet-500 bg-violet-500/5 text-[#a1a1aa] rounded-lg text-sm mb-4">
          This BOM will be linked to asset #{linkedAssetId}, created via the Add Asset wizard.
        </div>
      )}

      {formErrors && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {formErrors}
        </div>
      )}

      <form onSubmit={handleSubmit} className="max-w-3xl">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <label className={labelClass}>Version</label>
            <input
              type="text"
              value={form.version}
              onChange={(e) => setForm((p) => ({ ...p, version: e.target.value }))}
              className={inputClass}
              required
            />
          </div>

          <div>
            <label className={labelClass}>Status</label>
            <select
              value={form.status}
              onChange={(e) => setForm((p) => ({ ...p, status: e.target.value }))}
              className={inputClass}
            >
              {statuses.map((s) => (
                <option key={s.key} value={s.key}>{s.label}</option>
              ))}
            </select>
          </div>

          <div className="md:col-span-2">
            <label className={labelClass}>Description</label>
            <input
              type="text"
              value={form.description}
              onChange={(e) => setForm((p) => ({ ...p, description: e.target.value }))}
              className={inputClass}
            />
          </div>
        </div>

        <div className="flex items-center gap-3 mt-4">
          <button
            type="submit"
            disabled={saving}
            className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50"
          >
            {saving ? 'Creating…' : 'Create BOM'}
          </button>
          <button
            type="button"
            onClick={onBack}
            className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150"
          >
            Cancel
          </button>
        </div>
      </form>
    </div>
  );
};

const BOMManagement: React.FC = () => {
  const [items, setItems] = useState<XbomRow[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  // Route state from the URL: a BOM id, 'new' (create form), or null (the list).
  const [bomRoute, setBomRoute] = useState<number | 'new' | null>(parseBomRoute());
  const [fetchedBom, setFetchedBom] = useState<XbomRow | null>(null);
  const { confirm: showConfirm } = useDialog();

  useEffect(() => {
    api.xboms.getAll()
      .then((data) => { setError(null); setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, [refreshKey]);

  // Keep the route state in sync with the URL (back/forward + sidebar nav).
  useEffect(() => {
    const sync = () => setBomRoute(parseBomRoute());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // Deep-link to /boms/{id} before the list has loaded: fetch just that BOM.
  useEffect(() => {
    if (typeof bomRoute === 'number' && !items.some((i) => i.id === bomRoute)) {
      api.xboms.getById(bomRoute).then(setFetchedBom).catch(() => setFetchedBom(null));
    }
  }, [bomRoute, items]);

  const selectedBom: XbomRow | null =
    typeof bomRoute !== 'number'
      ? null
      : items.find((i) => i.id === bomRoute) ?? (fetchedBom?.id === bomRoute ? fetchedBom : null);

  const handleDelete = async (id: number) => {
    try {
      await showConfirm({
        title: 'Delete BOM',
        message: 'Are you sure you want to delete this BOM?',
        infoMessage: 'This action cannot be undone.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
    } catch {
      return; // User cancelled
    }
    try {
      await api.xboms.delete(id);
      setRefreshKey(k => k + 1);
    } catch (err: unknown) {
      // Real API failures (e.g. an FK violation while the BOM still has items)
      // must surface instead of looking like a silent cancel.
      setError(err instanceof Error ? err.message : 'Failed to delete BOM');
    }
  };

  if (bomRoute === 'new') {
    return (
      <XBomCreateForm
        onBack={() => moduleNavigator.navigateTo('/boms')}
        onCreated={() => { setRefreshKey(k => k + 1); moduleNavigator.navigateTo('/boms'); }}
      />
    );
  }

  if (selectedBom) {
    return <XBomItem bom={selectedBom} onBack={() => moduleNavigator.navigateTo('/boms')} />;
  }

  return (
    <DataPage
      title="BOMs"
      addButtonLabel="New BOM"
      onAddClick={() => moduleNavigator.navigateTo('/boms/new')}
      loading={loading}
      error={error}
      emptyMessage="No BOMs found."
      columns={columns}
      items={items}
      onRowClick={(item) => moduleNavigator.navigateTo(`/boms/${(item as XbomRow).id}`)}
      // Delete-only action column, same shape as Assets: row click owns edit.
      onRowAction={(item) => (
        <button
          className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500"
          onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDelete((item as XbomRow).id); }}
          title="Delete"
        >
          <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M3 6h18" /><path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" /><path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" /></svg>
        </button>
      )}
      // Without this DataPage renders nothing: cellRenderer falls through to
      // `undefined` unless a consumer opts in via the __delegate sentinel.
      renderCell={() => ({ __delegate: true })}
      extraColumns={{
        audit: (item) => (
          <span>{formatAuditTimestamp(item.created_at, item.updated_at) ?? '—'}</span>
        ),
      }}
    />
  );
};

export default BOMManagement;