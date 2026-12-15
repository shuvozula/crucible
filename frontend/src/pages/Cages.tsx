import React, { useEffect, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import CageLotMap from '../components/CageLotMap';
import type { Cage, InventoryLot } from '../types';

/** Deep link from the stock-detail page's lot rows: `/cages?lot=<cage lot
 *  id>&item=<item record id>` — read once at mount; both ids must be plain
 *  positive integers to count. */
const readFocus = () => {
  const q = new URLSearchParams(window.location.search);
  const id = (s: string | null) => (s != null && /^\d+$/.test(s) ? Number(s) : null);
  return { lotId: id(q.get('lot')), itemId: id(q.get('item')) };
};

const Cages: React.FC = () => {
  const [cages, setCages] = useState<Cage[]>([]);
  /** Cage-lot catalog + the lot records that may be assigned to them — the
   *  delete confirms read both. */
  const [catalog, setCatalog] = useState<InventoryLot[]>([]);
  const [lotRecords, setLotRecords] = useState<any[]>([]);
  /** Aggregate stock rows — the asset_id → inventory.id map the lot-items
   *  popover navigates by. */
  const [stockRows, setStockRows] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  /** The deep link's focus ids — parsed once; the map's popover opens on them. */
  const [focus] = useState(readFocus);
  const { confirm: showConfirm } = useDialog();

  // One fetch for all four small tables; refreshKey re-runs it after any write.
  useEffect(() => {
    Promise.all([api.cages.getAll(), api.inventoryLots.getAll(), api.inventoryItems.getAll(), api.inventory.getAll()])
      .then(([cageRows, lotRows, recordRows, stockRowList]) => {
        setCages(Array.isArray(cageRows) ? cageRows : []);
        setCatalog(Array.isArray(lotRows) ? lotRows : []);
        setLotRecords(Array.isArray(recordRows) ? recordRows : []);
        setStockRows(Array.isArray(stockRowList) ? stockRowList : []);
        setLoading(false);
      })
      .catch((err) => {
        setError(err.message);
        setLoading(false);
      });
  }, [refreshKey]);

  /** Every lot record assigned to a cage lot — many is legal; the confirm names them all. */
  const itemsInLot = (lotId: number) => lotRecords.filter((r) => r.inventory_lot_id === lotId);

  /** Draft cage committed on blur-out filled — false keeps the draft (and its
   *  typed values) on the map for a retry. */
  const createCage = async (code: string, name: string): Promise<boolean> => {
    setError(null);
    try {
      await api.cages.create({ code, name });
      setRefreshKey((k) => k + 1);
      return true;
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create the cage');
      return false;
    }
  };

  /** In-place edit committed on blur. No refetch on failure — the typed values
   *  stay put so the user can fix them and blur again to retry. */
  const updateCage = async (id: number, patch: { code: string; name: string }) => {
    setError(null);
    try {
      await api.cages.update(id, patch);
      setRefreshKey((k) => k + 1);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save the cage');
    }
  };

  /** Placeholder lot committed on Enter — false keeps the input open for a retry. */
  const createLot = async (cageId: number, lotNumber: string): Promise<boolean> => {
    setError(null);
    try {
      await api.inventoryLots.create({ cage_id: cageId, lot_number: lotNumber });
      setRefreshKey((k) => k + 1);
      return true;
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create the lot');
      return false;
    }
  };

  const deleteCage = async (c: Cage) => {
    try {
      await showConfirm({
        title: 'Delete Cage',
        message: `Remove cage "${c.code} — ${c.name}"?`,
        infoMessage:
          'Its cage lots are deleted with it. Lot records assigned to them keep their stock but lose the cage-lot link.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.cages.delete(c.id);
      setRefreshKey((k) => k + 1);
    } catch {
      /* User cancelled */
    }
  };

  const deleteLot = async (l: InventoryLot) => {
    try {
      const assigned = itemsInLot(l.id);
      await showConfirm({
        title: 'Delete Cage Lot',
        message: `Remove lot "${l.lot_number}" from this cage?`,
        infoMessage: assigned.length
          ? `Assigned lot records (${assigned.map((r) => `${r.asset_code} #${r.id}`).join(', ')}) keep their stock and lose the link.`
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

  const handlePositionChange = async (kind: 'cage' | 'lot', id: number, x: number, y: number) => {
    try {
      if (kind === 'cage') {
        await api.cages.update(id, { pos_x: x, pos_y: y });
        setCages((prev) => prev.map((c) => (c.id === id ? { ...c, pos_x: x, pos_y: y } : c)));
      } else {
        await api.inventoryLots.update(id, { pos_x: x, pos_y: y });
        setCatalog((prev) => prev.map((l) => (l.id === id ? { ...l, pos_x: x, pos_y: y } : l)));
      }
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save the position');
      setRefreshKey((k) => k + 1);
    }
  };

  if (loading) return <div className="p-6 text-sm text-[#71717a]">Loading…</div>;

  return (
    <div className="p-6">
      <h2 className="mb-4 text-xl font-semibold text-[#fafafa]">Cages</h2>
      {error && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {error}
        </div>
      )}
      <CageLotMap
        cages={cages}
        lots={catalog}
        focusLotId={focus.lotId}
        focusItemId={focus.itemId}
        editable
        onPositionChange={handlePositionChange}
        onCreateCage={createCage}
        onUpdateCage={updateCage}
        onDeleteCage={deleteCage}
        onCreateLot={createLot}
        onDeleteLot={deleteLot}
        fetchLotItems={(id) => api.inventoryLots.getItems(id)}
        onOpenLotItem={(item) => {
          // Deep-link to the item's lot page; an asset with no aggregate stock
          // row falls back to the inventory list.
          const inv = stockRows.find((r) => r.asset_id === item.asset_id);
          moduleNavigator.navigateTo(inv ? `/inventory/${inv.id}/lots/${item.id}` : '/inventory');
        }}
        onValidationError={setError}
        heightClass="h-[calc(100vh-10rem)]"
      />
    </div>
  );
};

export default Cages;