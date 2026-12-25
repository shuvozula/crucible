import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import { useDialog } from '../components/dialog';
import DataPage from './DataPage';

interface UomFormFields {
  code: string;
  name: string;
  description: string;
}

const UOMManagement: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [success, setSuccess] = useState(false);
  const [refreshKey, setRefreshKey] = useState(0);
  /** Client-side filter — the endpoint takes no query and the table is ~15 rows. */
  const [searchQ, setSearchQ] = useState('');
  const [form, setForm] = useState<UomFormFields>({
    code: '',
    name: '',
    description: '',
  });

  // Fetch UOMs on mount
  useEffect(() => {
    api.unitOfMeasures.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  // Refresh list after successful create
  const refreshItems = () => {
    api.unitOfMeasures.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); })
      .catch((err) => { setError(err.message); });
  };

  const handleBack = () => {
    setShowForm(false);
    setSuccess(false);
    setForm({ code: '', name: '', description: '' });
  };

  // Re-fetch when returning from the create form or after delete
  useEffect(() => {
    if (refreshKey > 0) {
      api.unitOfMeasures.getAll()
        .then((data) => { setItems(Array.isArray(data) ? data : []); })
        .catch(() => {});
    }
  }, [refreshKey]);

  const { confirm: showConfirm } = useDialog();

  const handleDelete = async (id: number, name: string) => {
    try {
      await showConfirm({
        title: 'Delete Unit of Measure',
        message: `Are you sure you want to delete "${name}"?`,
        infoMessage: 'This action cannot be undone.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.unitOfMeasures.delete(id);
      setRefreshKey(k => k + 1);
    } catch {
      /* User cancelled */
    }
  };

  const handleChange = (field: keyof UomFormFields, value: string) => {
    setForm((prev) => ({ ...prev, [field]: value }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);

    try {
      const payload: Record<string, unknown> = {
        code: form.code.trim(),
        name: form.name.trim(),
      };
      if (form.description.trim()) payload.description = form.description.trim();

      await api.unitOfMeasures.create(payload);
      setSuccess(true);
      setTimeout(() => { handleBack(); refreshItems(); }, 1500);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create unit of measure');
    } finally {
      setSubmitting(false);
    }
  };

  const columns: string[] = items.length > 0
    ? ['code', 'name', 'description']
    : [];

  const q = searchQ.trim().toLowerCase();
  /** `/api/unit-of-measures` takes no query parameter, so the rows filter here. */
  const visibleItems = q
    ? items.filter((i) => ['code', 'name', 'description'].some((k) => String(i[k] ?? '').toLowerCase().includes(q)))
    : items;

  const inputClass = "w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]";
  const labelClass = "block text-sm font-medium text-[#a1a1aa] mb-1";

  if (showForm) {
    return (
      <div className="p-6">
        {/* Header */}
        <div className="flex items-center gap-4 mb-6">
          <button
            onClick={handleBack}
            className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150"
          >
            <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M19 12H5M12 19l-7-7 7-7"/>
            </svg>
            Back to Units of Measure
          </button>
          <h2 className="text-xl font-semibold text-[#fafafa]">New Unit of Measure</h2>
        </div>

        {/* Success message */}
        {success && (
          <div className="p-4 border border-[#22c55e]/30 bg-[rgba(34,197,94,0.05)] text-[#4ade80] rounded-lg text-sm mb-4">
            Unit of measure created successfully! Redirecting...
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
            {/* Code */}
            <div>
              <label className={labelClass}>Code *</label>
              <input
                type="text"
                value={form.code}
                onChange={(e) => handleChange('code', e.target.value)}
                placeholder="e.g. pcs, kg, m"
                className={inputClass}
                required
              />
            </div>

            {/* Name */}
            <div>
              <label className={labelClass}>Name *</label>
              <input
                type="text"
                value={form.name}
                onChange={(e) => handleChange('name', e.target.value)}
                placeholder="e.g. Pieces, Kilogram"
                className={inputClass}
                required
              />
            </div>

            {/* Description */}
            <div className="md:col-span-2">
              <label className={labelClass}>Description</label>
              <textarea
                value={form.description}
                onChange={(e) => handleChange('description', e.target.value)}
                placeholder="Optional description"
                rows={2}
                className={`${inputClass} resize-none`}
              />
            </div>
          </div>

          {/* Submit */}
          <div className="mt-6 flex justify-end">
            <button
              type="submit"
              disabled={submitting}
              className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:translate-y-0 disabled:hover:shadow-none"
            >
              {submitting ? (
                <>
                  <div className="w-4 h-4 border-2 border-white/30 border-t-white rounded-full animate-spin" />
                  Adding...
                </>
              ) : (
                'Add UOM'
              )}
            </button>
          </div>
        </form>
      </div>
    );
  }

  return (
    <DataPage
      title="Units of Measure"
      addButtonLabel="Add Unit"
      onAddClick={() => setShowForm(true)}
      loading={loading}
      error={error}
      emptyMessage={q ? 'No units of measure match your search.' : 'No units of measure found.'}
      searchPlaceholder="Search by code, name or description…"
      onSearch={setSearchQ}
      columns={columns}
      items={visibleItems}
      onRowAction={(item) => {
        const id = (item as any).id as number | undefined;
        const name = String((item as any).name ?? '');
        if (!id) return null;
        return (
          <button
            onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDelete(id, name); }}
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

export default UOMManagement;
