import React, { useEffect, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import SearchSelect from '../components/SearchSelect';
import LabelBubble from '../components/LabelBubble';
import LowerBoundArrow from '../components/LowerBoundArrow';
import DataPage, { renderValue } from './DataPage';
import type { InventoryLot } from '../types';
import { PROCUREMENT_COLORS, PROCUREMENT_TYPES } from '../constants/assetOptions';
import { formatAuditTimestamp } from '../utils/relativeTime';
import { formatMoney } from '../utils/money';

/** One row of `GET /api/inventory`: the aggregate count plus the asset it counts. */
interface StockRow {
  id: number;
  asset_id: number;
  asset_code: string;
  asset_name: string;
  procurement_type: string;
  quantity: number;
  quantity_allocated: number;
  /** Derived server-side: what is still free to promise. */
  quantity_available: number;
  /** The asset's value (BOM roll-up or unit cost) for the detail's cost panel.
   *  Omitted when the asset has neither, or the roll-up failed — renders "—". */
  rolled_up_cost?: number | string | null;
  unpriced_count?: number | null;
  updated_at: string;
}

/** Where a lot's committed unit physically stands, resolved by the backend out
 *  of the `equipment` and `tools` registries. Null when nothing holds it —
 *  unbinned, or binned in a cage. `kind` picks the deep-link param. */
interface Allocation {
  kind: 'equipment' | 'tool';
  instance_id: number;
  work_center_id: number;
  /** The bay inside the center. Null only for a machine placed at a center with
   *  no station, which the seed never does. */
  work_station_id: number | null;
  location: string;
}

/** One row of `GET /api/inventory-items`: a lot, pallet, reel or bin. */
interface LotRow {
  id: number;
  asset_id: number;
  quantity: number;
  quantity_allocated: number;
  quantity_available: number;
  license_plate_number: string | null;
  serial_number: string | null;
  supplier_lot_number: string | null;
  manufacture_date: string | null;
  expiration_date: string | null;
  parent_work_order_id: number | null;
  /** The cage lot this stock sits in, if assigned. */
  inventory_lot_id: number | null;
  /** The machine or tool the committed unit is installed at, if any. */
  allocated_to: Allocation | null;
}

/** Add form only — the detail view's Edit button owns updates. */
interface StockForm {
  assetId: number | null;
  quantity: string;
  quantity_allocated: string;
}

const EMPTY_FORM: StockForm = { assetId: null, quantity: '', quantity_allocated: '' };

const COLUMNS = ['asset', 'quantity', 'quantity_allocated', 'quantity_available', 'unit_value', 'total_value', 'procurement', 'updated_at'];

const COLUMN_LABELS: Record<string, string> = {
  asset: 'Asset',
  quantity: 'On Hand',
  quantity_allocated: 'Allocated',
  quantity_available: 'Available',
  unit_value: 'Unit Value',
  total_value: 'Net Value',
  procurement: 'Procurement',
  // Blank on purpose: the cells already read "Updated …", so the header only
  // repeated what every row says. The column stays.
  updated_at: '',
};

/** The Lots & Containers panel's columns. `cage_lot` is not a served field —
 *  it is resolved from the cage-lot catalog — and `allocated_to` is a served
 *  object, so both need a `renderCell` and a `sortValue`; the rest fall through
 *  to DataPage's default cell. */
const LOT_COLUMNS = ['cage_lot', 'allocated_to', 'license_plate_number', 'serial_number', 'supplier_lot_number', 'quantity', 'quantity_allocated', 'manufacture_date', 'expiration_date', 'parent_work_order_id'];

const LOT_COLUMN_LABELS: Record<string, string> = {
  cage_lot: 'Cage Lot',
  allocated_to: 'Allocated To',
  license_plate_number: 'License Plate',
  serial_number: 'Serial',
  supplier_lot_number: 'Supplier Lot',
  quantity: 'Qty',
  quantity_allocated: 'Allocated',
  manufacture_date: 'Mfg',
  expiration_date: 'Expires',
  parent_work_order_id: 'Work Order',
};

/** Where the link lands. A tool's `?tool=` opens its cabinet panel, which works
 *  out its own bay; a machine's chip only lights inside the drawer the station
 *  opens, so equipment names the station as well. */
const allocationHref = (a: Allocation): string =>
  a.kind === 'tool'
    ? `/work-centers/${a.work_center_id}?tool=${a.instance_id}`
    : `/work-centers/${a.work_center_id}?station=${a.work_station_id}&equipment=${a.instance_id}`;

/** The lot's committed unit as a link into the work-center map. Returns a node,
 *  so it must not pass through `renderValue`, which stringifies its arg. */
const allocationLink = (a: Allocation | null): React.ReactNode =>
  a == null ? <span className="text-[#52525b]">—</span> : (
    <button
      type="button"
      onClick={() => moduleNavigator.navigateTo(allocationHref(a))}
      className="text-left text-violet-400 hover:text-violet-300 transition-colors duration-150"
      title={`Open ${a.location} in the work-center map`}
    >
      {a.location}
    </button>
  );

/** `/inventory/{id}` — App switches on the first path segment only, so this page
 *  owns the sub-path, exactly as Assets owns `/asset/{id}`. */
const readInventoryId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'inventory' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

/** `/inventory/{id}/lots/{key}` → key (`'new'` or a lot id); null means the
 *  stock detail. Mirrors `parseItemKey` in XBomItem.tsx, and wins over
 *  `readInventoryId` in the render order below, which also parses this path. */
const parseLotKey = (): string | null => {
  const segs = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  const i = segs.indexOf('lots');
  return i >= 0 && segs[i + 1] ? segs[i + 1] : null;
};

/** `YYYY-MM-DDTHH:MM:SS` → the day. A shelf life is a date, not a moment. */
const dayOnly = (v: string | null | undefined): string | null => (v ? v.slice(0, 10) : null);

const inputClass = "w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]";
const labelClass = "block text-sm font-medium text-[#a1a1aa] mb-1";

/** Label/value row for the read-only detail view — mirrors a form grid cell. */
const DetailRow: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <div>
    <div className={labelClass}>{label}</div>
    <div className="text-sm text-[#e4e4e7] break-words">{children}</div>
  </div>
);

/** The bubble's text. The Procurement column sorts on this rather than on the
 *  raw key, because the column key (`procurement`) is not the served field
 *  (`procurement_type`) — DataPage's rule is that a column sorts on what it renders. */
const procurementLabel = (key: string) => PROCUREMENT_TYPES.find((t) => t.key === key)?.label ?? key;

const procurementBubble = (key: string) =>
  key ? (
    <LabelBubble label={procurementLabel(key)} color={PROCUREMENT_COLORS[key]} />
  ) : renderValue(null);

const Inventory: React.FC = () => {
  const [items, setItems] = useState<StockRow[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [searchQ, setSearchQ] = useState('');
  const [form, setForm] = useState<StockForm | null>(null);
  const [saving, setSaving] = useState(false);
  const [refreshKey, setRefreshKey] = useState(0);
  /** Every lot record, or null until the first fetch lands — a failed fetch
   *  must not read as "0 lots". Feeds the status strip's total, the detail's
   *  Lots panel and the lot page's open record. */
  const [allLots, setAllLots] = useState<LotRow[] | null>(null);
  /** Cage-lot catalog for the "Cage Lot" column and the lot page's picker. */
  const [cageLots, setCageLots] = useState<InventoryLot[]>([]);
  const { confirm: showConfirm } = useDialog();

  // The route carries which row is open — Back button and pasted URLs work.
  // App re-renders only when the module changes, so the page subscribes to
  // navigation and popstate itself (the XBomItem contract) to re-read the URL.
  const [deepLinkId, setDeepLinkId] = useState<number | null>(readInventoryId());
  /** The open lot record — `/inventory/{id}/lots/{key}` resolves here. */
  const [lotKey, setLotKey] = useState<string | null>(parseLotKey());

  useEffect(() => {
    const sync = () => { setDeepLinkId(readInventoryId()); setLotKey(parseLotKey()); };
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // Resolved from the fetched list, which carries the joined asset identity
  // that `GET /api/inventory/{id}` doesn't return.
  const detail = items.find((r) => r.id === deepLinkId) ?? null;

  // The lots behind the open row. `GET /api/inventory-items` takes no filter, so
  // this narrows client-side — the table is small and the house filters the same
  // way elsewhere.
  const lots = detail == null || allLots == null
    ? []
    : allLots.filter((l) => l.asset_id === detail.asset_id);

  // DataPage skips the first debounced search run, so the page fetches its own list.
  useEffect(() => {
    api.inventory.getAll()
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, []);

  // Every lot record: the status strip's total, the detail's Lots panel and the
  // lot page's open record all read it. Re-fetched after any write.
  useEffect(() => {
    let cancelled = false;
    api.inventoryItems.getAll()
      .then((data) => { if (!cancelled) setAllLots(Array.isArray(data) ? data : []); })
      .catch(() => {});
    return () => { cancelled = true; };
  }, [refreshKey]);

  // Cage-lot catalog for the detail's "Cage Lot" labels. Assignment changes
  // don't alter it — mount-only fetch.
  useEffect(() => {
    let cancelled = false;
    api.inventoryLots.getAll()
      .then((rows) => { if (!cancelled && Array.isArray(rows)) setCageLots(rows); })
      .catch(() => {});
    return () => { cancelled = true; };
  }, []);

  // Re-fetch after a create, an edit or a delete.
  useEffect(() => {
    if (refreshKey === 0) return;
    api.inventory.getAll()
      .then((data) => setItems(Array.isArray(data) ? data : []))
      .catch((err) => setError(err.message));
  }, [refreshKey]);

  // `GET /api/inventory` takes no `q`, so the search box narrows the rows already held.
  const visible = items.filter((r) =>
    !searchQ || `${r.asset_code} ${r.asset_name}`.toLowerCase().includes(searchQ.toLowerCase()),
  );

  // Status-strip figures — the whole inventory, not the search-narrowed view.
  // A missing cost contributes nothing rather than $0, so the total is a lower
  // bound whenever any row is unpriced or unvalued — the arrow says so.
  const unitsOnHand = items.reduce((n, r) => n + r.quantity, 0);
  const totalValue = items.reduce((sum, r) => {
    const unit = r.rolled_up_cost == null ? NaN : Number(r.rolled_up_cost);
    return Number.isFinite(unit) ? sum + unit * r.quantity : sum;
  }, 0);
  const unpriced = items.filter((r) => (r.unpriced_count ?? 0) > 0 || r.rolled_up_cost == null).length;

  const handleDelete = async (row: StockRow) => {
    try {
      await showConfirm({
        title: 'Delete Stock Item',
        message: `Remove the stock record for "${row.asset_code} — ${row.asset_name}"?`,
        infoMessage: 'The asset itself is not deleted, and neither are its lot records.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.inventory.delete(row.id);
      setRefreshKey((k) => k + 1);
    } catch {
      /* User cancelled */
    }
  };

  const handleBack = () => {
    setForm(null);
    setError(null);
    setRefreshKey((k) => k + 1);
    // Leave /inventory/{id} or the route effect above would immediately reopen it.
    if (readInventoryId() !== null) moduleNavigator.navigateTo('/inventory');
  };

  /** Leave a lot page for its stock row's detail view. */
  const handleLotBack = () => {
    setError(null);
    setRefreshKey((k) => k + 1);
    const id = readInventoryId();
    if (id != null) moduleNavigator.navigateTo(`/inventory/${id}`);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!form || form.assetId == null) return;
    setError(null);
    setSaving(true);
    const counts = {
      quantity: Number(form.quantity || 0),
      quantity_allocated: Number(form.quantity_allocated || 0),
    };
    try {
      await api.inventory.create({ asset_id: form.assetId, ...counts });
      setForm(null);
      setRefreshKey((k) => k + 1);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save the stock item');
    } finally {
      setSaving(false);
    }
  };

  const renderCell = (col: string, item: StockRow): React.ReactNode => {
    if (col === 'asset') {
      return <span className="font-medium text-[#fafafa]">{item.asset_code} — {item.asset_name}</span>;
    }
    if (col === 'procurement') return procurementBubble(item.procurement_type);
    if (col === 'updated_at') {
      return renderValue(formatAuditTimestamp(null, item.updated_at));
    }
    // A zero count reads as a red 0 — and the row goes dim (rowClassName below).
    if (col === 'quantity') {
      return <span className={item.quantity === 0 ? 'tabular-nums font-semibold text-red-400' : 'tabular-nums'}>{item.quantity}</span>;
    }
    // Allocated and available are the pair a Work Order checks before promising.
    if (col === 'quantity_allocated') {
      return <span className="tabular-nums text-[#a1a1aa]">{item.quantity_allocated}</span>;
    }
    // The detail's cost panel per row: unit value (lime) and what the on-hand
    // count is worth at it (green). A missing cost must not read as $0.
    if (col === 'unit_value') {
      return (
        <span className="tabular-nums text-xs text-[#a3e635]">
          {(item.unpriced_count ?? 0) > 0 && <LowerBoundArrow small />}
          {item.rolled_up_cost == null ? renderValue(null) : formatMoney(item.rolled_up_cost)}
        </span>
      );
    }
    if (col === 'total_value') {
      const unit = item.rolled_up_cost == null ? NaN : Number(item.rolled_up_cost);
      const total = Number.isFinite(unit) ? unit * item.quantity : null;
      return (
        <span className="tabular-nums text-xs text-[#34d399]">
          {(item.unpriced_count ?? 0) > 0 && <LowerBoundArrow small />}
          {total == null ? renderValue(null) : formatMoney(total)}
        </span>
      );
    }
    return item.quantity_available === 0
      ? <span className="tabular-nums font-semibold text-red-400">{item.quantity_available}</span>
      : <span className="tabular-nums text-[#34d399]">{item.quantity_available}</span>;
  };

  // The lot page (`/inventory/{id}/lots/{key}`) wins over the detail view —
  // that path parses as both, and the `/lots/{key}` suffix is the more specific
  // route.
  if (detail && lotKey != null) {
    return (
      <LotItem
        row={detail}
        lotKey={lotKey}
        allLots={allLots}
        cageLots={cageLots}
        onBack={handleLotBack}
        onSaved={() => setRefreshKey((k) => k + 1)}
      />
    );
  }

  if (detail) {
    return (
      <InventoryDetail
        row={detail}
        lots={lots}
        cageLots={cageLots}
        onBack={handleBack}
        onSaved={() => setRefreshKey((k) => k + 1)}
      />
    );
  }

  if (form) {
    return (
      <div className="p-6">
        <div className="flex items-center gap-4 mb-6">
          <button
            onClick={handleBack}
            className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150"
          >
            <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <path d="M19 12H5M12 19l-7-7 7-7" />
            </svg>
            Back to Inventory
          </button>
          <h2 className="text-xl font-semibold text-[#fafafa]">New Stock Item</h2>
        </div>

        {error && (
          <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
            {error}
          </div>
        )}

        <form onSubmit={handleSubmit} className="max-w-md space-y-4">
          <div>
            <label className={labelClass}>Asset *</label>
            <SearchSelect
              fetchQuery={(q) =>
                api.assets.getAll(q).then((data) => {
                  // One stock row per asset — offering an already-counted one
                  // only earns the API's 422.
                  const counted = new Set(items.map((r) => r.asset_id));
                  return (Array.isArray(data) ? data : [])
                    .filter((a: any) => !counted.has(a.id))
                    .slice(0, 20)
                    .map((a: any) => ({ id: a.id as number, label: `${a.assetCode} — ${a.name}` }));
                })
              }
              onSelect={(o) => setForm((p) => (p ? { ...p, assetId: o.id } : p))}
              placeholder="Search assets…"
            />
          </div>

          <div>
            <label className={labelClass}>Quantity on hand *</label>
            <input
              type="number"
              min={0}
              step={1}
              value={form.quantity}
              onChange={(e) => setForm((p) => (p ? { ...p, quantity: e.target.value } : p))}
              className={inputClass}
              required
            />
          </div>

          <div>
            <label className={labelClass}>Allocated to work orders</label>
            <input
              type="number"
              min={0}
              step={1}
              value={form.quantity_allocated}
              onChange={(e) => setForm((p) => (p ? { ...p, quantity_allocated: e.target.value } : p))}
              className={inputClass}
            />
            <p className="mt-1 text-xs text-[#71717a]">
              Reserved for active work orders, so two cannot promise the same stock. Must not exceed the on-hand count.
            </p>
          </div>

          <div className="flex justify-end gap-3">
            <button
              type="button"
              onClick={handleBack}
              disabled={saving}
              className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={saving || form.assetId == null}
              className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 hover:shadow-md hover:-translate-y-0.5 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed disabled:hover:translate-y-0 disabled:hover:shadow-none"
            >
              {saving ? 'Saving…' : 'Add'}
            </button>
          </div>
        </form>
      </div>
    );
  }

  return (
    <DataPage
      title="Inventory"
      addButtonLabel="Add Stock Item"
      onAddClick={() => { setError(null); setForm(EMPTY_FORM); }}
      loading={loading}
      error={error}
      emptyMessage={searchQ
        ? 'No stock items match your search.'
        : 'No stock items yet. Click "Add Stock Item" to count an asset.'}
      onSearch={setSearchQ}
      searchPlaceholder="Search by asset code or name…"
      columns={COLUMNS}
      columnLabels={COLUMN_LABELS}
      items={visible}
      headerPanel={!loading && !error ? (
        <div className="mb-4 rounded-lg border border-[#27272a] bg-[#1c1c1f] p-5">
          <div className="flex flex-wrap gap-x-10 gap-y-4">
            <div>
              <div className="text-[10px] uppercase text-[#71717a]">Total Inventory Value</div>
              <div className="text-3xl font-semibold text-[#34d399] mt-1">
                {unpriced > 0 && <LowerBoundArrow small sizeClass="w-[0.75em] h-[0.75em]" />}
                {formatMoney(totalValue)}
              </div>
              {unpriced > 0 && (
                <p className="text-xs text-[#a1a1aa] mt-2">{unpriced} unpriced — the real total can only grow</p>
              )}
            </div>
            <div>
              <div className="text-[10px] uppercase text-[#71717a]">Stock Items</div>
              <div className="text-2xl font-semibold text-[#e4e4e7] mt-1">{items.length}</div>
            </div>
            <div>
              <div className="text-[10px] uppercase text-[#71717a]">Units On Hand</div>
              <div className="text-2xl font-semibold text-[#e4e4e7] mt-1">{unitsOnHand}</div>
            </div>
            <div>
              <div className="text-[10px] uppercase text-[#71717a]">Lots</div>
              <div className="text-2xl font-semibold text-[#e4e4e7] mt-1">{allLots == null ? renderValue(null) : allLots.length}</div>
            </div>
          </div>
        </div>
      ) : undefined}
      renderCell={renderCell}
      sortValue={(item, col) => {
        if (col === 'asset') return `${item.asset_code} ${item.asset_name}`;
        if (col === 'procurement') return procurementLabel(item.procurement_type);
        // Value columns sort on served figures — the row carries no such field.
        const unit = item.rolled_up_cost == null ? null : Number(item.rolled_up_cost);
        if (col === 'unit_value') return unit;
        if (col === 'total_value') return unit == null ? null : unit * item.quantity;
        return undefined;
      }}
      // A row with nothing on hand is lowlighted — absence, not just a small number.
      rowClassName={(item: StockRow) => (item.quantity === 0 ? 'opacity-50' : '')}
      onRowClick={(item: StockRow) => {
        setError(null);
        // Push the route, so the URL and the browser's Back carry the open row;
        // the detail view resolves it from the list above.
        moduleNavigator.navigateTo(`/inventory/${item.id}`);
      }}
      onRowAction={(item) => (
        <button
          onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDelete(item as StockRow); }}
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

/**
 * Read-only view of one stock record with an Edit button, plus the lots behind
 * it — the XBomItem shape: a `DetailRow` grid that swaps to a form on Edit, the
 * Update button at the bottom of the page, and lot rows that deep-link to the
 * lot's spot on the cage floor plan.
 */
const InventoryDetail: React.FC<{
  row: StockRow;
  lots: LotRow[];
  cageLots: InventoryLot[];
  onBack: () => void;
  onSaved: () => void;
}> = ({ row, lots, cageLots, onBack, onSaved }) => {
  const [editing, setEditing] = useState(false);
  const [quantity, setQuantity] = useState(String(row.quantity));
  const [allocated, setAllocated] = useState(String(row.quantity_allocated));
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);

  // Back/forward between two rows re-targets in place: re-init and drop back to
  // read-only, so row B's numbers never show in row A's form.
  useEffect(() => {
    setQuantity(String(row.quantity));
    setAllocated(String(row.quantity_allocated));
    setEditing(false);
    setFormError(null);
  }, [row.id]);

  const handleCancel = () => {
    setQuantity(String(row.quantity));
    setAllocated(String(row.quantity_allocated));
    setEditing(false);
    setFormError(null);
  };

  const { confirm: showConfirm } = useDialog();

  /** Delete a lot from the panel's row action — Edit-gated, like the BOM page's.
   *  `onSaved` re-fetches, which drops the row and moves the panel's count. */
  const handleDeleteLot = async (l: LotRow) => {
    try {
      await showConfirm({
        title: 'Delete Lot Record',
        message: `Remove lot record #${l.id} for "${row.asset_code}"?`,
        infoMessage: l.inventory_lot_id != null ? 'Its cage-lot assignment is freed with it.' : 'This action cannot be undone.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.inventoryItems.delete(l.id);
      onSaved();
    } catch {
      /* User cancelled */
    }
  };

  const cageLotLabel = (id: number | null) => {
    if (id == null) return null;
    const c = cageLots.find((x) => x.id === id);
    return c ? `${c.cage_code} · ${c.lot_number}` : null;
  };

  /** The panel's columns that are not served fields. `undefined` falls through
   *  to DataPage's default cell, so the plain strings and counts need no entry. */
  const renderLotCell = (col: string, l: LotRow): React.ReactNode => {
    if (col === 'cage_lot') return renderValue(cageLotLabel(l.inventory_lot_id));
    if (col === 'allocated_to') return allocationLink(l.allocated_to);
    if (col === 'manufacture_date') return renderValue(dayOnly(l.manufacture_date));
    if (col === 'expiration_date') return renderValue(dayOnly(l.expiration_date));
    if (col === 'parent_work_order_id') return renderValue(l.parent_work_order_id);
    return undefined;
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormError(null);
    setSaving(true);
    try {
      await api.inventory.update(row.id, {
        quantity: Number(quantity || 0),
        quantity_allocated: Number(allocated || 0),
      });
      setEditing(false);
      onSaved();
      onBack();
    } catch (err: unknown) {
      setFormError(err instanceof Error ? err.message : 'Failed to save the counts');
    } finally {
      setSaving(false);
    }
  };

  const assetLabel = `${row.asset_code} — ${row.asset_name}`;
  // Same coercion as XBomItem's componentPrices: a missing cost must not read as $0.
  const unitCost = row.rolled_up_cost == null ? NaN : Number(row.rolled_up_cost);
  // The aside multiplies the cost by the count being typed, not the served one —
  // a Net Value that only moves after the save reads as a wrong answer beside
  // the field. `type="number"` yields '' for invalid input, so `|| 0` covers it.
  const shownQuantity = editing ? Number(quantity || 0) : row.quantity;

  return (
    <div className="p-6">
      <div className="flex items-center gap-4 mb-6">
        <button onClick={onBack} className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150">
          <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M19 12H5M12 19l-7-7 7-7" />
          </svg>
          Back to Inventory
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">
          {row.asset_code}
          <span className="text-violet-400"> | {row.asset_name}</span>
        </h2>
        {!editing && (
          <button
            type="button"
            onClick={() => setEditing(true)}
            className="ml-auto px-4 py-1.5 rounded-md border border-violet-500/50 text-sm font-medium text-violet-400 hover:bg-violet-500/10 hover:border-violet-500 transition-colors duration-150"
          >
            Edit
          </button>
        )}
      </div>

      {formError && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {formError}
        </div>
      )}

      <div className="flex flex-col md:flex-row items-start gap-6">
        <div className="min-w-0 flex-1">
          {/* `id` because the Update button sits at the bottom of the page, below
              the lots panel — outside this <form>. */}
          {editing ? (
            <form id="inventory-fields" onSubmit={handleSave} className="max-w-md space-y-4">
              <div>
                <label className={labelClass}>Quantity on hand *</label>
                <input type="number" min={0} step={1} value={quantity} onChange={(e) => setQuantity(e.target.value)} className={inputClass} required />
              </div>
              <div>
                <label className={labelClass}>Allocated to work orders</label>
                <input type="number" min={0} step={1} value={allocated} onChange={(e) => setAllocated(e.target.value)} className={inputClass} />
              </div>
            </form>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 gap-4 max-w-2xl">
              <DetailRow label="Asset">
                <button
                  type="button"
                  onClick={() => moduleNavigator.navigateTo(`/asset/${row.asset_id}`)}
                  className="text-left text-violet-400 hover:text-violet-300 transition-colors duration-150"
                  title={`Open ${row.asset_code}'s asset page`}
                >
                  {assetLabel}
                </button>
              </DetailRow>
              <DetailRow label="Procurement">{procurementBubble(row.procurement_type)}</DetailRow>
              <DetailRow label="On Hand">{row.quantity}</DetailRow>
              <DetailRow label="Allocated to Work Orders">{row.quantity_allocated}</DetailRow>
              <DetailRow label="Available to Promise">
                <span className="text-[#34d399]">{row.quantity_available}</span>
              </DetailRow>
              <DetailRow label="Last Counted">{formatAuditTimestamp(null, row.updated_at) ?? '—'}</DetailRow>
            </div>
          )}
        </div>

        {/* The asset's value — the same roll-up the Asset and BOM pages carry —
            plus what the on-hand count is worth at that value. */}
        <aside className="w-full md:w-72 shrink-0 rounded-lg border border-[#27272a] bg-[#1c1c1f] p-5">
          <h3 className="text-sm font-semibold text-[#e4e4e7]">Cost</h3>
          <div className="text-[10px] uppercase text-[#71717a] mt-4">Rolled-up Cost / Unit</div>
          <div className="text-3xl font-semibold text-[#34d399] mt-1">
            {(row.unpriced_count ?? 0) > 0 && <LowerBoundArrow small sizeClass="w-[0.75em] h-[0.75em]" />}
            {formatMoney(row.rolled_up_cost)}
          </div>
          {(row.unpriced_count ?? 0) > 0 && (
            <p className="text-xs text-[#a1a1aa] mt-2">
              {row.unpriced_count} unpriced — the real cost can only grow
            </p>
          )}
          <div className="text-[10px] uppercase text-[#71717a] mt-4">Net Value at Hand</div>
          <div className="text-2xl font-semibold text-[#34d399] mt-1">
            {(row.unpriced_count ?? 0) > 0 && <LowerBoundArrow small sizeClass="w-[0.75em] h-[0.75em]" />}
            {formatMoney(Number.isFinite(unitCost) ? unitCost * shownQuantity : null)}
          </div>
          <p className="text-xs text-[#71717a] mt-2">
            {shownQuantity} × {formatMoney(row.rolled_up_cost)} per unit
          </p>
        </aside>
      </div>

      {/* The physical stock behind the counts. Writes live on each lot's own page
          (`/inventory/{id}/lots/{lotId}`); Add and Delete appear only while
          editing — the same gate the BOM page puts on its items. */}
      <section className="mt-8">
        {lots.length > 0 && (
          <p className="text-xs text-[#71717a] mb-3">
            {lots.length} record{lots.length === 1 ? '' : 's'} covering {lots.reduce((n, l) => n + l.quantity, 0)} units.
          </p>
        )}
        {/* No `overflow-hidden` on the wrapper: it would make this a scrollport
            that never scrolls, and DataPage's sticky header would never pin. */}
        <div className="border border-[#27272a] rounded-lg">
          <DataPage
            title="Lots & Containers"
            loading={false}
            error={null}
            emptyMessage="No lot records for this asset — no stock on hand to track."
            columns={LOT_COLUMNS}
            columnLabels={LOT_COLUMN_LABELS}
            items={lots}
            renderCell={renderLotCell}
            // Both of these are resolved objects, not served scalars, so the raw
            // field is no basis for order — sort on the text the cell shows.
            sortValue={(l: LotRow, col: string) => {
              if (col === 'cage_lot') return cageLotLabel(l.inventory_lot_id);
              if (col === 'allocated_to') return l.allocated_to?.location ?? null;
              return undefined;
            }}
            // A row whose lot is assigned deep-links to its spot on the cage
            // floor plan; an unassigned row has no location to show. Mutations
            // stay behind Edit.
            onRowClick={(l: LotRow) => {
              if (l.inventory_lot_id != null) moduleNavigator.navigateTo(`/cages?lot=${l.inventory_lot_id}&item=${l.id}`);
            }}
            addButtonLabel={editing ? 'Add Lot' : undefined}
            onAddClick={editing ? () => moduleNavigator.navigateTo(`/inventory/${row.id}/lots/new`) : undefined}
            onRowAction={editing ? (l: LotRow) => (
              <button
                onClick={(e: React.MouseEvent) => { e.stopPropagation(); handleDeleteLot(l); }}
                className="inline-flex items-center justify-center w-7 h-7 rounded opacity-0 group-hover:opacity-100 transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500"
                title="Delete"
              >
                <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M3 6h18" />
                  <path d="M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6" />
                  <path d="M8 6V4a2 2 0 012-2h4a2 2 0 012 2v2" />
                </svg>
              </button>
            ) : undefined}
          />
        </div>
      </section>

      {/* `form=` because the button must sit below the lots panel, outside the
          fields' own <form> — and the panel's Add button would otherwise submit it. */}
      {editing && (
        <div className="mt-4 flex items-center gap-3">
          <button
            type="submit"
            form="inventory-fields"
            disabled={saving}
            className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {saving ? 'Updating…' : 'Update Inventory Item'}
          </button>
          <button
            type="button"
            onClick={handleCancel}
            disabled={saving}
            className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            Cancel
          </button>
        </div>
      )}
    </div>
  );
};

/** Lot form state — strings for inputs, `YYYY-MM-DD` dates. Empty strings are
 *  how the UI clears a field: the API treats present-but-empty as absent (and
 *  therefore null). */
interface LotForm {
  quantity: string;
  quantity_allocated: string;
  license_plate_number: string;
  serial_number: string;
  supplier_lot_number: string;
  manufacture_date: string;
  expiration_date: string;
  inventory_lot_id: number | null;
}

const EMPTY_LOT_FORM: LotForm = { quantity: '', quantity_allocated: '', license_plate_number: '', serial_number: '', supplier_lot_number: '', manufacture_date: '', expiration_date: '', inventory_lot_id: null };

const lotFormFromRow = (l: LotRow): LotForm => ({
  quantity: String(l.quantity),
  quantity_allocated: String(l.quantity_allocated),
  license_plate_number: l.license_plate_number ?? '',
  serial_number: l.serial_number ?? '',
  supplier_lot_number: l.supplier_lot_number ?? '',
  manufacture_date: dayOnly(l.manufacture_date) ?? '',
  expiration_date: dayOnly(l.expiration_date) ?? '',
  inventory_lot_id: l.inventory_lot_id,
});

/** The API requires both counts on a PUT and nulls absent fields, so the
 *  payload sends every form field; present-but-empty strings read as null. */
const lotPayload = (f: LotForm) => ({
  quantity: Number(f.quantity || 0),
  quantity_allocated: Number(f.quantity_allocated || 0),
  license_plate_number: f.license_plate_number.trim(),
  serial_number: f.serial_number.trim(),
  supplier_lot_number: f.supplier_lot_number.trim(),
  manufacture_date: f.manufacture_date,
  expiration_date: f.expiration_date,
  inventory_lot_id: f.inventory_lot_id,
});

/**
 * One lot record's own page — `/inventory/{id}/lots/{key}`. The XBomItemForm
 * shape: read-only by default with an Edit button top-right, Update saves and
 * stays here, and `lotKey === 'new'` opens the form to create.
 */
const LotItem: React.FC<{
  row: StockRow;
  /** `'new'`, or the lot id carried by the route. */
  lotKey: string;
  /** Null until the first fetch lands; the page waits on it. */
  allLots: LotRow[] | null;
  /** Cage-lot catalog for the picker and the read-only Cage Lot row. */
  cageLots: InventoryLot[];
  onBack: () => void;
  /** Refresh the parent's lists after a save. Navigation is this page's choice. */
  onSaved: () => void;
}> = ({ row, lotKey, allLots, cageLots, onBack, onSaved }) => {
  const [editing, setEditing] = useState(false);
  const [form, setForm] = useState<LotForm>(EMPTY_LOT_FORM);
  const [saving, setSaving] = useState(false);
  const [savedFlash, setSavedFlash] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);

  // 'new' creates. A numeric key that matches nothing opens the create form too
  // — the same conflation `/boms/{id}/items/{unknown}` makes.
  const lot = allLots != null && lotKey !== 'new'
    ? allLots.find((l) => l.id === Number(lotKey)) ?? null
    : null;

  // Back/forward between two lots re-targets in place: re-init and drop back to
  // read-only, so lot B's values never show in lot A's form. Keyed on the id, so
  // the re-fetch after a save cannot clobber an edit in progress.
  useEffect(() => {
    setForm(lot == null ? EMPTY_LOT_FORM : lotFormFromRow(lot));
    setEditing(lot == null);
    setFormError(null);
  }, [lot?.id]);

  const cageLotLabel = (id: number | null) => {
    if (id == null) return null;
    const c = cageLots.find((l) => l.id === id);
    return c ? `${c.cage_code} · ${c.lot_number}` : null;
  };

  /** Picker options: the whole cage-lot catalog — a cage lot can hold many
   *  lot records, so nothing is excluded; the search narrows the list. */
  const pickOptions = (q: string): Array<{ id: number; label: string; sublabel?: string }> => {
    return cageLots
      .filter((l) => !q || `${l.lot_number} ${l.cage_code ?? ''}`.toLowerCase().includes(q.toLowerCase()))
      .slice(0, 50)
      .map((l) => ({ id: l.id, label: l.lot_number, sublabel: l.cage_code }));
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormError(null);
    setSaving(true);
    const payload = lotPayload(form);
    try {
      if (lot) {
        await api.inventoryItems.update(lot.id, payload);
        // Stay on the page: the parent's re-fetch keeps `lot` fresh, so the
        // read-only view below shows the saved values.
        onSaved();
        setSaving(false);
        setEditing(false);
        setSavedFlash(true);
        setTimeout(() => setSavedFlash(false), 2000);
      } else {
        await api.inventoryItems.create({ ...payload, asset_id: row.asset_id });
        onSaved();
        onBack();
      }
    } catch (err: unknown) {
      setFormError(err instanceof Error ? err.message : 'Failed to save the lot record');
      setSaving(false);
    }
  };

  const handleCancel = () => {
    setForm(lot == null ? EMPTY_LOT_FORM : lotFormFromRow(lot));
    setEditing(false);
    setFormError(null);
  };

  if (allLots == null) {
    return (
      <div className="flex justify-center py-12">
        <div className="w-8 h-8 border-2 border-[#334155] border-t-violet-500 rounded-full animate-spin" />
      </div>
    );
  }

  return (
    <div className="p-6">
      <div className="flex items-center gap-4 mb-4">
        <button onClick={onBack} className="inline-flex items-center gap-1 text-sm text-[#a1a1aa] hover:text-violet-400 transition-colors duration-150">
          <svg xmlns="http://www.w3.org/2000/svg" className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <path d="M19 12H5M12 19l-7-7 7-7" />
          </svg>
          Back to {row.asset_code}
        </button>
        <h2 className="text-xl font-semibold text-[#fafafa]">
          {lot ? (editing ? 'Edit Lot' : 'Lot') : 'New Lot'}
          <span className="text-violet-400"> | {row.asset_code}</span>
        </h2>
        {!editing && lot != null && (
          <button
            type="button"
            onClick={() => { setForm(lotFormFromRow(lot)); setEditing(true); setFormError(null); }}
            className="ml-auto px-4 py-1.5 rounded-md border border-violet-500/50 text-sm font-medium text-violet-400 hover:bg-violet-500/10 hover:border-violet-500 transition-colors duration-150"
          >
            Edit
          </button>
        )}
      </div>

      {savedFlash && (
        <div className="p-4 border-l-2 border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#34d399] rounded-lg text-sm mb-4">
          ✓ Lot updated successfully!
        </div>
      )}

      {formError && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {formError}
        </div>
      )}

      {lot == null || editing ? (
        <form onSubmit={handleSave} className="max-w-2xl space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div>
              <label className={labelClass}>Quantity on hand *</label>
              <input type="number" min={0} step={1} value={form.quantity} onChange={(e) => setForm((p) => ({ ...p, quantity: e.target.value }))} className={inputClass} required />
            </div>
            <div>
              <label className={labelClass}>Allocated to work orders</label>
              <input type="number" min={0} step={1} value={form.quantity_allocated} onChange={(e) => setForm((p) => ({ ...p, quantity_allocated: e.target.value }))} className={inputClass} />
            </div>
            <div>
              <label className={labelClass}>License plate</label>
              <input type="text" value={form.license_plate_number} onChange={(e) => setForm((p) => ({ ...p, license_plate_number: e.target.value }))} className={inputClass} placeholder="Barcode/RFID on the tote, pallet, reel or bin" />
            </div>
            <div>
              <label className={labelClass}>Serial number</label>
              <input type="text" value={form.serial_number} onChange={(e) => setForm((p) => ({ ...p, serial_number: e.target.value }))} className={inputClass} />
            </div>
            <div>
              <label className={labelClass}>Supplier lot</label>
              <input type="text" value={form.supplier_lot_number} onChange={(e) => setForm((p) => ({ ...p, supplier_lot_number: e.target.value }))} className={inputClass} />
            </div>
            <div>
              <label className={labelClass}>Manufacture date</label>
              <input type="date" value={form.manufacture_date} onChange={(e) => setForm((p) => ({ ...p, manufacture_date: e.target.value }))} className={inputClass} />
            </div>
            <div>
              <label className={labelClass}>Expiration date</label>
              <input type="date" value={form.expiration_date} onChange={(e) => setForm((p) => ({ ...p, expiration_date: e.target.value }))} className={inputClass} />
            </div>
          </div>

          <div>
            <label className={labelClass}>Cage lot</label>
            <SearchSelect
              fetchQuery={(q) => Promise.resolve(pickOptions(q))}
              onSelect={(o) => setForm((p) => ({ ...p, inventory_lot_id: o.id }))}
              selectedLabel={form.inventory_lot_id != null ? cageLotLabel(form.inventory_lot_id) : null}
              onClear={form.inventory_lot_id != null ? () => setForm((p) => ({ ...p, inventory_lot_id: null })) : undefined}
              placeholder="Search cage lots…"
            />
            <p className="mt-1 text-xs text-[#71717a]">
              Every cage lot is offered — a cage lot can hold many lot records.
            </p>
          </div>

          <div className="flex items-center gap-3">
            <button
              type="submit"
              disabled={saving}
              className="inline-flex items-center gap-2 px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {saving ? 'Saving…' : lot ? 'Update Lot' : 'Add Lot'}
            </button>
            {/* Edit mode reverts to read-only; create mode has nothing to revert to. */}
            <button
              type="button"
              onClick={lot ? handleCancel : onBack}
              disabled={saving}
              className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {lot ? 'Cancel' : 'Back'}
            </button>
          </div>
        </form>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4 max-w-2xl">
          <DetailRow label="Asset">
            <button
              type="button"
              onClick={() => moduleNavigator.navigateTo(`/asset/${row.asset_id}`)}
              className="text-left text-violet-400 hover:text-violet-300 transition-colors duration-150"
              title={`Open ${row.asset_code}'s asset page`}
            >
              {`${row.asset_code} — ${row.asset_name}`}
            </button>
          </DetailRow>
          <DetailRow label="Cage Lot">{renderValue(cageLotLabel(lot.inventory_lot_id))}</DetailRow>
          <DetailRow label="Allocated To">{allocationLink(lot.allocated_to)}</DetailRow>
          <DetailRow label="License Plate">{renderValue(lot.license_plate_number)}</DetailRow>
          <DetailRow label="Serial Number">{renderValue(lot.serial_number)}</DetailRow>
          <DetailRow label="Supplier Lot">{renderValue(lot.supplier_lot_number)}</DetailRow>
          <DetailRow label="Quantity on Hand">{lot.quantity}</DetailRow>
          <DetailRow label="Allocated to Work Orders">{lot.quantity_allocated}</DetailRow>
          <DetailRow label="Available to Promise">
            <span className="text-[#34d399]">{lot.quantity_available}</span>
          </DetailRow>
          <DetailRow label="Work Order">{renderValue(lot.parent_work_order_id)}</DetailRow>
          <DetailRow label="Manufacture Date">{renderValue(dayOnly(lot.manufacture_date))}</DetailRow>
          <DetailRow label="Expiration Date">{renderValue(dayOnly(lot.expiration_date))}</DetailRow>
        </div>
      )}
    </div>
  );
};

export default Inventory;