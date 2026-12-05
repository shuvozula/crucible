import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import { useDialog } from '../components/dialog';
import DataPage from './DataPage';
import { CATEGORY_MAP } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';
import { ASSET_CATEGORIES, ASSET_STATUSES, statusesForCategory, PROCUREMENT_TYPES } from '../constants/assetOptions';

import { AssetFull } from '../types';

const Assets: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [editingAsset, setEditingAsset] = useState<AssetFull | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  useEffect(() => {
    api.assets.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  // Re-fetch when returning from the create or edit form
  useEffect(() => {
    if (refreshKey > 0) {
      api.assets.getAll()
        .then((data) => { setItems(Array.isArray(data) ? data : []); })
        .catch(() => {});
    }
  }, [refreshKey]);

  const columns = ['assetCode', 'category', 'name', 'procurementType', 'status'];

  const handleBack = () => {
    setShowCreate(false);
    setEditingAsset(null);
    setRefreshKey(k => k + 1);
    setErrorMessage(null);
  };

  const handleRowClick = (item: Record<string, unknown>) => {
    setErrorMessage(null);
    const assetId = (item as any).id as number | undefined;
    if (!assetId) { setErrorMessage('Row missing id'); return; }
    api.assets.getById(assetId)
      .then((data) => { setEditingAsset(data as AssetFull); })
      .catch((err) => { setErrorMessage(`Failed to load asset: ${err.message}`); });
  };

  // eslint-disable-next-line @typescript-eslint/no-unused-vars
  const { confirm: showConfirm } = useDialog();

  const handleDelete = async (id: number) => {
    try {
      await showConfirm({
        title: 'Delete Asset',
        message: 'Are you sure you want to delete this asset?',
        infoMessage: 'This action cannot be undone.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.assets.delete(id);
      setRefreshKey(k => k + 1);
    } catch {
      /* User cancelled — do nothing */
    }
  };

  if (showCreate) {
    return <AssetForm mode="create" onBack={handleBack} />;
  }

  if (editingAsset) {
    return <AssetForm mode="edit" asset={editingAsset} onBack={handleBack} />;
  }

  const renderAssetCell = (col: string, item: Record<string, unknown>) => {
    const value = item[col];
    if (col === 'id' || col === 'statusKey') return null;
    // Audit column: shows "Created X ago" or "Updated X ago" based on the most recent timestamp
    if (col === 'audit') {
      const createdRaw = (item as any).created_at ?? (item as any).createdAt;
      const updatedRaw = (item as any).updated_at ?? (item as any).updatedAt;

      const parseDate = (raw: unknown): Date | null => {
        if (!raw) return null;
        const utcString = (typeof raw === 'string' && !/Z|[+-]\d{2}:\d{2}$/.test(raw))
          ? (raw as string).replace(' ', 'T') + 'Z'
          : (raw as string);
        const date = new Date(utcString);
        return !isNaN(date.getTime()) ? date : null;
      };

      const createDt = parseDate(createdRaw);
      const updateDt = parseDate(updatedRaw);

      if (!createDt && !updateDt) {
        return { __delegate: true, col, item };
      }

      const formatRelative = (date: Date) => {
        const diffSec = Math.floor((Date.now() - date.getTime()) / 1000);
        if (diffSec < 0) return 'just now';
        if (diffSec < 60) return `${diffSec}s ago`;
        const diffMin = Math.floor(diffSec / 60);
        if (diffMin < 60) return `${diffMin}m ago`;
        const diffHr = Math.floor(diffMin / 60);
        if (diffHr < 24) return `${diffHr}h ago`;
        const diffDay = Math.floor(diffHr / 24);
        if (diffDay < 365) return `${diffDay}d ago`;
        return `${Math.floor(diffDay / 365)}y ago`;
      };

      const latest = (createDt && updateDt) ? (createDt >= updateDt ? createDt : updateDt)
        : (createDt || updateDt)!;
      const label = (createDt && updateDt && createDt >= updateDt) ? 'Created' : 'Updated';
      return <span>{label} {formatRelative(latest)}</span>;
    }
    const strVal = String(value ?? '—');
    // Category column: per-category colors from CATEGORY_MAP, use the human-readable label
    if (col === 'category' || col === 'Category') {
      const catKey = strVal.toLowerCase().replace(/[\s_-]+/g, '_');
      const cat = CATEGORY_MAP[catKey];
      if (cat) {
        return (
          <span style={{ color: cat.text }}>{cat.label}</span>
        );
      }
      return <span>{strVal}</span>;
    }
    if (col === 'status' || col === 'Status') {
      const statusKey = (item as any).statusKey;
      const color = statusKey ? STATUS_COLORS[statusKey as keyof typeof STATUS_COLORS] : null;
      const label = ASSET_STATUSES.find(s => s.key === statusKey)?.label ?? strVal;
      if (color) {
        return (
          <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold" style={{ color: color.text, backgroundColor: color.bg }}>
            {label}
          </span>
        );
      }
      return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#60a5fa] bg-[rgba(59,130,246,0.15)]">{label}</span>;
    }
    // Procurement-type: look up the label from PROCUREMENT_TYPES
    if (col === 'procurementType') {
      const ptKey = (item as any).procurementType ?? '';
      const ptLabel = PROCUREMENT_TYPES.find(pt => pt.key === ptKey)?.label ?? strVal;
      return <span>{ptLabel}</span>;
    }
    // Sentinel: DataPage detects this and delegates to defaultRenderCell
    return { __delegate: true, col, item };
  };

  return (
    <DataPage
      title="Assets"
      addButtonLabel="New Asset"
      onAddClick={() => setShowCreate(true)}
      onRowClick={handleRowClick}
      loading={loading}
      error={error}
      emptyMessage="No assets found. Click 'New Asset' to add one."
      columns={columns}
      items={items}
      renderCell={renderAssetCell}
      extraColumns={{ audit: (item) => renderAssetCell('audit', item) as React.ReactNode }}
      feedbackMessage={errorMessage}
      onRowAction={(item) => {
        const id = (item as any).id as number | undefined;
        if (!id) return null;
        return (
          <button
            onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDelete(id); }}
            className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500"
          >
            <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M3 6h18" />
              <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
              <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
            </svg>
          </button>
        );
      }}
    />
  );
};

interface AssetFormFields {
  assetCode: string;
  name: string;
  category: string;
  status: string;
  description: string;
  uomId: number;
  procurementType: string;
  weight: string;
  dimensions: string;
}

interface AssetFormProps {
  mode: 'create' | 'edit';
  asset?: AssetFull;
  onBack: () => void;
}

const AssetForm: React.FC<AssetFormProps> = ({ mode, asset, onBack }) => {
  const [categories, setCategories] = useState<Array<{ key: string; label: string }>>(ASSET_CATEGORIES);
  const [statuses, setStatuses] = useState<Array<{ key: string; label: string }>>([]);
  const [uoms, setUoms] = useState<Array<{ id: number; code: string; name: string }>>([]);
  const [procurementTypes, setProcurementTypes] = useState<Array<{ key: string; label: string }>>(PROCUREMENT_TYPES);

  // Fetch available UOMs for the dropdown
  useEffect(() => {
    api.unitOfMeasures.getAll().then((data) => {
      setUoms(data.map((u: any) => ({ id: u.id, code: u.code, name: u.name })));
    }).catch(() => {});
  }, []);

  // Fetch available procurement types for the dropdown
  useEffect(() => {
    api.assets.getProcurementTypes().then((data) => {
      setProcurementTypes(data);
    }).catch(() => {});
  }, []);
  const isFormPopulating = React.useRef(false);
  const [form, setForm] = useState<AssetFormFields>({
    assetCode: '',
    name: '',
    category: '',
    status: '',
    description: '',
    uomId: 1,
    procurementType: '',
    weight: '',
    dimensions: '',
  });
  const [submitting, setSubmitting] = useState(false);
  const [success, setSuccess] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Categories are pre-populated from constants; only fetch statuses if API succeeds.

  // Initialize form from existing asset in edit mode
  useEffect(() => {
    if (mode === 'edit' && asset) {
      // API returns category/status/statusKey in camelCase
      isFormPopulating.current = true;
      const cat = (asset as any).category ?? '';
      setForm({
        assetCode: asset.assetCode,
        name: asset.name,
        category: cat,
        status: asset.statusKey ?? '',
        description: asset.description ?? '',
        uomId: (asset as any).unitOfMeasureId ?? 1,
        procurementType: ((asset as any).procurementType ?? '').toLowerCase(),
        weight: asset.weight != null ? String(asset.weight) : '',
        dimensions: asset.dimensions ?? '',
      });
      isFormPopulating.current = false;
      // Use hardcoded statuses filtered by category (matches backend behavior).
      if (cat) {
        setStatuses(statusesForCategory(cat));
      }
    }
  }, [mode, asset]);

  const handleCategoryChange = (category: string) => {
    setForm((prev) => ({ ...prev, category, status: '' })); // clear status when category changes
    if (!isFormPopulating.current) {
      const newStatuses = category ? statusesForCategory(category) : [];
      setStatuses(newStatuses);
      // Pre-select the first status so "Add Asset" never defaults to DesignDraft
      if (newStatuses.length > 0) {
        setForm((prev) => ({ ...prev, status: newStatuses[0].key }));
      }
    }
  };

  const handleChange = (field: keyof AssetFormFields, value: string) => {
    setForm((prev) => ({ ...prev, [field]: value }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);

    try {
      const payload: Record<string, unknown> = {
        asset_code: form.assetCode.trim(),
        name: form.name.trim(),
        category: form.category,
        status: form.status,
      };

      if (form.status) payload.status = form.status;
      if (form.description.trim()) payload.description = form.description.trim();
      if (form.uomId) payload.unitOfMeasureId = form.uomId;
      if (form.procurementType) payload.procurementType = form.procurementType;
      if (form.weight.trim()) payload.weight = form.weight.trim();
      if (form.dimensions.trim()) payload.dimensions = form.dimensions.trim();

      if (mode === 'edit' && asset) {
        await api.assets.update(asset.id, payload);
      } else {
        await api.assets.create(payload);
      }
      setSuccess(true);
      setTimeout(() => { onBack(); }, 1500);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save asset');
    } finally {
      setSubmitting(false);
    }
  };

  const inputClass = "w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]";
  const labelClass = "block text-sm font-medium text-[#a1a1aa] mb-1";
  const requiredLabel = (label: string) => label === 'Asset Code' || label === 'Name' ? `${label} *` : label;

  return (
    <div className="p-6">
      {/* Header */}
      <div className="flex items-center gap-4 mb-6">
        <button
          onClick={onBack}
          className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150"
        >
          <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M19 12H5M12 19l-7-7 7-7"/>
          </svg>
          Back to Assets
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">{mode === 'edit' ? 'Edit Asset' : 'New Asset'}</h2>
      </div>

      {/* Success message */}
      {success && (
        <div className="p-4 border-l-2 border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#34d399] rounded-lg text-sm mb-4">
          ✓ Asset {mode === 'edit' ? 'updated' : 'created'} successfully! Redirecting...
        </div>
      )}

      {/* Error message */}
      {error && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {error}
        </div>
      )}

      {/* Form */}
      <form onSubmit={handleSubmit} className="max-w-2xl">
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {/* Asset Code */}
          <div>
            <label className={labelClass}>{requiredLabel('Asset Code')}</label>
            <input
              type="text"
              value={form.assetCode}
              onChange={(e) => handleChange('assetCode', e.target.value)}
              placeholder="e.g. AST-001"
              className={inputClass}
              required
            />
          </div>

          {/* Name */}
          <div>
            <label className={labelClass}>{requiredLabel('Name')}</label>
            <input
              type="text"
              value={form.name}
              onChange={(e) => handleChange('name', e.target.value)}
              placeholder="e.g. CNC Machine #3"
              className={inputClass}
              required
            />
          </div>

          {/* Category */}
          <div>
            <label className={labelClass}>{requiredLabel('Category')}</label>
            <select
              value={form.category}
              onChange={(e) => handleCategoryChange(e.target.value)}
              className={inputClass}
              required
            >
              <option value="">Select a category...</option>
              {categories.map(c => (
                <option key={c.key} value={c.key}>{c.label}</option>
              ))}
            </select>
          </div>

          {/* Status */}
          <div>
            <label className={labelClass}>{requiredLabel('Status')}</label>
            <select
              value={form.status}
              onChange={(e) => handleChange('status', e.target.value)}
              className={inputClass}
              disabled={!form.category}
            >
              <option value="">Select a category first...</option>
              {statuses.map(s => (
                <option key={s.key} value={s.key}>{s.label}</option>
              ))}
            </select>
          </div>

          {/* Procurement Type */}
          <div>
            <label className={labelClass}>Procurement Type</label>
            <select
              value={form.procurementType}
              onChange={(e) => handleChange('procurementType', e.target.value)}
              className={inputClass}
            >
              <option value="">— Select —</option>
              {procurementTypes.map(pt => (
                <option key={pt.key} value={pt.key}>{pt.label}</option>
              ))}
            </select>
          </div>

          {/* Unit of Measure */}
          <div>
            <label className={labelClass}>{requiredLabel('Unit of Measure')}</label>
            <select
              value={form.uomId}
              onChange={(e) => setForm((prev) => ({ ...prev, uomId: Number(e.target.value) }))}
              className={inputClass}
              required
            >
              <option value="">Select a UOM...</option>
              {uoms.map(u => (
                <option key={u.id} value={u.id}>
                  {u.code} — {u.name}
                </option>
              ))}
            </select>
          </div>

          {/* Weight */}
          <div>
            <label className={labelClass}>{requiredLabel('Weight')}</label>
            <input
              type="number"
              step="0.01"
              value={form.weight}
              onChange={(e) => handleChange('weight', e.target.value)}
              placeholder="e.g. 150.5"
              className={inputClass}
            />
          </div>

          {/* Dimensions */}
          <div>
            <label className={labelClass}>{requiredLabel('Dimensions')}</label>
            <input
              type="text"
              value={form.dimensions}
              onChange={(e) => handleChange('dimensions', e.target.value)}
              placeholder="e.g. 1200x800x1500mm"
              className={inputClass}
            />
          </div>
        </div>

        {/* Description */}
        <div className="mt-4">
          <label className={labelClass}>{requiredLabel('Description')}</label>
          <textarea
            value={form.description}
            onChange={(e) => handleChange('description', e.target.value)}
            placeholder="Enter a description for this asset..."
            rows={3}
            className={`${inputClass} resize-y`}
          />
        </div>

        {/* Actions */}
        <div className="flex items-center gap-3 mt-6">
          <button
            type="submit"
            disabled={submitting}
            className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:translate-y-0 disabled:hover:shadow-none"
          >
            {submitting ? (
              <>
                <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                {mode === 'edit' ? 'Updating...' : 'Creating...'}
              </>
            ) : (
              mode === 'edit' ? 'Update Asset' : 'Create Asset'
            )}
          </button>
        </div>
      </form>
    </div>
  );
};

export default Assets;
