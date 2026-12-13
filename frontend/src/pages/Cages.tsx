import React, { useEffect, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import DataPage, { renderValue } from './DataPage';
import type { Cage, InventoryLot } from '../types';

/** `/cages/{id}` — App switches on the first path segment only, so this page
 *  owns the sub-path, exactly as Inventory owns `/inventory/{id}`. */
const readCageId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'cages' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

const inputClass = "w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]";
const labelClass = "block text-sm font-medium text-[#a1a1aa] mb-1";

const Cages: React.FC = () => {
  const [cages, setCages] = useState<Cage[]>([]);
  /** Cage-lot catalog + the lot records that may be assigned to them — the
   *  detail's "Assigned To" column and delete confirms read both. */
  const [catalog, setCatalog] = useState<InventoryLot[]>([]);
  const [lotRecords, setLotRecords] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [showForm, setShowForm] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [form, setForm] = useState({ code: '', name: '' });
  const [addingLot, setAddingLot] = useState(false);
  const [lotNumber, setLotNumber] = useState('');
  const [editingLot, setEditingLot] = useState<InventoryLot | null>(null);
  const [editingNumber, setEditingNumber] = useState('');
  const [lotError, setLotError] = useState<string | null>(null);
  const { confirm: showConfirm } = useDialog();

  // The route carries which cage is open — Back button and pasted URLs work.
  const [cageId, setCageId] = useState<number | null>(readCageId());
  useEffect(() => {
    const sync = () => setCageId(readCageId());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // One fetch for all three small tables; refreshKey re-runs it after any write.
  useEffect(() => {
    Promise.all([api.cages.getAll(), api.inventoryLots.getAll(), api.inventoryItems.getAll()])
      .then(([cageRows, lotRows, recordRows]) => {
        setCages(Array.isArray(cageRows) ? cageRows : []);
        setCatalog(Array.isArray(lotRows) ? lotRows : []);
        setLotRecords(Array.isArray(recordRows) ? recordRows : []);
        setLoading(false);
      })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, [refreshKey]);

  const cage = cageId != null ? cages.find((c) => c.id === cageId) ?? null : null;
  const cageLots = cage ? catalog.filter((l) => l.cage_id === cage.id) : [];
  const lotCount = (id: number) => catalog.filter((l) => l.cage_id === id).length;
  /** The lot record a cage lot is assigned to, if one is — null reads "—". */
  const assignedTo = (lotId: number) => lotRecords.find((r) => r.inventory_lot_id === lotId) ?? null;

  const handleBackToList = () => {
    setShowForm(false);
    setAddingLot(false);
    setEditingLot(null);
    setError(null);
    setLotError(null);
    moduleNavigator.navigateTo('/cages');
  };

  const handleDeleteCage = async (c: Cage) => {
    try {
      await showConfirm({
        title: 'Delete Cage',
        message: `Remove cage "${c.code} — ${c.name}"?`,
        infoMessage: 'Its cage lots are deleted with it. Lot records assigned to them keep their stock but lose the cage-lot link.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.cages.delete(c.id);
      if (c.id === cageId) moduleNavigator.navigateTo('/cages');
      setRefreshKey((k) => k + 1);
    } catch {
      /* User cancelled */
    }
  };

  const handleCreateCage = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      await api.cages.create({ code: form.code.trim(), name: form.name.trim() });
      setShowForm(false);
      setForm({ code: '', name: '' });
      setRefreshKey((k) => k + 1);
      // Stay on the list — the new cage is a row in it.
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create the cage');
    } finally {
      setSubmitting(false);
    }
  };

  const handleAddLot = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!cage) return;
    setLotError(null);
    setSubmitting(true);
    try {
      await api.inventoryLots.create({ cage_id: cage.id, lot_number: lotNumber.trim() });
      setLotNumber('');
      setAddingLot(false);
      setRefreshKey((k) => k + 1);
    } catch (err: unknown) {
      setLotError(err instanceof Error ? err.message : 'Failed to add the cage lot');
    } finally {
      setSubmitting(false);
    }
  };

  const handleSaveLot = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editingLot) return;
    setLotError(null);
    setSubmitting(true);
    try {
      // Merge semantics: sending lot_number alone keeps the lot's cage.
      await api.inventoryLots.update(editingLot.id, { lot_number: editingNumber.trim() });
      setEditingLot(null);
      setRefreshKey((k) => k + 1);
    } catch (err: unknown) {
      setLotError(err instanceof Error ? err.message : 'Failed to update the cage lot');
    } finally {
      setSubmitting(false);
    }
  };

  const handleDeleteLot = async (l: InventoryLot) => {
    try {
      const assigned = assignedTo(l.id);
      await showConfirm({
        title: 'Delete Cage Lot',
        message: `Remove lot "${l.lot_number}" from this cage?`,
        infoMessage: assigned
          ? `Lot record #${assigned.id} (${assigned.asset_code}) is assigned to it — that record keeps its stock and loses the link.`
          : 'This action cannot be undone.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.inventoryLots.delete(l.id);
      setRefreshKey((k) => k + 1);
    } catch {
      /* User cancelled */
    }
  };

  // ── Views ──

  if (showForm) {
    return (
      <div className="p-6">
        <div className="flex items-center gap-4 mb-6">
          <button onClick={handleBackToList} className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150">
            <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M19 12H5M12 19l-7-7 7-7" />
            </svg>
            Back to Cages
          </button>
          <h2 className="text-xl font-semibold text-[#fafafa]">New Cage</h2>
        </div>

        {error && (
          <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
            {error}
          </div>
        )}

        <form onSubmit={handleCreateCage} className="max-w-2xl space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div>
              <label className={labelClass}>Code *</label>
              <input type="text" value={form.code} onChange={(e) => setForm((p) => ({ ...p, code: e.target.value }))} placeholder="e.g. CAGE-A1" className={inputClass} required />
            </div>
            <div>
              <label className={labelClass}>Name *</label>
              <input type="text" value={form.name} onChange={(e) => setForm((p) => ({ ...p, name: e.target.value }))} placeholder="e.g. Electronics Cage A" className={inputClass} required />
            </div>
          </div>
          <div className="flex justify-end gap-3">
            <button type="button" onClick={handleBackToList} disabled={submitting} className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50 disabled:cursor-not-allowed">
              Cancel
            </button>
            <button type="submit" disabled={submitting} className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed">
              {submitting ? 'Adding…' : 'Add Cage'}
            </button>
          </div>
        </form>
      </div>
    );
  }

  if (cageId != null) {
    if (loading) return <div className="p-6 text-sm text-[#71717a]">Loading…</div>;
    if (!cage) {
      return (
        <div className="p-6">
          <button onClick={handleBackToList} className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150">
            <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M19 12H5M12 19l-7-7 7-7" />
            </svg>
            Back to Cages
          </button>
          <p className="mt-6 text-sm text-[#f87171]">Cage not found.</p>
        </div>
      );
    }
    return (
      <div className="p-6">
        <div className="flex items-center gap-4 mb-6">
          <button onClick={handleBackToList} className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150">
            <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M19 12H5M12 19l-7-7 7-7" />
            </svg>
            Back to Cages
          </button>
          <h2 className="text-xl font-semibold text-[#fafafa]">
            {cage.code}
            <span className="text-violet-400"> | {cage.name}</span>
          </h2>
        </div>

        {lotError && (
          <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
            {lotError}
          </div>
        )}

        <section className="max-w-3xl">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-[#e4e4e7]">Cage Lots</h3>
            {!addingLot && !editingLot && (
              <button
                type="button"
                onClick={() => { setLotError(null); setLotNumber(''); setAddingLot(true); }}
                className="px-4 py-1.5 rounded-md border border-violet-500/50 text-sm font-medium text-violet-400 hover:bg-violet-500/10 hover:border-violet-500 transition-colors duration-150"
              >
                Add Lot
              </button>
            )}
          </div>

          {addingLot ? (
            <form onSubmit={handleAddLot} className="flex items-end gap-3 max-w-md">
              <div className="flex-1">
                <label className={labelClass}>Lot number *</label>
                <input
                  type="text"
                  value={lotNumber}
                  onChange={(e) => setLotNumber(e.target.value)}
                  placeholder="e.g. LOT-STM32H7-331"
                  className={inputClass}
                  required
                />
              </div>
              <button type="submit" disabled={submitting} className="px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed">
                {submitting ? 'Adding…' : 'Add'}
              </button>
              <button type="button" onClick={() => { setAddingLot(false); setLotError(null); }} disabled={submitting} className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50">
                Cancel
              </button>
            </form>
          ) : cageLots.length > 0 ? (
            <div className="overflow-x-auto rounded-lg border border-[#27272a]">
              <table className="w-full text-sm">
                <thead>
                  <tr className="text-[10px] uppercase text-[#71717a]">
                    {['Lot Number', 'Assigned To', ''].map((h) => (
                      <th key={h} className="text-left py-2 px-3 font-semibold whitespace-nowrap">{h || 'Actions'}</th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {cageLots.map((l) => {
                    const assigned = assignedTo(l.id);
                    const editing = editingLot?.id === l.id;
                    return (
                      <tr key={l.id} className="border-t border-[#27272a]/50 text-[#e4e4e7]">
                        <td className="py-2 px-3 whitespace-nowrap">
                          {editing ? (
                            <form onSubmit={handleSaveLot} className="flex items-center gap-2">
                              <input
                                type="text"
                                value={editingNumber}
                                onChange={(e) => setEditingNumber(e.target.value)}
                                className={`${inputClass} py-1`}
                                required
                              />
                              <button type="submit" disabled={submitting} className="text-xs text-violet-400 hover:text-violet-300 whitespace-nowrap">Save</button>
                              <button type="button" onClick={() => setEditingLot(null)} className="text-xs text-[#71717a] hover:text-[#a1a1aa] whitespace-nowrap">Cancel</button>
                            </form>
                          ) : (
                            l.lot_number
                          )}
                        </td>
                        <td className="py-2 px-3 whitespace-nowrap">
                          {assigned ? (
                            <span className="text-[#a1a1aa]">{assigned.asset_code} — {assigned.asset_name}</span>
                          ) : renderValue(null)}
                        </td>
                        <td className="py-2 px-3 text-right whitespace-nowrap">
                          {!editing && (
                            <>
                              <button type="button" onClick={() => { setLotError(null); setEditingNumber(l.lot_number); setEditingLot(l); }} className="inline-flex items-center justify-center w-7 h-7 rounded transition-all duration-150 hover:bg-amber-500/20 text-amber-400 hover:text-amber-500" title="Edit">
                                <svg xmlns="http://www.w3.org/2000/svg" className="w-3 h-3" viewBox="0 0 20 20" fill="currentColor"><path d="M17.352 4.648a2.5 2.5 0 00-3.536 0l-9.124 9.124a1 1 0 00-.226.39l-1.145 3.716a.5.5 0 00.612.612l3.716-1.145a1 1 0 00.39-.226l9.124-9.124a2.5 2.5 0 000-3.536z" /></svg>
                              </button>
                              <button type="button" onClick={() => handleDeleteLot(l)} className="inline-flex items-center justify-center w-7 h-7 rounded transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500" title="Delete">
                                <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M3 6h18" /><path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" /><path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" /></svg>
                              </button>
                            </>
                          )}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          ) : (
            <p className="text-xs text-[#71717a]">
              No cage lots in this cage yet — add one to make it assignable from a lot's edit page.
            </p>
          )}
        </section>
      </div>
    );
  }

  return (
    <DataPage
      title="Cages"
      addButtonLabel="Add Cage"
      onAddClick={() => { setError(null); setShowForm(true); }}
      loading={loading}
      error={error}
      emptyMessage="No cages yet — the Edit-Lot dropdown fills as cage lots get created."
      columns={['code', 'name', 'lot_count']}
      columnLabels={{ lot_count: 'Cage Lots' }}
      items={cages}
      renderCell={(col, item) => {
        if (col === 'code') return <span className="font-medium text-[#fafafa]">{item.code}</span>;
        if (col === 'lot_count') return <span className="tabular-nums">{lotCount(item.id)}</span>;
        return undefined;
      }}
      sortValue={(item, col) => (col === 'lot_count' ? lotCount(item.id) : undefined)}
      onRowClick={(item: Cage) => moduleNavigator.navigateTo(`/cages/${item.id}`)}
      onRowAction={(item) => (
        <button
          onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDeleteCage(item as Cage); }}
          className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500"
          title="Delete"
        >
          <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M3 6h18" />
            <path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" />
            <path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" />
          </svg>
        </button>
      )}
    />
  );
};

export default Cages;