import React, { useState, useEffect } from 'react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import SearchSelect from '../components/SearchSelect';
import DataPage from './DataPage';
import { formatMoney, formatPrice } from '../utils/money';

interface XBomItemProps {
  bom: { id: number; name?: string; version: string; description?: string | null; status?: string; asset_id?: number | null; rolled_up_cost?: number | string | null; unpriced_count?: number | null; direct_cost?: number | string | null; direct_unpriced?: number | null };
  onBack: () => void;
}

// serde serialises BOMLevel's unit variants by variant name, not by the
// snake_case `string_value` the database uses.
const BOM_LEVEL_LABELS: Record<string, string> = {
  FinalProduct: 'Final Product',
  SubAssembly: 'Sub-Assembly',
  Part: 'Part',
};

// The write path parses bom_level with FromStr, which expects the DB spelling.
// A miss is swallowed and falls back to the column default, so posting the
// variant name would store 'part' whatever the user picked.
const BOM_LEVEL_DB: Record<string, string> = {
  FinalProduct: 'final_product',
  SubAssembly: 'sub_assembly',
  Part: 'part',
};

const itemColumns = [
  'sequence_number',
  'component',
  'quantity',
  'unit_price',
  'unit_of_measure',
  'bom_level',
  'reference_designator',
  'notes',
];

export const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
export const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';

// /boms/{id}/items/{key} -> key ('new' or an item id); else null (items list).
const parseItemKey = (): string | null => {
  const segs = window.location.pathname.split('/').filter(Boolean);
  const i = segs.indexOf('items');
  return i >= 0 && segs[i + 1] ? segs[i + 1] : null;
};

export const backButtonClass =
  'p-3 inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150';
export const backArrow = (
  <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
    <path d="M19 12H5M12 19l-7-7 7-7" />
  </svg>
);

/** Edit page for a single BOM item. `item === null` means create. */
const XBomItemForm: React.FC<{
  bomId: number;
  item: any | null;
  // Next free sequence number, used to prefill a brand-new item's Sequence field.
  defaultSequence?: number;
  onBack: () => void;
  onSaved: () => void;
}> = ({ bomId, item, defaultSequence, onBack, onSaved }) => {
  const [assets, setAssets] = useState<any[]>([]);
  const [uoms, setUoms] = useState<any[]>([]);
  const [designators, setDesignators] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [formErrors, setFormErrors] = useState<string | null>(null);
  const [form, setForm] = useState({
    componentAssetId: (item?.component_asset_id ?? undefined) as number | undefined,
    quantity: Number(item?.quantity ?? 1),
    unitOfMeasureId: (item?.unit_of_measure_id ?? undefined) as number | undefined,
    bomLevel: item?.bom_level ?? 'Part',
    sequenceNumber: (item?.sequence_number ?? defaultSequence) as number | undefined,
    notes: item?.notes ?? '',
    referenceDesignatorId: (item?.reference_designator_id ?? undefined) as number | undefined,
  });

  useEffect(() => {
    Promise.all([
      api.assets.getAll().catch(() => []),
      api.unitOfMeasures.getAll().catch(() => []),
      api.referenceDesignators.getAll().catch(() => []),
    ])
      .then(([assets, uoms, designators]) => {
        setAssets(Array.isArray(assets) ? assets : []);
        setUoms(Array.isArray(uoms) ? uoms : []);
        setDesignators(Array.isArray(designators) ? designators : []);
        setLoading(false);
      })
      .catch(() => setLoading(false));
  }, []);

  // Label shown above the picker. Falls back to the id until the asset list
  // lands, so an item being edited never looks unselected.
  const selectedAsset = assets.find((a) => a.id === form.componentAssetId);
  const selectedAssetLabel = form.componentAssetId == null
    ? null
    : selectedAsset
      ? `${selectedAsset.assetCode} — ${selectedAsset.name}`
      : `Asset #${form.componentAssetId}`;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormErrors(null);
    setSaving(true);
    const payload: Record<string, unknown> = {
      xbom_id: bomId,
      component_asset_id: form.componentAssetId,
      quantity: form.quantity,
      unit_of_measure_id: form.unitOfMeasureId,
      bom_level: BOM_LEVEL_DB[form.bomLevel] ?? form.bomLevel,
      sequence_number: form.sequenceNumber,
      notes: form.notes,
      reference_designator_id: form.referenceDesignatorId,
    };

    try {
      if (item) {
        await api.xbomItems.update(item.id, payload);
      } else {
        await api.xbomItems.create(payload);
      }
      onSaved();
    } catch (err: unknown) {
      setFormErrors(err instanceof Error ? err.message : 'Failed to save item');
      setSaving(false);
    }
  };

  if (loading) {
    return (
      <div className="flex justify-center py-12">
        <div className="w-8 h-8 border-2 border-[#334155] border-t-violet-500 rounded-full animate-spin" />
      </div>
    );
  }

  return (
    <div className="p-6">
      <div className="flex items-center gap-4 mb-4">
        <button onClick={onBack} className={backButtonClass}>
          {backArrow}
          Back to BOM
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">
          {item ? 'Edit BOM Item' : 'New BOM Item'}
        </h2>
      </div>

      {formErrors && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {formErrors}
        </div>
      )}

      <form onSubmit={handleSubmit} className="max-w-3xl">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <label className={labelClass}>Component Asset</label>
            <SearchSelect
              selectedLabel={selectedAssetLabel}
              onClear={() => setForm((p) => ({ ...p, componentAssetId: undefined }))}
              fetchQuery={(q) => api.assets.getAll(q).then((data) =>
                (Array.isArray(data) ? data : []).slice(0, 20).map((a: any) => ({
                  id: a.id as number,
                  label: `${a.assetCode} — ${a.name}`,
                })),
              )}
              onSelect={(o) => setForm((p) => ({ ...p, componentAssetId: o.id }))}
              // shortcut: the wizard isn't routable, so this lands on the Assets
              // list — add a ?new=1 route there when Assets gains query routing.
              onCreate={() => moduleNavigator.navigateTo('/asset')}
              createLabel="Create Asset"
              placeholder="Search assets…"
            />
          </div>

          <div>
            <label className={labelClass}>Quantity</label>
            <input
              type="number"
              step="1"
              min="1"
              value={form.quantity}
              onChange={(e) => setForm((p) => ({ ...p, quantity: Number(e.target.value) }))}
              className={inputClass}
              required
            />
          </div>

          <div>
            <label className={labelClass}>Unit of Measure</label>
            <select
              value={form.unitOfMeasureId ?? ''}
              onChange={(e) => setForm((p) => ({ ...p, unitOfMeasureId: e.target.value ? Number(e.target.value) : undefined }))}
              className={inputClass}
            >
              <option value="">— None —</option>
              {uoms.map((u) => (
                <option key={u.id} value={u.id}>{u.code} — {u.name}</option>
              ))}
            </select>
          </div>

          <div>
            <label className={labelClass}>BOM Level</label>
            <select
              value={form.bomLevel}
              onChange={(e) => setForm((p) => ({ ...p, bomLevel: e.target.value }))}
              className={inputClass}
            >
              {Object.entries(BOM_LEVEL_LABELS).map(([key, label]) => (
                <option key={key} value={key}>{label}</option>
              ))}
            </select>
          </div>

          <div>
            <label className={labelClass}>Reference Designator</label>
            <select
              value={form.referenceDesignatorId ?? ''}
              onChange={(e) => setForm((p) => ({ ...p, referenceDesignatorId: e.target.value ? Number(e.target.value) : undefined }))}
              className={inputClass}
            >
              <option value="">— None —</option>
              {designators.map((d) => (
                <option key={d.id} value={d.id}>{d.designator_code} ({d.category})</option>
              ))}
            </select>
          </div>

          <div>
            <label className={labelClass}>Sequence Number</label>
            <input
              type="number"
              value={form.sequenceNumber ?? ''}
              onChange={(e) => setForm((p) => ({ ...p, sequenceNumber: e.target.value ? Number(e.target.value) : undefined }))}
              className={inputClass}
            />
          </div>

          {/* Display-only: the chosen asset's unit cost — never submitted. */}
          {form.componentAssetId != null && (
            <div>
              <label className={labelClass}>Unit Cost</label>
              <input
                type="text"
                readOnly
                value={formatPrice(selectedAsset?.unitCost)}
                className={`${inputClass} opacity-60 cursor-default`}
              />
            </div>
          )}

          <div className="md:col-span-2">
            <label className={labelClass}>Notes</label>
            <input
              type="text"
              value={form.notes}
              onChange={(e) => setForm((p) => ({ ...p, notes: e.target.value }))}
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
            {saving ? 'Saving…' : item ? 'Update Item' : 'Create Item'}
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

const XBomItem: React.FC<XBomItemProps> = ({ bom, onBack }) => {
  const [items, setItems] = useState<any[]>([]);
  const [assets, setAssets] = useState<any[]>([]);
  const [uoms, setUoms] = useState<any[]>([]);
  const [designators, setDesignators] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [statuses, setStatuses] = useState<Array<{ key: string; label: string }>>([]);
  const [bomForm, setBomForm] = useState({
    name: bom.name ?? '',
    version: bom.version,
    description: bom.description ?? '',
    // The list endpoint serialises the enum by variant name ("Active"); the
    // dropdown keys are the DB spelling ("active").
    status: (bom.status ?? '').toLowerCase(),
    // The asset this BOM belongs to. An asset owns at most one BOM, so this is
    // a single slot rather than a list.
    assetId: bom.asset_id ?? null,
  });
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const [bomErrors, setBomErrors] = useState<string | null>(null);

  // Resolved from the asset list `load()` already fetches; falls back to the id
  // until that lands.
  const subjectAsset = assets.find((a: any) => a.id === bomForm.assetId);
  const subjectAssetLabel = bomForm.assetId == null
    ? null
    : subjectAsset ? `${subjectAsset.assetCode} — ${subjectAsset.name}` : `Asset #${bomForm.assetId}`;

  // Item editor route key ('new' or an item id) from the URL; null = items list.
  const [itemKey, setItemKey] = useState<string | null>(parseItemKey());

  useEffect(() => {
    const sync = () => setItemKey(parseItemKey());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // Deep-linking /items/{id} before the items list has loaded: fetch just that
  // item. Cached per route key; item null = not found (or belongs to another BOM).
  const [deepLink, setDeepLink] = useState<{ key: string; item: any | null } | null>(null);
  const numericItemKey = itemKey != null && /^\d+$/.test(itemKey) ? Number(itemKey) : null;

  useEffect(() => {
    if (numericItemKey == null || items.some((i) => i.id === numericItemKey) || deepLink?.key === itemKey) return;
    let cancelled = false;
    api.xbomItems
      .getById(numericItemKey)
      .then((item) => {
        if (!cancelled) setDeepLink({ key: itemKey!, item: (item?.xbom_id ?? item?.xbomId) === bom.id ? item : null });
      })
      .catch(() => { if (!cancelled) setDeepLink({ key: itemKey!, item: null }); });
    return () => { cancelled = true; };
  }, [itemKey, numericItemKey, items, deepLink, bom.id]);

  const resolvedItem =
    numericItemKey == null
      ? null
      : items.find((i) => i.id === numericItemKey) ?? (deepLink?.key === itemKey ? deepLink.item : null);

  const itemForm: { item: any | null } | null =
    itemKey == null ? null : { item: itemKey === 'new' ? null : resolvedItem };

  const { confirm: showConfirm } = useDialog();

  const load = () => {
    // shortcut: fetches the whole items table and filters client-side; add
    // GET /api/xboms/{id}/items (the Related<xbom_items> impl already exists on
    // the model) once this table outgrows a page.
    Promise.all([
      api.xbomItems.getAll().catch(() => []),
      api.assets.getAll().catch(() => []),
      api.unitOfMeasures.getAll().catch(() => []),
      api.referenceDesignators.getAll().catch(() => []),
    ])
      .then(([allItems, assets, uoms, designators]) => {
        setError(null);
        setItems(
          (Array.isArray(allItems) ? allItems : []).filter(
            (i: any) => (i.xbom_id ?? i.xbomId) === bom.id,
          ),
        );
        setAssets(Array.isArray(assets) ? assets : []);
        setUoms(Array.isArray(uoms) ? uoms : []);
        setDesignators(Array.isArray(designators) ? designators : []);
        setLoading(false);
      })
      .catch((err) => {
        setError(err.message);
        setLoading(false);
      });
  };

  useEffect(load, [bom.id]);

  useEffect(() => {
    api.xboms.getStatuses().then(setStatuses).catch(() => {
      /* Dropdown stays empty rather than blocking the page. */
    });
  }, []);

  const handleUpdateBom = async (e: React.FormEvent) => {
    e.preventDefault();
    setBomErrors(null);
    setSaving(true);
    try {
      await api.xboms.update(bom.id, {
        name: bomForm.name,
        version: bomForm.version,
        description: bomForm.description,
        // FromStr only accepts the DB spelling.
        status: bomForm.status,
        // Always sent: the backend reads an explicit `null` as "detach", and
        // exempts this BOM from its own ownership check.
        asset_id: bomForm.assetId,
      });
      setSaved(true);
      setTimeout(onBack, 1200);
    } catch (err: unknown) {
      setBomErrors(err instanceof Error ? err.message : 'Failed to update BOM');
      setSaving(false);
    }
  };

  const handleDelete = async (id: number) => {
    try {
      await showConfirm({
        title: 'Delete BOM Item',
        message: 'Are you sure you want to delete this BOM item?',
        infoMessage: 'This action cannot be undone.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
    } catch {
      return; // User cancelled
    }
    try {
      await api.xbomItems.delete(id);
      load();
    } catch (err: unknown) {
      // Real API failures must surface instead of looking like a silent cancel.
      setError(err instanceof Error ? err.message : 'Failed to delete BOM item');
    }
  };

  const renderCell = (col: string, item: any) => {
    switch (col) {
      case 'component': {
        const asset = assets.find((a) => a.id === item.component_asset_id);
        return <span>{asset ? `${asset.assetCode} — ${asset.name}` : '—'}</span>;
      }
      // Derived, not stored: the component asset's own unit cost; formatPrice
      // answers "?" when the asset is missing or unpriced.
      case 'unit_price': {
        const asset = assets.find((a) => a.id === item.component_asset_id);
        return <span>{formatPrice(asset?.unitCost)}</span>;
      }
      case 'unit_of_measure': {
        const uom = uoms.find((u) => u.id === item.unit_of_measure_id);
        return <span>{uom?.code ?? '—'}</span>;
      }
      case 'bom_level':
        return <span>{BOM_LEVEL_LABELS[item.bom_level] ?? item.bom_level ?? '—'}</span>;
      case 'reference_designator': {
        const rd = designators.find((d) => d.id === item.reference_designator_id);
        return <span>{rd?.designator_code ?? '—'}</span>;
      }
      default:
        return <span>{String(item[col] ?? '—')}</span>;
    }
  };

  // Item deep-link still resolving: show a spinner instead of flashing the create form.
  if (numericItemKey != null && resolvedItem == null && deepLink?.key !== itemKey) {
    return (
      <div className="flex justify-center py-12">
        <div className="w-8 h-8 border-2 border-[#334155] border-t-violet-500 rounded-full animate-spin" />
      </div>
    );
  }

  if (itemForm) {
    return (
      <XBomItemForm
        bomId={bom.id}
        item={itemForm.item}
        // Next free sequence number for a brand-new item (max existing + 1).
        defaultSequence={items.reduce((m, i) => Math.max(m, i.sequence_number ?? 0), 0) + 1}
        onBack={() => moduleNavigator.navigateTo(`/boms/${bom.id}`)}
        onSaved={() => { moduleNavigator.navigateTo(`/boms/${bom.id}`); load(); }}
      />
    );
  }

  return (
    <div className="p-6">
      <div className="flex items-center gap-4 mb-4">
        <button onClick={onBack} className={backButtonClass}>
          {backArrow}
          Back to BOMs
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">Edit BOM {bom.version}</h2>
      </div>

      {saved && (
        <div className="p-4 border-l-2 border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#34d399] rounded-lg text-sm mb-4">
          ✓ BOM updated successfully!
        </div>
      )}

      {bomErrors && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {bomErrors}
        </div>
      )}

      {error && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {error}
        </div>
      )}

      {/* First row: BOM fields left, status panel right — the same split as Edit-Asset. */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 lg:items-start">
        <form id="xbom-fields" onSubmit={handleUpdateBom} className="min-w-0">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div className="md:col-span-2">
              <label className={labelClass}>Subject Asset</label>
              <SearchSelect
                selectedLabel={subjectAssetLabel}
                onClear={() => setBomForm((p) => ({ ...p, assetId: null }))}
                // One BOM per asset: only assets no BOM has claimed are offered.
                // Clearing detaches this one and frees its asset back to the pool.
                fetchQuery={(q) => api.assets.getAvailable(q).then((data) =>
                  (Array.isArray(data) ? data : []).slice(0, 20).map((a: any) => ({
                    id: a.id as number,
                    label: `${a.assetCode} — ${a.name}`,
                  })),
                )}
                onSelect={(o) => setBomForm((p) => ({ ...p, assetId: o.id }))}
                placeholder={subjectAssetLabel ? 'Move to another unclaimed asset…' : 'Search unclaimed assets…'}
              />
            </div>

            <div className="md:col-span-2">
              <label className={labelClass}>Name *</label>
              <input
                type="text"
                value={bomForm.name}
                onChange={(e) => setBomForm((p) => ({ ...p, name: e.target.value }))}
                className={inputClass}
                required
              />
            </div>

            <div>
              <label className={labelClass}>Version</label>
              <input
                type="text"
                value={bomForm.version}
                onChange={(e) => setBomForm((p) => ({ ...p, version: e.target.value }))}
                className={inputClass}
                required
              />
            </div>

            <div>
              <label className={labelClass}>Status</label>
              <select
                value={bomForm.status}
                onChange={(e) => setBomForm((p) => ({ ...p, status: e.target.value }))}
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
                value={bomForm.description}
                onChange={(e) => setBomForm((p) => ({ ...p, description: e.target.value }))}
                className={inputClass}
              />
            </div>
          </div>
        </form>

        {/* Status panel — the direct items cost for now; more status content lands here later. */}
        <aside className="w-full min-w-0 rounded-lg border border-[#27272a] bg-[#1c1c1f] p-5">
          <h3 className="text-sm font-semibold text-[#e4e4e7]">Status</h3>
          <div className="text-[10px] uppercase text-[#71717a] mt-4">Items Cost</div>
          <div className="text-3xl font-semibold text-[#34d399] mt-1">
            {formatMoney(bom.direct_cost, bom.direct_unpriced)}
          </div>
          {(bom.direct_unpriced ?? 0) > 0 && (
            <p className="text-xs text-[#a1a1aa] mt-2">
              {bom.direct_unpriced} unpriced — the real cost can only grow
            </p>
          )}
        </aside>
      </div>

      {/* Items panel */}
      <div className="mt-6 border border-[#27272a] rounded-lg overflow-hidden">
        <DataPage
          title="BOM Items"
          loading={loading}
          error={null}
          emptyMessage={`No items found for BOM ${bom.version}.`}
          columns={itemColumns}
          columnLabels={{ sequence_number: '' }}
          items={items}
          renderCell={renderCell}
          addButtonLabel="New Item"
          onAddClick={() => moduleNavigator.navigateTo(`/boms/${bom.id}/items/new`)}
          onRowClick={(item) => moduleNavigator.navigateTo(`/boms/${bom.id}/items/${item.id}`)}
          // Delete-only action column, same shape as Assets: row click owns edit.
          onRowAction={(item) => (
            <button
              className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500"
              onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDelete(item.id); }}
              title="Delete"
            >
              <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M3 6h18" /><path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" /><path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" /></svg>
            </button>
          )}
        />
      </div>

      {/* `form=` because the button must sit below the items panel, outside the
          fields' own <form> — and DataPage's Add button would otherwise submit it. */}
      <button
        type="submit"
        form="xbom-fields"
        disabled={saving}
        className="mt-4 inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50"
      >
        {saving ? 'Updating…' : 'Update BOM'}
      </button>
    </div>
  );
};

export default XBomItem;