import React, { useState, useEffect } from 'react';
import { ListTree } from 'lucide-react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import SearchSelect from '../components/SearchSelect';
import Tooltip from '../components/Tooltip';
import DataPage, { renderValue } from './DataPage';
import AddAssetWizard from './AddAssetWizard';
import AssetGenealogyTree from '../components/AssetGenealogyTree';
import { CATEGORY_MAP, EQUIPMENT_TAG } from '../constants/categoryMap';
import { STATUS_COLORS } from '../constants/statusColors';
import LabelBubble from '../components/LabelBubble';
import LowerBoundArrow from '../components/LowerBoundArrow';
import { ASSET_CATEGORIES, ASSET_STATUSES, statusesForCategory, PROCUREMENT_COLORS, PROCUREMENT_TYPES } from '../constants/assetOptions';
import { auditStamp, formatAuditTimestamp } from '../utils/relativeTime';
import { formatMoney } from '../utils/money';
import { lazy, Suspense } from 'react';

import { AssetFull } from '../types';
import AssetBoard from '../components/AssetBoard';

// Lazy-load CAD viewer to enable code splitting (three.js + wasm ~7.7 MB)
const CadViewer = lazy(() => import('../components/CadViewer'));

// /asset/{id} — a real route, so row clicks, the BOM list's tooltip and
// Back/Forward all agree on what is open. Mirrors parseBomRoute in BOMManagement:
// the first segment has to BE the module, or '/boms/9' parses as asset 9.
const readAssetId = (): number | null => {
  const segs = window.location.pathname.split('/').filter(Boolean);
  if (segs[0] !== 'asset') return null;
  const id = segs[1] ? Number(segs[1]) : NaN;
  return Number.isInteger(id) && id > 0 ? id : null;
};

const Assets: React.FC = () => {
  const [items, setItems] = useState<Record<string, unknown>[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showWizard, setShowWizard] = useState(false);
  const [editingAsset, setEditingAsset] = useState<AssetFull | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [searchQ, setSearchQ] = useState('');
  // /asset/{id} opens straight on that asset's read-only view; Edit flips it to the form.
  const [deepLinkId, setDeepLinkId] = useState<number | null>(readAssetId);
  // Which index view shows: the list, or the swimlane board (local, not a route).
  // Remembered across navigation and hard refresh, like sidebar-pinned.
  const [viewTab, setViewTab] = useState<'list' | 'swimlanes'>(() =>
    localStorage.getItem('assets-view-tab') === 'swimlanes' ? 'swimlanes' : 'list');

  // Keep the route in sync with the URL (back/forward + moduleNavigator).
  useEffect(() => {
    const sync = () => {
      const id = readAssetId();
      setDeepLinkId(id);
      // The route is authoritative: leaving /asset/{id} closes the form.
      if (id == null) setEditingAsset(null);
    };
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // Open the deep-linked asset's edit form, without waiting for the list.
  // Re-fetches only when the route names an asset other than the open form —
  // a genealogy name click re-targets the form to the new asset. Cancellation
  // is XBomItem's deep-link pattern: a resolve that lands after Back — or
  // after a newer row click — must not open a stale form.
  useEffect(() => {
    if (deepLinkId == null || editingAsset?.id === deepLinkId) return;
    let cancelled = false;
    api.assets.getById(deepLinkId)
      .then((data) => { if (!cancelled) setEditingAsset(data as AssetFull); })
      .catch((err) => {
        if (cancelled) return;
        setErrorMessage(`Failed to load asset: ${err.message}`);
        // Leave the failed route, so re-clicking the row is a real pathname
        // change that re-fires this effect; a same-path notify would no-op.
        moduleNavigator.navigateTo('/asset');
      });
    return () => { cancelled = true; };
  }, [deepLinkId, editingAsset]);

  // Re-fetches on search and when returning from the create or edit form.
  useEffect(() => {
    api.assets.getAll(searchQ)
      .then((data) => { setItems(Array.isArray(data) ? data : []); setLoading(false); })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, [searchQ, refreshKey]);

  const columns = ['assetCode', 'category', 'name', 'procurementType', 'status'];

  const handleBack = () => {
    setShowWizard(false);
    setEditingAsset(null);
    setRefreshKey(k => k + 1);
    setErrorMessage(null);
    // Leave /asset/{id} or the route effect above would immediately reopen it.
    if (readAssetId() !== null) moduleNavigator.navigateTo('/asset');
  };

  const handleRowClick = (item: Record<string, unknown>) => {
    setErrorMessage(null);
    const assetId = (item as any).id as number | undefined;
    if (!assetId) { setErrorMessage('Row missing id'); return; }
    // Push the route and let the effect above fetch + open the form, so the URL
    // and the browser's Back carry the edit instead of invisible component state.
    moduleNavigator.navigateTo(`/asset/${assetId}`);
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

  // Creating assets goes through the Add Asset wizard (docs/add-asset-wizard.md);
  // the flat form below is edit-only now.
  if (showWizard) {
    return <AddAssetWizard onBack={handleBack} />;
  }

  if (editingAsset) {
    return <AssetForm asset={editingAsset} onBack={handleBack} onUpdated={(a) => setEditingAsset(a)} />;
  }

  const renderAssetCell = (col: string, item: Record<string, unknown>) => {
    const value = item[col];
    if (col === 'id' || col === 'statusKey') return null;
    // Audit column: shows "Created X ago" or "Updated X ago" based on the most recent timestamp
    if (col === 'audit') {
      const label = formatAuditTimestamp(
        (item as any).created_at ?? (item as any).createdAt,
        (item as any).updated_at ?? (item as any).updatedAt,
      );
      // Grey: the audit trail should read quieter than the data columns.
      return label ? <span className="text-[#a1a1aa]">{label}</span> : { __delegate: true, col, item };
    }
    const strVal = String(value ?? '—');
    // Names run long enough to shove the rest of the row out of view.
    if (col === 'name') {
      return (
        <span title={strVal} className="inline-flex items-baseline gap-2">
          <span>{strVal.length > 35 ? `${strVal.slice(0, 35)}...` : strVal}</span>
          <span className="text-xs text-[#34d399]">{((item as any).unpricedCount ?? 0) > 0 && <LowerBoundArrow small />}{(item as any).rolledUpCost == null ? renderValue(null) : formatMoney((item as any).rolledUpCost)}</span>
        </span>
      );
    }
    // A violet file-tree marks assets that are some BOM's subject. Hover — or a
    // tap/Tab, which focus it — reveals the BOM's name and the link to it; the
    // marker itself carries no navigation action.
    if (col === 'assetCode') {
      const bomId = (item as any).bomId as number | null | undefined;
      const bomName = (item as any).bomName as string | null | undefined;
      if (!(item as any).hasBom || bomId == null) return <span>{strVal}</span>;
      const bomLabel = bomName ?? `BOM #${bomId}`;
      return (
        <span className="inline-flex items-center gap-1.5">
          <span>{strVal}</span>
          <Tooltip
            content={
              <button
                type="button"
                onClick={(e: React.MouseEvent) => { e.stopPropagation(); moduleNavigator.navigateTo(`/boms/${bomId}`); }}
                className="rounded text-violet-400 hover:text-violet-300 focus-visible:outline focus-visible:outline-2 focus-visible:outline-[#38bdf8]"
              >
                {bomLabel}
              </button>
            }
          >
            {/* Stopping propagation keeps the row's own click (edit) from firing
                when the marker is tapped to reveal the tooltip. */}
            <button
              type="button"
              aria-label={`Subject BOM: ${bomLabel}`}
              onClick={(e: React.MouseEvent) => { e.stopPropagation(); }}
              className="text-violet-400"
            >
              <ListTree className="w-3.5 h-3.5" />
            </button>
          </Tooltip>
        </span>
      );
    }
    // Category column: per-category colors from CATEGORY_MAP, use the human-readable label
    if (col === 'category' || col === 'Category') {
      const catKey = strVal.toLowerCase().replace(/[\s_-]+/g, '_');
      const cat = CATEGORY_MAP[catKey];
      // Equipment is a tag now, not a category (fix 2026-12-18): teal bubble next to the category's.
      const eq = (item as any).isEquipment === true;
      if (cat || eq) {
        return (
          <span className="inline-flex items-center gap-1.5">
            {cat && <LabelBubble label={cat.label} short={(item as any).categoryShort} color={cat} />}
            {eq && <LabelBubble label={EQUIPMENT_TAG.label} color={EQUIPMENT_TAG} />}
          </span>
        );
      }
      return <span>{strVal}</span>;
    }
    if (col === 'status' || col === 'Status') {
      const statusKey = (item as any).statusKey;
      const color = statusKey ? STATUS_COLORS[statusKey as keyof typeof STATUS_COLORS] : null;
      const label = ASSET_STATUSES.find(s => s.key === statusKey)?.label ?? strVal;
      return <LabelBubble label={label} short={(item as any).statusShort} color={color ?? undefined} />;
    }
    // Procurement-type: look up the label from PROCUREMENT_TYPES
    if (col === 'procurementType') {
      const ptKey = (item as any).procurementType ?? '';
      const ptLabel = PROCUREMENT_TYPES.find(pt => pt.key === ptKey)?.label ?? strVal;
      return <LabelBubble label={ptLabel} color={PROCUREMENT_COLORS[ptKey]} />;
    }
    // Sentinel: DataPage detects this and delegates to defaultRenderCell
    return { __delegate: true, col, item };
  };

  // Top-level view tabs (List | Swimlanes) — the wizard/detail views above never show them.
  const viewTabs = (
    <div className="flex items-center gap-6 border-b border-[#27272a] bg-[#18181b] px-6 pt-3">
      {([['list', 'List'], ['swimlanes', 'Swimlanes']] as const).map(([key, label]) => (
        <button
          key={key}
          type="button"
          onClick={() => { setViewTab(key); localStorage.setItem('assets-view-tab', key); }}
          className={`border-b-2 pb-2 text-sm font-medium transition-colors ${
            viewTab === key
              ? 'border-violet-400 text-[#fafafa]'
              : 'border-transparent text-[#a1a1aa] hover:text-[#e4e4e7]'
          }`}
        >
          {label}
        </button>
      ))}
    </div>
  );

  // The board is a sibling of the list below — same page, second tab.
  if (viewTab === 'swimlanes') {
    return (
      <>
        {viewTabs}
        <AssetBoard onChanged={() => setRefreshKey(k => k + 1)} />
      </>
    );
  }

  return (
    <>
      {viewTabs}
    <DataPage
      title="Assets"
      addButtonLabel="New Asset"
      onAddClick={() => setShowWizard(true)}
      onRowClick={handleRowClick}
      loading={loading}
      error={error}
      emptyMessage={searchQ ? 'No assets match your search.' : "No assets found. Click 'New Asset' to add one."}
      onSearch={setSearchQ}
      searchPlaceholder="Search by asset code or name…"
      columns={columns}
      columnLabels={{ assetCode: 'Asset-Code', procurementType: 'Procurement' }}
      sortValue={(item, col) => (col === 'audit' ? auditStamp(item) : undefined)}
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
    </>
  );
};

interface CadDrawingFile {
  name: string;
  size: number;
  base64: string;
}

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
  vendorId?: number;
  unitCost: string;
  productUrl: string;
  /** Newly staged replacement drawing; sent on submit, null keeps the stored one. */
  cadDrawing: CadDrawingFile | null;
}

// Matches AddAssetWizard: the backend allows a ~14 MiB JSON body for asset
// writes, which comfortably fits a 10 MiB file after base64 encoding.
const MAX_DRAWING_BYTES = 10 * 1024 * 1024;

// A Buy asset is pinned to this category/status pair — the backend answers 422
// for anything else, so Edit-Asset locks both fields instead of letting the
// user walk into that rejection. Make and Outsource stay free.
const BUY_CATEGORY = 'order_serialization';
const BUY_STATUS = 'planned_scheduled';

interface BomPanelProps {
  asset: AssetFull;
  /** The form's current state says this asset should own a BOM — advisory only. */
  wantsBom: boolean;
  /** Link/unlink exist only in edit mode — the read-only view stays inert. */
  editable: boolean;
}

/**
 * Right-hand column on Edit-Asset: the one BOM this asset is the subject of.
 * Rendered inside the shared Rolled-up Cost card, so this is a plain column —
 * the parent supplies the border and padding. An asset owns at most one BOM
 * (`uq_xboms_asset_id`), so the picker is hidden once one is attached and only
 * ever offers BOMs no asset has claimed. Unlinking clears `xboms.asset_id` —
 * the BOM itself stays, free to be claimed again.
 */
const BomPanel: React.FC<BomPanelProps> = ({ asset, wantsBom, editable }) => {
  const [boms, setBoms] = useState<Array<{ id: number; name: string; version: string; status: string; item_count?: number; rolled_up_cost?: number | string | null; unpriced_count?: number | null }>>([]);
  const [loading, setLoading] = useState(true);
  const [panelError, setPanelError] = useState<string | null>(null);
  const { confirm: showConfirm } = useDialog();

  const load = React.useCallback(() => {
    api.xboms.getAll()
      .then((data) => {
        setBoms((Array.isArray(data) ? data : []).filter((b: any) => b.asset_id === asset.id));
        setLoading(false);
      })
      .catch((err) => { setPanelError(err instanceof Error ? err.message : 'Failed to load BOMs'); setLoading(false); });
  }, [asset.id]);

  useEffect(() => { load(); }, [load]);

  /** Links or unlinks by sending the whole desired `asset_id` state. */
  const setLink = async (bomId: number, assetId: number | null) => {
    setPanelError(null);
    try {
      await api.xboms.update(bomId, { asset_id: assetId });
      load();
    } catch (err: unknown) {
      setPanelError(err instanceof Error ? err.message : 'Failed to update the BOM link');
    }
  };

  const handleUnlink = async (bom: { id: number; name: string }) => {
    try {
      await showConfirm({
        title: 'Unlink BOM',
        message: `Unlink "${bom.name}" from ${asset.assetCode}?`,
        infoMessage: 'The BOM is kept — only this asset link is removed.',
        confirmLabel: 'Unlink',
        confirmVariant: 'red',
        icon: 'warning',
      });
    } catch {
      return; // User cancelled
    }
    await setLink(bom.id, null);
  };

  return (
    <div className="min-w-0">
      <h3 className="text-sm font-semibold text-[#e4e4e7]">BOM</h3>
      <p className="text-xs text-[#71717a] mt-1 mb-3">
        The one BOM this asset is the subject of — an asset owns at most one.
        A purchased part usually has none; its datasheet and manuals stand in.
      </p>

      {panelError && <p className="mb-3 text-xs text-[#f87171]">{panelError}</p>}

      {loading ? (
        <p className="text-xs text-[#71717a] mb-3">Loading…</p>
      ) : boms.length === 0 ? (
        wantsBom ? (
          // Advisory, not a blocker: the save goes through either way.
          <p className="mb-3 text-xs text-[#fbbf24]">
            No BOM linked — a {asset.assetCode} past Draft/Design should have one before it reaches production.
          </p>
        ) : (
          <p className="text-xs text-[#71717a] mb-3">No BOM linked yet.</p>
        )
      ) : (
        <ul className="space-y-2 mb-3">
          {boms.map((b) => (
            <li key={b.id} className="flex items-center justify-between gap-2 rounded-md border border-[#3f3f46] bg-[#27272a] px-3 py-2">
              {/* The linked BOM is one click from its edit page; Unlink is a
                  sibling, so it never triggers this. */}
              <button
                type="button"
                onClick={() => moduleNavigator.navigateTo(`/boms/${b.id}`)}
                title={`Edit ${b.name}`}
                className="group/bom min-w-0 cursor-pointer text-left"
              >
                <span className="flex items-baseline justify-between gap-2">
                  <span className="min-w-0 truncate text-sm text-[#fafafa] group-hover/bom:text-violet-400" title={b.name}>{b.name}</span>
                  <span className="shrink-0 inline-flex items-baseline gap-2 text-xs">
                    <span className="text-[#a1a1aa]">{b.item_count ?? 0} items</span>
                  </span>
                </span>
                <span className="block text-xs text-[#71717a]">v{b.version} · {b.status}</span>
              </button>
              {editable && (
                <button
                  type="button"
                  onClick={() => handleUnlink(b)}
                  className="shrink-0 text-red-400 hover:text-red-500 transition-colors duration-150"
                  title="Unlink BOM"
                  aria-label="Unlink BOM"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M18 6 6 18" /><path d="m6 6 12 12" /></svg>
                </button>
              )}
            </li>
          ))}
        </ul>
      )}

      {/* One BOM per asset: the picker only exists while the asset is unlinked —
          the server narrows the pool to BOMs no asset has claimed. Edit mode only:
          linking mutates, and the read-only view stays inert. */}
      {boms.length === 0 && editable && (
        <SearchSelect
          fetchQuery={(q) => api.xboms.getAvailable(q).then((data) =>
            (Array.isArray(data) ? data : [])
              .slice(0, 20)
              .map((b: any) => ({ id: b.id as number, label: String(b.name), sublabel: `v${b.version}`, meta: `${b.item_count ?? 0} items` })),
          )}
          onSelect={(o) => setLink(o.id, asset.id)}
          onCreate={() => moduleNavigator.navigateTo(`/boms/new?asset_id=${asset.id}`)}
          createLabel="Create BOM"
          placeholder="Search unclaimed BOMs…"
        />
      )}
    </div>
  );
};

/** TOTAL/CAGED/NOT-CAGED counts for this asset, plus links to the cage floor
 *  plan and to the stock detail page. */
const AssetCageLotsPanel: React.FC<{ assetId: number }> = ({ assetId }) => {
  const [items, setItems] = useState<any[]>([]);
  const [stockRows, setStockRows] = useState<any[]>([]);
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    let cancelled = false;
    Promise.all([api.inventoryItems.getAll(), api.inventory.getAll()])
      .then(([itemRows, stockRowRows]) => {
        if (cancelled) return;
        setItems(Array.isArray(itemRows) ? itemRows : []);
        setStockRows(Array.isArray(stockRowRows) ? stockRowRows : []);
        setLoaded(true);
      })
      .catch(() => { if (!cancelled) setLoaded(true); });
    return () => { cancelled = true; };
  }, [assetId]);

  const assetItems = items.filter((r) => r.asset_id === assetId);
  const stockRow = stockRows.find((r) => r.asset_id === assetId) ?? null;
  const caged = assetItems.filter((r) => r.inventory_lot_id != null).length;

  return (
    <aside className="w-full min-w-0 rounded-lg border border-[#27272a] bg-[#1c1c1f] p-4">
      <div className="mb-3 flex items-center justify-between gap-2">
        <h3 className="text-sm font-semibold text-[#e4e4e7]">Inventory</h3>
        <button
          type="button"
          onClick={() => moduleNavigator.navigateTo('/cages')}
          className="text-xs text-violet-400 transition-colors hover:text-violet-300"
        >
          Open cage floor plan →
        </button>
      </div>
      {!loaded ? (
        <p className="text-xs text-[#71717a]">Loading…</p>
      ) : assetItems.length === 0 ? (
        <p className="text-xs text-[#71717a]">No inventory items yet.</p>
      ) : (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-[#a1a1aa]">
          <span>Total <span className="font-semibold tabular-nums text-[#fafafa]">{assetItems.length}</span></span>
          <span>Caged <span className="font-semibold tabular-nums text-[#fafafa]">{caged}</span></span>
          <span>Not caged <span className="font-semibold tabular-nums text-[#fafafa]">{assetItems.length - caged}</span></span>
          {stockRow && (
            <button
              type="button"
              onClick={() => moduleNavigator.navigateTo(`/inventory/${stockRow.id}`)}
              className="text-xs text-violet-400 transition-colors hover:text-violet-300"
            >
              View inventory items →
            </button>
          )}
        </div>
      )}
    </aside>
  );
};

/** Label/value row for the read-only detail view — mirrors a form grid cell. */
const DetailRow: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <div>
    <div className="block text-sm font-medium text-[#a1a1aa] mb-1">{label}</div>
    <div className="text-sm text-[#e4e4e7] break-words">{children}</div>
  </div>
);

/**
 * Read-only view of the asset's fields: the edit form's grid mirrored as
 * label/value rows, stored keys resolved to display labels. The right column
 * (cost card, BOM panel, genealogy) is shared with edit mode — only the left
 * column swaps.
 */
const AssetDetailView: React.FC<{
  asset: AssetFull;
  uoms: Array<{ id: number; code: string; name: string }>;
  vendors: Array<{ id: number; name: string }>;
  versions: Array<{ id: number; label: string }>;
}> = ({ asset, uoms, vendors, versions }) => {
  const [showCadViewer, setShowCadViewer] = useState(false);
  const ptKey = asset.procurementType ?? '';
  const isBuy = ptKey.toLowerCase() === 'buy';
  const isMake = ptKey.toLowerCase() === 'make';
  const categoryLabel = ASSET_CATEGORIES.find(c => c.key === asset.category)?.label ?? (asset.category || '—');
  const statusLabel = ASSET_STATUSES.find(s => s.key === asset.statusKey)?.label ?? (asset.statusKey || '—');
  const ptLabel = PROCUREMENT_TYPES.find(pt => pt.key === ptKey.toLowerCase())?.label ?? (ptKey || '—');
  const uom = uoms.find(u => u.id === asset.unitOfMeasureId);
  const vendor = vendors.find(v => v.id === asset.vendorId);
  const version = versions.find(v => v.id === asset.versionId);
  // Same bubbles + colors as the list page's Category/Status/Procurement columns.
  const cat = CATEGORY_MAP[(asset.category ?? '').toLowerCase().replace(/[\s_-]+/g, '_')];
  const statusColor = asset.statusKey ? STATUS_COLORS[asset.statusKey as keyof typeof STATUS_COLORS] : null;

  return (
    <div className="min-w-0">
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <DetailRow label="Asset Code">{asset.assetCode || '—'}</DetailRow>
        <DetailRow label="Name">{asset.name || '—'}</DetailRow>
        <DetailRow label="Category">
          <span className="inline-flex flex-wrap items-center gap-2">
            {cat ? <LabelBubble label={cat.label} short={(asset as any).categoryShort} color={cat} /> : categoryLabel}
            {asset.isEquipment && <LabelBubble label={EQUIPMENT_TAG.label} color={EQUIPMENT_TAG} />}
          </span>
        </DetailRow>
        <DetailRow label="Status">
          <LabelBubble label={statusLabel} short={(asset as any).statusShort} color={statusColor ?? undefined} />
        </DetailRow>
        <DetailRow label="Procurement Type">
          <LabelBubble label={ptLabel} color={PROCUREMENT_COLORS[ptKey]} />
        </DetailRow>
        <DetailRow label="Unit of Measure">{uom ? `${uom.code} — ${uom.name}` : '—'}</DetailRow>
        <DetailRow label="Weight">{asset.weight != null ? String(asset.weight) : '—'}</DetailRow>
        <DetailRow label="Dimensions">{asset.dimensions || '—'}</DetailRow>
        {isBuy && (
          <>
            <DetailRow label="Vendor">{asset.vendorId == null ? '— None —' : (vendor?.name ?? '—')}</DetailRow>
            <DetailRow label="Product URL">
              {asset.productUrl ? (
                <a href={asset.productUrl} target="_blank" rel="noreferrer" className="text-violet-400 hover:text-violet-300 break-all">
                  {asset.productUrl}
                </a>
              ) : '—'}
            </DetailRow>
          </>
        )}
        <DetailRow label="Unit Cost (USD)">{asset.unitCost != null ? String(asset.unitCost) : '—'}</DetailRow>
        <DetailRow label="Asset Version">{asset.versionId == null ? '— None —' : (version?.label ?? '—')}</DetailRow>
      </div>
      <div className="mt-4">
        <DetailRow label="Description">
          <span className="whitespace-pre-wrap">{asset.description || '—'}</span>
        </DetailRow>
      </div>
      {/* CAD drawing — show for any asset with a drawing, not just Make assets. */}
      {asset.cadDrawingFilename && (
        <div className="mt-4">
          <DetailRow label="CAD Drawing">
            <span className="inline-flex items-baseline gap-2 min-w-0">
              <span className="truncate">{asset.cadDrawingFilename}</span>
              <button
                onClick={() => setShowCadViewer(true)}
                className="shrink-0 text-xs text-violet-400 hover:text-violet-300"
              >
                View 3D
              </button>
              <a href={`/api/assets/${asset.id}/drawing`} className="shrink-0 text-xs text-violet-400 hover:text-violet-300">
                Download
              </a>
            </span>
          </DetailRow>
        </div>
      )}

      {/* CAD Viewer modal — lazy-loaded, renders on demand */}
      {showCadViewer && (
        <Suspense fallback={<div className="fixed inset-0 z-50 flex items-center justify-center bg-black bg-opacity-75"><div className="text-white">Loading viewer...</div></div>}>
          <CadViewer
            assetId={asset.id}
            assetCode={asset.assetCode}
            assetName={asset.name}
            assetDescription={asset.description}
            assetCategory={asset.category}
            onClose={() => setShowCadViewer(false)}
          />
        </Suspense>
      )}
    </div>
  );
};

interface AssetFormProps {
  asset: AssetFull;
  onBack: () => void;
  /** Fresh server row after a successful update — keeps view, header and cost card in sync. */
  onUpdated: (asset: AssetFull) => void;
}

/**
 * Read-only detail view of an existing asset; Edit flips the left column to
 * the edit form in place. Creating assets goes through AddAssetWizard.
 */
const AssetForm: React.FC<AssetFormProps> = ({ asset, onBack, onUpdated }) => {
  const [categories, setCategories] = useState<Array<{ key: string; label: string }>>(ASSET_CATEGORIES);
  const [statuses, setStatuses] = useState<Array<{ key: string; label: string }>>([]);
  const [uoms, setUoms] = useState<Array<{ id: number; code: string; name: string }>>([]);
  const [procurementTypes, setProcurementTypes] = useState<Array<{ key: string; label: string }>>(PROCUREMENT_TYPES);
  const [vendors, setVendors] = useState<Array<{ id: number; name: string }>>([]);
  const [versions, setVersions] = useState<Array<{ id: number; label: string }>>([]);
  const drawingFileRef = React.useRef<HTMLInputElement>(null);
  const [drawingError, setDrawingError] = useState<string | null>(null);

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

  // Fetch vendor + asset-version options (both endpoints serialize snake_case:
  // vendors carry vendor_name; asset versions carry version_string/format_type)
  useEffect(() => {
    api.vendors.getAll().then((data) => {
      setVendors(data.map((v: any) => ({ id: v.id, name: v.vendor_name })));
    }).catch(() => {});
    api.assetVersions.getAll().then((data) => {
      setVersions(data.map((av: any) => ({
        id: av.id,
        label: av.format_type ? `${av.version_string} (${av.format_type})` : String(av.version_string),
      })));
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
    vendorId: undefined,
    unitCost: '',
    productUrl: '',
    cadDrawing: null,
  });
  const [submitting, setSubmitting] = useState(false);
  const [success, setSuccess] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Read-only is the default — a row click lands here; Edit flips to the form.
  const [editing, setEditing] = useState(false);

  // Categories are pre-populated from constants; only fetch statuses if API succeeds.

  // A re-targeted asset (genealogy name click, deep link) always opens read-only.
  useEffect(() => { setEditing(false); }, [asset.id]);

  // Initialize form from the existing asset
  const initFromAsset = (a: AssetFull) => {
    // API returns category/status/statusKey in camelCase
    isFormPopulating.current = true;
    // A Buy asset's pair is forced, overriding whatever the row holds.
    const isBuy = ((a as any).procurementType ?? '').toLowerCase() === 'buy';
    const cat = isBuy ? BUY_CATEGORY : ((a as any).category ?? '');
    setForm({
      assetCode: a.assetCode,
      name: a.name,
      category: cat,
      status: isBuy ? BUY_STATUS : (a.statusKey ?? ''),
      description: a.description ?? '',
      uomId: (a as any).unitOfMeasureId ?? 1,
      procurementType: ((a as any).procurementType ?? '').toLowerCase(),
      weight: a.weight != null ? String(a.weight) : '',
      dimensions: a.dimensions ?? '',
      vendorId: a.vendorId,
      unitCost: a.unitCost != null ? String(a.unitCost) : '',
      productUrl: a.productUrl ?? '',
      cadDrawing: null,
    });
    isFormPopulating.current = false;
    // Use hardcoded statuses filtered by category (matches backend behavior).
    if (cat) {
      setStatuses(statusesForCategory(cat));
    }
  };

  useEffect(() => {
    if (asset) initFromAsset(asset);
  }, [asset]);

  // Cancel: drop unsaved changes, the staged drawing and any error, back to read-only.
  const handleCancel = () => {
    initFromAsset(asset);
    setEditing(false);
    setError(null);
    clearDrawing();
  };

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

  // Switching to Buy pins the category/status pair. Switching away leaves the
  // current values in place so Make/Outsource stay free to choose.
  const handleProcurementTypeChange = (pt: string) => {
    if (pt !== 'buy') {
      setForm((prev) => ({ ...prev, procurementType: pt }));
      return;
    }
    setForm((prev) => ({ ...prev, procurementType: pt, category: BUY_CATEGORY, status: BUY_STATUS }));
    setStatuses(statusesForCategory(BUY_CATEGORY));
  };

  // ── CAD drawing replacement (same base64 flow as AddAssetWizard) ──
  const handleDrawingFile = (file: File | undefined) => {
    setDrawingError(null);
    if (!file) return;
    if (file.size > MAX_DRAWING_BYTES) {
      setDrawingError(`File is too large. Maximum is ${MAX_DRAWING_BYTES / (1024 * 1024)} MiB.`);
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const dataUrl = String(reader.result ?? '');
      const base64 = dataUrl.includes(',') ? dataUrl.split(',')[1] : dataUrl;
      setForm((p) => ({ ...p, cadDrawing: { name: file.name, size: file.size, base64 } }));
    };
    reader.onerror = () => setDrawingError('Failed to read the selected file.');
    reader.readAsDataURL(file);
  };

  const clearDrawing = () => {
    setForm((p) => ({ ...p, cadDrawing: null }));
    setDrawingError(null);
    if (drawingFileRef.current) drawingFileRef.current.value = '';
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
      // The PUT handler treats a missing key as "unchanged", so optional fields
      // are only sent when they have a value (the API cannot clear them).
      if (form.unitCost.trim()) payload.unitCost = form.unitCost.trim();
      if (form.productUrl.trim()) payload.productUrl = form.productUrl.trim();
      if (form.vendorId != null) payload.vendorId = form.vendorId;
      if (form.cadDrawing) {
        payload.cadDrawing = form.cadDrawing.base64;
        payload.cadDrawingFilename = form.cadDrawing.name;
      }

      // PUT's vendor guard only catches explicit nulls; enforce Buy here (Outsource's vendor field is hidden).
      if (form.procurementType === 'buy' && (form.vendorId ?? asset.vendorId) == null) {
        setError('Vendor is required when procurement type is Buy.');
        return;
      }

      const updated = await api.assets.update(asset.id, payload);
      // Stay on the page: refetch for server-normalized values; if the refetch fails,
      // the PUT's own row (spread over the stale prop) keeps saved values winning.
      const fresh = await api.assets.getById(asset.id).catch(() => null);
      onUpdated({ ...asset, ...((fresh as AssetFull) ?? (updated as AssetFull)) });
      setEditing(false);
      setSuccess(true);
      setTimeout(() => setSuccess(false), 2000);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save asset');
    } finally {
      setSubmitting(false);
    }
  };

  const inputClass = "w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]";
  const labelClass = "block text-sm font-medium text-[#a1a1aa] mb-1";
  const requiredLabel = (label: string) => label === 'Asset Code' || label === 'Name' ? `${label} *` : label;

  // Mirrors the old backend guard, which used to 422 this save: an asset past
  // Draft/Design should own a BOM. Buy assets are exempt — they start life in
  // ordering, never pass through design, and legitimately have no BOM.
  const wantsBom = form.procurementType !== 'buy'
    && form.status !== ''
    && form.status !== 'design_draft'
    && form.status !== 'design_under_review';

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
        <h2 className="text-xl font-semibold text-[#fafafa]">
          {editing ? 'Edit Asset' : 'Asset'}{asset.name && <span className="text-violet-400"> | {asset.name}</span>}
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

      {/* Success message */}
      {success && (
        <div className="p-4 border-l-2 border-[#10b981] bg-[rgba(16,185,129,0.06)] text-[#34d399] rounded-lg text-sm mb-4">
          ✓ Asset updated successfully!
        </div>
      )}

      {/* Error message */}
      {error && (
        <div className="p-4 border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] text-[#f87171] rounded-lg text-sm mb-4">
          {error}
        </div>
      )}

      {/* Form fields left, linked BOM right — equal halves at lg */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 lg:items-start">
      {editing ? (
      <form onSubmit={handleSubmit} className="min-w-0">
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
              className={`${inputClass} ${form.procurementType === 'buy' ? 'opacity-60 cursor-not-allowed' : ''}`}
              disabled={form.procurementType === 'buy'}
              title={form.procurementType === 'buy' ? 'Fixed for Buy assets.' : undefined}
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
              className={`${inputClass} ${form.procurementType === 'buy' ? 'opacity-60 cursor-not-allowed' : ''}`}
              disabled={!form.category || form.procurementType === 'buy'}
              title={form.procurementType === 'buy' ? 'Fixed for Buy assets.' : undefined}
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
              onChange={(e) => handleProcurementTypeChange(e.target.value)}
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

          {/* Buy-only fields — adjacent in DOM order so the 2-column grid
              renders them side by side on one row */}
          {form.procurementType === 'buy' && (
            <>
              <div>
                <label className={labelClass}>Vendor</label>
                <select
                  value={form.vendorId ?? ''}
                  onChange={(e) => setForm((prev) => ({ ...prev, vendorId: e.target.value ? Number(e.target.value) : undefined }))}
                  className={inputClass}
                >
                  <option value="">{asset.vendorId == null ? '— None —' : '— Keep current —'}</option>
                  {vendors.map((v) => (
                    <option key={v.id} value={v.id}>{v.name}</option>
                  ))}
                </select>
              </div>
              <div>
                <label className={labelClass}>Product URL</label>
                <input
                  type="url"
                  value={form.productUrl}
                  onChange={(e) => handleChange('productUrl', e.target.value)}
                  placeholder="Vendor product link"
                  className={inputClass}
                />
              </div>
            </>
          )}

          {/* Unit Cost — step="any": stored DECIMAL(20,10) costs can exceed 2 decimals,
              and a step-mismatched input silently blocks the whole form's submit */}
          <div>
            <label className={labelClass}>Unit Cost (USD)</label>
            <input
              type="number"
              step="any"
              min="0"
              value={form.unitCost}
              onChange={(e) => handleChange('unitCost', e.target.value)}
              placeholder="e.g. 12.99"
              className={inputClass}
            />
          </div>

          {/* Asset Version — frozen textbox for now; gets its own UI later */}
          <div>
            <label className={labelClass}>Asset Version</label>
            <input
              type="text"
              value={versions.find((v) => v.id === asset.versionId)?.label ?? ''}
              placeholder={asset.versionId == null ? '— None —' : ''}
              disabled
              className={`${inputClass} opacity-60 cursor-not-allowed`}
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

        {/* CAD drawing — Make assets only; shows the stored file, or stages a replacement */}
        {form.procurementType === 'make' && <div className="mt-4">
          <label className={labelClass}>CAD Drawing</label>
          <input
            ref={drawingFileRef}
            type="file"
            className="hidden"
            onChange={(e) => handleDrawingFile(e.target.files?.[0])}
          />
          {form.cadDrawing ? (
            <div className="flex items-center justify-between gap-3 p-3 rounded-md border border-[#3f3f46] bg-[#27272a]">
              <div className="min-w-0">
                <div className="text-sm text-[#fafafa] truncate">{form.cadDrawing.name}</div>
                <div className="text-xs text-[#71717a]">
                  {asset.cadDrawingFilename
                    ? `New file — replaces "${asset.cadDrawingFilename}" when you save`
                    : 'New file — saved with the asset'}
                </div>
              </div>
              <button
                type="button"
                onClick={clearDrawing}
                className="shrink-0 px-3 py-1.5 rounded-md border border-[#3f3f46] text-sm text-[#a1a1aa] hover:text-[#f87171] hover:border-[#f87171]/50 transition-colors duration-150"
              >
                Undo
              </button>
            </div>
          ) : asset.cadDrawingFilename ? (
            <div className="flex items-center justify-between gap-3 p-3 rounded-md border border-[#3f3f46] bg-[#27272a]">
              <div className="min-w-0">
                <div className="text-sm text-[#fafafa] truncate">{asset.cadDrawingFilename}</div>
                <a
                  href={`/api/assets/${asset.id}/drawing`}
                  className="text-xs text-violet-400 hover:text-violet-300"
                >
                  Download current drawing
                </a>
              </div>
              <button
                type="button"
                onClick={() => drawingFileRef.current?.click()}
                className="shrink-0 px-3 py-1.5 rounded-md border border-[#3f3f46] text-sm text-[#a1a1aa] hover:text-violet-400 hover:border-violet-500 transition-colors duration-150"
              >
                Replace…
              </button>
            </div>
          ) : (
            <button
              type="button"
              onClick={() => drawingFileRef.current?.click()}
              className="w-full px-3 py-2 rounded-md border border-dashed border-[#3f3f46] text-sm text-[#a1a1aa] hover:text-violet-400 hover:border-violet-500 transition-colors duration-150"
            >
              Upload CAD drawing (max 10 MiB)
            </button>
          )}
          {drawingError && <p className="mt-1 text-xs text-[#f87171]">{drawingError}</p>}
        </div>}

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
                Updating...
              </>
            ) : (
              'Update Asset'
            )}
          </button>
          <button
            type="button"
            onClick={handleCancel}
            disabled={submitting}
            className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            Cancel
          </button>
        </div>
      </form>
      ) : (
      <AssetDetailView asset={asset} uoms={uoms} vendors={vendors} versions={versions} />
      )}
      <div className="space-y-6">
        {/* One card, two columns: what the asset costs, and the BOM that drives it. */}
        <aside className="min-w-0 rounded-lg border border-[#27272a] bg-[#1c1c1f] p-4">
          <div className="grid grid-cols-2 items-start gap-4">
            <div className="min-w-0">
              <h3 className="text-sm font-semibold text-[#e4e4e7]">Rolled-up Cost</h3>
              <div className="text-3xl font-semibold text-[#34d399] mt-4">
                {(asset.unpricedCount ?? 0) > 0 && <LowerBoundArrow small sizeClass="w-[0.75em] h-[0.75em]" />}{formatMoney(asset.rolledUpCost)}
                {/* "/ unit" = this figure is the cost of ONE unit of the asset. Hidden
                    when there is no value, so it never reads "— / unit". */}
                {asset.rolledUpCost != null && (
                  <span className="ml-1.5 align-baseline text-sm font-normal text-[#71717a]">/ unit</span>
                )}
              </div>
              {(asset.unpricedCount ?? 0) > 0 && (
                <p className="text-xs text-[#a1a1aa] mt-2">
                  {asset.unpricedCount} unpriced — the real cost can only grow
                </p>
              )}
            </div>
            <BomPanel asset={asset} wantsBom={wantsBom} editable={editing} />
          </div>
        </aside>
        <AssetGenealogyTree rootId={asset.id} />
        <AssetCageLotsPanel assetId={asset.id} />
      </div>
      </div>
    </div>
  );
};

export default Assets;
