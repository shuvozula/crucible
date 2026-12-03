import React, { useState, useEffect } from 'react';
import { api } from '../services/api';
import DataPage from './DataPage';
import { BOMItem, Vendor, ReferenceDesignator, AssetVersion, AssetFull } from '../types';

interface BOMFormFields {
  mbomId: number;
  componentAssetId?: number;
  quantity: number;
  unitOfMeasureId?: number;
  bomLevel: 'FinalProduct' | 'SubAssembly' | 'Part';
  sequenceNumber?: number;
  notes: string;
  referenceDesignatorId?: number;
}

const INITIAL_FORM: BOMFormFields = {
  mbomId: 0,
  componentAssetId: undefined,
  quantity: 0,
  unitOfMeasureId: undefined,
  bomLevel: 'SubAssembly',
  sequenceNumber: undefined,
  notes: '',
  referenceDesignatorId: undefined,
};

const BOMManagement: React.FC = () => {
  const [items, setItems] = useState<BOMItem[]>([]);
  const [bomItems, setBomItems] = useState<BOMItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [view, setView] = useState<'mboms' | 'items'>('mboms');
  const [showForm, setShowForm] = useState(false);
  const [editingItem, setEditingItem] = useState<BOMItem | null>(null);
  const [vendors, setVendors] = useState<Vendor[]>([]);
  const [refDesignators, setRefDesignators] = useState<ReferenceDesignator[]>([]);
  const [assetVersions, setAssetVersions] = useState<AssetVersion[]>([]);
  const [assets, setAssets] = useState<AssetFull[]>([]);
  const [formErrors, setFormErrors] = useState<string | null>(null);

  // Form state — typed interface so .notes/.sequenceNumber are string/number, not `unknown`
  const [formData, setFormData] = useState<BOMFormFields>(INITIAL_FORM);

  useEffect(() => {
    Promise.all([
      api.mboms.getAll().catch(() => []),
      api.mbomItems.getAll().catch(() => []),
      api.vendors.getAll().catch(() => []),
      api.referenceDesignators.getAll().catch(() => []),
      api.assetVersions.getAll().catch(() => []),
      api.assets.getAll().catch(() => []),
    ]).then(([mboms, items, vendors, refDesignators, assetVersions, assets]) => {
      setItems(Array.isArray(mboms) ? mboms : []);
      setBomItems(Array.isArray(items) ? items : []);
      setVendors(Array.isArray(vendors) ? vendors : []);
      setRefDesignators(Array.isArray(refDesignators) ? refDesignators : []);
      setAssetVersions(Array.isArray(assetVersions) ? assetVersions : []);
      setAssets(Array.isArray(assets) ? assets : []);
      setLoading(false);
    }).catch((err) => {
      setError(err.message);
      setLoading(false);
    });
  }, []);

  const resetForm = () => {
    setFormData(INITIAL_FORM);
    setEditingItem(null);
    setShowForm(false);
    setFormErrors(null);
  };

  const handleEdit = (item: BOMItem) => {
    setEditingItem(item);
    setFormData({
      mbomId: item.mbomId,
      componentAssetId: item.componentAssetId,
      quantity: item.quantity,
      unitOfMeasureId: item.unitOfMeasureId,
      bomLevel: item.bomLevel,
      sequenceNumber: item.sequenceNumber,
      notes: item.notes || '',
      referenceDesignatorId: item.referenceDesignatorId,
    });
    setShowForm(true);
    setFormErrors(null);
  };

  const handleSubmit = async () => {
    setFormErrors(null);
    const payload: Record<string, unknown> = {
      mbom_id: formData.mbomId,
      component_asset_id: formData.componentAssetId,
      quantity: formData.quantity,
      unit_of_measure_id: formData.unitOfMeasureId,
      bom_level: formData.bomLevel,
      sequence_number: formData.sequenceNumber,
      notes: formData.notes,
      reference_designator_id: formData.referenceDesignatorId,
    };

    try {
      if (editingItem) {
        await api.mbomItems.update(editingItem.id, payload);
      } else {
        await api.mbomItems.create(payload);
      }
      resetForm();
      // Refresh items
      const refreshed = await api.mbomItems.getAll();
      setBomItems(Array.isArray(refreshed) ? refreshed : []);
    } catch (err: unknown) {
      const message = err instanceof Error ? err.message : 'Failed to save';
      // Handle 422 validation errors
      if (message.includes('vendor_id')) {
        setFormErrors(message);
      } else {
        setError(message);
      }
    }
  };

  const handleDelete = async (id: number) => {
    if (!confirm('Delete this BOM item?')) return;
    try {
      await api.mbomItems.delete(id);
      setBomItems(prev => prev.filter(i => i.id !== id));
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to delete');
    }
  };

  const bomLevelLabels: Record<string, string> = {
    FinalProduct: 'Final Product',
    SubAssembly: 'Sub-Assembly',
    Part: 'Part',
  };

  const columns = bomItems.length > 0 ? Object.keys(bomItems[0]) : [];

  return (
    <div style={{ padding: 24 }}>
      <div style={{ display: 'flex', gap: 12, marginBottom: 16 }}>
        <button
          style={{ padding: '8px 16px', cursor: 'pointer' }}
          onClick={() => { setView('mboms'); setShowForm(false); }}
        >
          BOMs
        </button>
        <button
          style={{
            padding: '8px 16px',
            cursor: 'pointer',
            fontWeight: view === 'items' ? 'bold' : 'normal',
          }}
          onClick={() => { setView('items'); setShowForm(false); }}
        >
          BOM Items
        </button>
      </div>

      {view === 'mboms' && (
        <DataPage
          title="BOM Management"
          addButtonLabel="New BOM"
          onAddClick={() => alert('Create BOM')}
          loading={loading}
          error={error}
          emptyMessage="No BOM records found. Click 'New BOM' to add one."
          columns={columns}
          items={items}
        />
      )}

      {view === 'items' && (
        <div>
          <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 16 }}>
            <h2>BOM Items</h2>
            <button
              style={{ padding: '8px 16px', cursor: 'pointer' }}
              onClick={() => { resetForm(); setShowForm(true); }}
            >
              Add Item
            </button>
          </div>

          {error && <div style={{ color: 'red', marginBottom: 12 }}>{error}</div>}

          {showForm && (
            <div style={{ border: '1px solid #ccc', padding: 16, marginBottom: 16 }}>
              <h3>{editingItem ? 'Edit Item' : 'New Item'}</h3>
              {formErrors && <div style={{ color: 'red', marginBottom: 8 }}>{formErrors}</div>}

              <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
                <label>
                  MBOM ID
                  <input
                    type="number"
                    value={formData.mbomId || 0}
                    onChange={e => setFormData(prev => ({ ...prev, mbomId: Number(e.target.value) }))}
                    style={{ width: '100%', padding: 4 }}
                  />
                </label>

                <label>
                  Component Asset
                  <select
                    value={formData.componentAssetId ?? ''}
                    onChange={e => setFormData(prev => ({ ...prev, componentAssetId: e.target.value ? Number(e.target.value) : undefined }))}
                    style={{ width: '100%', padding: 4 }}
                  >
                    <option value="">— Select Asset —</option>
                    {assets.map(a => (
                      <option key={a.id} value={a.id}>{a.assetCode} — {a.name}</option>
                    ))}
                  </select>
                </label>

                <label>
                  Quantity
                  <input
                    type="number"
                    value={formData.quantity || 0}
                    onChange={e => setFormData(prev => ({ ...prev, quantity: Number(e.target.value) }))}
                    style={{ width: '100%', padding: 4 }}
                  />
                </label>

                <label>
                  BOM Level
                  <select
                    value={formData.bomLevel || 'SubAssembly'}
                    onChange={e => setFormData(prev => ({ ...prev, bomLevel: e.target.value as 'FinalProduct' | 'SubAssembly' | 'Part' }))}
                    style={{ width: '100%', padding: 4 }}
                  >
                    <option value="FinalProduct">Final Product</option>
                    <option value="SubAssembly">Sub-Assembly</option>
                    <option value="Part">Part</option>
                  </select>
                </label>

                <label>
                  Reference Designator
                  <select
                    value={formData.referenceDesignatorId ?? ''}
                    onChange={e => setFormData(prev => ({ ...prev, referenceDesignatorId: e.target.value ? Number(e.target.value) : undefined }))}
                    style={{ width: '100%', padding: 4 }}
                  >
                    <option value="">— None —</option>
                    {refDesignators.map(rd => (
                      <option key={rd.id} value={rd.id}>{rd.designatorCode} ({rd.category})</option>
                    ))}
                  </select>
                </label>

                <label>
                  Sequence Number
                  <input
                    type="number"
                    value={formData.sequenceNumber || ''}
                    onChange={e => setFormData(prev => ({ ...prev, sequenceNumber: e.target.value ? Number(e.target.value) : undefined }))}
                    style={{ width: '100%', padding: 4 }}
                  />
                </label>

                <label style={{ gridColumn: '1 / -1' }}>
                  Notes
                  <input
                    type="text"
                    value={formData.notes}
                    onChange={e => setFormData(prev => ({ ...prev, notes: e.target.value }))}
                    style={{ width: '100%', padding: 4 }}
                  />
                </label>
              </div>

              <div style={{ marginTop: 12, display: 'flex', gap: 8 }}>
                <button
                  style={{ padding: '6px 12px', cursor: 'pointer' }}
                  onClick={handleSubmit}
                >
                  {editingItem ? 'Update' : 'Create'}
                </button>
                <button
                  style={{ padding: '6px 12px', cursor: 'pointer' }}
                  onClick={resetForm}
                >
                  Cancel
                </button>
              </div>
            </div>
          )}

          <DataPage
            title=""
            loading={loading}
            error={null}
            emptyMessage="No BOM items found. Click 'Add Item' to add one."
            columns={columns}
            items={bomItems}
            onDelete={handleDelete}
            onEdit={handleEdit}
            extraColumns={{ bomLevelLabel: 'Level' }}
          />
        </div>
      )}
    </div>
  );
};

export default BOMManagement;
