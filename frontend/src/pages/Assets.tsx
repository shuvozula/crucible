import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';
import { CATEGORY_MAP } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';

const Assets: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showCreate, setShowCreate] = useState(false);
  const [refreshKey, setRefreshKey] = useState(0);

  useEffect(() => {
    api.assets.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  // Re-fetch when returning from the create form
  useEffect(() => {
    if (!showCreate && refreshKey > 0) {
      api.assets.getAll()
        .then((data) => { setItems(Array.isArray(data) ? data : []); })
        .catch(() => {});
    }
  }, [showCreate, refreshKey]);

  const columns = items.length > 0 ? Object.keys(items[0]).filter(k => k !== 'statusKey') : [];

  const handleBack = () => {
    setShowCreate(false);
    setRefreshKey(k => k + 1);
  };

  if (showCreate) {
    return <CreateAsset onBack={handleBack} />;
  }

  const renderAssetCell = (col: string, item: Record<string, unknown>) => {
    const value = item[col];
    if (col === 'id' || col === 'statusKey') return null;
    // Relative time for created_at / updated_at
    if (col === 'created_at' || col === 'updated_at') {
      const date = value ? new Date(value as string) : null;
      if (date && !isNaN(date.getTime())) {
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
      }
      return <span className="text-[#a1a1aa]">—</span>;
    }
    const strVal = String(value ?? '—');
    // Category column: per-category colors from CATEGORY_MAP, use the human-readable label
    if (col === 'category' || col === 'Category') {
      const catKey = strVal.toLowerCase().replace(/[\s_-]+/g, '_');
      const cat = CATEGORY_MAP[catKey];
      if (cat) {
        return (
          <span className="inline-block px-2 py-0.5 rounded-sm text-xs font-bold" style={{ color: cat.text, backgroundColor: cat.bg, borderColor: cat.text, borderWidth: 1 }}>
            {cat.label}
          </span>
        );
      }
      return (
        <span className="inline-block px-2 py-0.5 rounded-sm text-xs font-bold text-[#4169E1] bg-[#0f0f1a]" style={{ borderColor: '#4169E1', borderWidth: 1 }}>
          {strVal}
        </span>
      );
    }
    if (col === 'status' || col === 'Status') {
      // statusKey now comes from the backend API response
      const statusKey = (item as any).statusKey;
      const color = statusKey ? STATUS_COLORS[statusKey] : null;
      if (color) {
        return (
          <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold" style={{ color: color.text, backgroundColor: color.bg }}>
            {strVal}
          </span>
        );
      }
      return <span className="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold text-[#60a5fa] bg-[rgba(59,130,246,0.15)]">{strVal}</span>;
    }
    // Sentinel: DataPage detects this and delegates to defaultRenderCell
    return { __delegate: true, col, item };
  };

  return (
    <DataPage
      title="Assets"
      addButtonLabel="New Asset"
      onAddClick={() => setShowCreate(true)}
      loading={loading}
      error={error}
      emptyMessage="No assets found. Click 'New Asset' to add one."
      columns={columns}
      items={items}
      renderCell={renderAssetCell}
    />
  );
};

interface CreateAssetFormData {
  assetCode: string;
  name: string;
  category: string;
  status: string;
  description: string;
  unitOfMeasure: string;
  weight: string;
  dimensions: string;
}

const CreateAsset: React.FC<{ onBack: () => void }> = ({ onBack }) => {
  const [categories, setCategories] = useState<Array<{ key: string; label: string }>>([]);
  const [statuses, setStatuses] = useState<Array<{ key: string; label: string }>>([]);
  const [form, setForm] = useState<CreateAssetFormData>({
    assetCode: '',
    name: '',
    category: '',
    status: '',
    description: '',
    unitOfMeasure: '',
    weight: '',
    dimensions: '',
  });
  const [submitting, setSubmitting] = useState(false);
  const [success, setSuccess] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Fetch categories on mount, then statuses
  useEffect(() => {
    api.assets.getCategories().then(setCategories).catch(() => {});
  }, []);

  const handleCategoryChange = (category: string) => {
    setForm((prev) => ({ ...prev, category, status: '' })); // clear status when category changes
    if (category) {
      api.assets.getStatusesByCategory(category).then(setStatuses).catch(() => {});
    } else {
      setStatuses([]);
    }
  };

  const handleChange = (field: keyof CreateAssetFormData, value: string) => {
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

      if (form.description.trim()) payload.description = form.description.trim();
      if (form.unitOfMeasure.trim()) payload.unitOfMeasure = form.unitOfMeasure.trim();
      if (form.weight.trim()) {
        const w = parseFloat(form.weight);
        if (!isNaN(w)) payload.weight = w;
      }
      if (form.dimensions.trim()) payload.dimensions = form.dimensions.trim();

      await api.assets.create(payload);
      setSuccess(true);
      setTimeout(() => { onBack(); }, 1500);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create asset');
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
        <h2 className="text-xl font-semibold text-[#fafafa]">New Asset</h2>
      </div>

      {/* Success message */}
      {success && (
        <div className="p-4 border-l-2 border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#34d399] rounded-lg text-sm mb-4">
          ✓ Asset created successfully! Redirecting...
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

          {/* Unit of Measure */}
          <div>
            <label className={labelClass}>{requiredLabel('Unit of Measure')}</label>
            <input
              type="text"
              value={form.unitOfMeasure}
              onChange={(e) => handleChange('unitOfMeasure', e.target.value)}
              placeholder="e.g. Each"
              className={inputClass}
            />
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
                Creating...
              </>
            ) : (
              'Create Asset'
            )}
          </button>
        </div>
      </form>
    </div>
  );
};

export default Assets;
