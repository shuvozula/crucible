import React, { useEffect, useMemo, useState } from 'react';
import { ChevronRight } from 'lucide-react';
import QRCode from 'react-qr-code';
import { api, moduleNavigator } from '../services/api';
import SideDrawer, { PanelField } from '../components/SideDrawer';
import { formatAuditTimestamp } from '../utils/relativeTime';
import { useDialog } from '../components/dialog';
import type { Asset, Equipment, InventoryLot, WorkCenter, WorkStation } from '../types';

/**
 * Equipment registry (Settings → Equipment, spec 2026-12-24). The Tools page's
 * shape: one group per machine type — the type IS an asset, so its name heads
 * the group and links to /asset/{id} — expanding to the physical instances.
 * Several instances of one type is the point, not the exception: a grinder that
 * deburrs in one center and grinds in another is two rows, and the accordion is
 * where that reads. `/equipment/{id}` opens one instance's drawer;
 * `?type={asset_id}` persists the expanded group so Back restores it.
 */

/** `/equipment/{id}` opens one instance's drawer; the bare path is just the list. */
const readEquipmentId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'equipment' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

/** `?type={asset_id}` — the expanded accordion group, stamped like Tools'. */
const readTypeParam = (): number | null => {
  const raw = new URLSearchParams(window.location.search).get('type');
  if (raw == null) return null;
  const id = Number(raw);
  return Number.isInteger(id) && id > 0 ? id : null;
};

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';

const assetLinkClass = 'text-left text-violet-400 transition-colors duration-150 hover:text-violet-300';

const Equipment: React.FC = () => {
  const { openDialog } = useDialog();
  const [equipment, setEquipment] = useState<Equipment[]>([]);
  const [centers, setCenters] = useState<WorkCenter[]>([]);
  const [stations, setStations] = useState<WorkStation[]>([]);
  /** isEquipment-flagged assets — the New-Equipment machine-type picker. */
  const [machineTypes, setMachineTypes] = useState<Asset[]>([]);
  /** Cage lots — an unplaced machine has to name the bin it stands in. */
  const [cageLots, setCageLots] = useState<InventoryLot[]>([]);
  const [equipmentId, setEquipmentId] = useState<number | null>(readEquipmentId);
  const [expandedType, setExpandedType] = useState<number | null>(readTypeParam);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  /** Bumped after a create — the list loads once, so a new row needs a refetch. */
  const [refreshKey, setRefreshKey] = useState(0);
  /** Client-side: the whole registry is already in memory, so no debounce and
   *  no refetch — DataPage debounces only because it can hand the query back. */
  const [searchQ, setSearchQ] = useState('');

  // Route sync — back/forward and moduleNavigator navigation (WorkOrders precedent).
  useEffect(() => {
    const sync = () => setEquipmentId(readEquipmentId());
    window.addEventListener('popstate', sync);
    const unsubscribe = moduleNavigator.subscribe(sync);
    return () => {
      window.removeEventListener('popstate', sync);
      unsubscribe();
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    // Centers, stations, machine types and cage lots back the placement labels,
    // the Location and Cage-lot selects and the type picker; failed fetches
    // degrade to bare id references / an empty picker, so the equipment
    // themselves still load.
    Promise.all([
      api.equipment.getAll(),
      api.workCenters.getAll().catch(() => []),
      api.assets.getAll().catch(() => []),
      api.inventoryLots.getAll().catch(() => []),
    ])
      .then(async ([rows, centerRows, assetRows, lotRows]) => {
        if (cancelled) return;
        setEquipment(Array.isArray(rows) ? rows : []);
        const centerList = Array.isArray(centerRows) ? centerRows : [];
        setCenters(centerList);
        setMachineTypes(Array.isArray(assetRows) ? (assetRows as Asset[]).filter((a) => a.isEquipment) : []);
        setCageLots(Array.isArray(lotRows) ? (lotRows as InventoryLot[]) : []);
        // workStations has no unfiltered getAll — station names come per center.
        const perCenter = await Promise.all(
          centerList.map((c) => api.workStations.getByCenter(c.id).catch(() => [] as WorkStation[])),
        );
        if (!cancelled) setStations(perCenter.flat());
      })
      .catch((e) => {
        if (!cancelled) setError(e instanceof Error ? e.message : 'Failed to load equipment');
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshKey]);

  // Unfiltered on purpose: `/equipment/{id}` must still open its drawer under an
  // active search, the same way `/tools/{id}` does.
  const instance = equipmentId != null ? (equipment.find((e) => e.id === equipmentId) ?? null) : null;
  const audit = instance ? formatAuditTimestamp(instance.created_at, instance.updated_at) : null;
  /** Where the drawer's Location value navigates; null when there is no station. */
  const instanceLink =
    instance != null && instance.work_station_id != null && instance.work_center_id != null
      ? `/work-centers/${instance.work_center_id}?station=${instance.work_station_id}&equipment=${instance.id}`
      : null;

  // The focused instance owns the open group (Back / deep-links restore the
  // accordion around the drawer); with no drawer open, the last toggle wins.
  const expandedAssetId = instance ? instance.asset_id : expandedType;

  /** Rows the query matches. The type name rides on every instance, so typing a
   *  type keeps its whole group and typing a serial narrows to that one machine.
   *  A group whose instances all miss simply drops out of the list. */
  const visible = useMemo(() => {
    const q = searchQ.trim().toLowerCase();
    return q
      ? equipment.filter((e) => `${e.asset_name} ${e.serial_number}`.toLowerCase().includes(q))
      : equipment;
  }, [equipment, searchQ]);

  /** One group per machine type; instances keep the endpoint's order within it. */
  const groups = useMemo(() => {
    const byType = new Map<number, { asset_id: number; asset_name: string; items: Equipment[] }>();
    for (const e of visible) {
      const g = byType.get(e.asset_id) ?? { asset_id: e.asset_id, asset_name: e.asset_name, items: [] };
      g.items.push(e);
      byType.set(e.asset_id, g);
    }
    return [...byType.values()].sort((a, b) => a.asset_name.localeCompare(b.asset_name));
  }, [visible]);

  /** Where the instance stands: its station, its center, or Unplaced. */
  const locationOf = (e: Equipment): string => {
    if (e.work_station_id != null) {
      const s = stations.find((s) => s.id === e.work_station_id);
      return s ? `${s.code} — ${s.name}` : `Work station #${e.work_station_id}`;
    }
    if (e.work_center_id != null) {
      const c = centers.find((c) => c.id === e.work_center_id);
      return c ? `${c.code} — ${c.name}` : `Work center #${e.work_center_id}`;
    }
    return 'Unplaced';
  };

  // One group open at a time; the choice is stamped onto the current history
  // entry (replaceState) so Back from a drawer restores it.
  const toggleType = (assetId: number) => {
    const next = expandedType === assetId ? null : assetId;
    setExpandedType(next);
    const url = new URL(window.location.href);
    if (next == null) url.searchParams.delete('type');
    else url.searchParams.set('type', String(next));
    window.history.replaceState(null, '', url.toString());
  };

  // New-Equipment dialog — mutable form state read on confirm (WorkCenters precedent).
  const openNewEquipment = () => {
    const f = { asset_id: '', description: '', work_center_id: '', inventory_lot_id: '' };
    openDialog({
      type: 'custom',
      title: 'New Equipment',
      message: null,
      icon: 'none',
      children: (
        <div className="space-y-3">
          <div>
            <label className={labelClass}>Machine type</label>
            <select
              className={inputClass}
              defaultValue=""
              onChange={(e) => {
                f.asset_id = e.target.value;
              }}
            >
              <option value="">Select a machine type…</option>
              {machineTypes.map((a) => (
                <option key={a.id} value={String(a.id)}>
                  {a.name} ({a.assetCode})
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className={labelClass}>Description</label>
            <input
              className={inputClass}
              defaultValue=""
              onChange={(e) => {
                f.description = e.target.value;
              }}
            />
          </div>
          <div>
            <label className={labelClass}>Location</label>
            <select
              className={inputClass}
              defaultValue=""
              onChange={(e) => {
                f.work_center_id = e.target.value;
              }}
            >
              <option value="">Unplaced</option>
              {centers.map((c) => (
                <option key={c.id} value={String(c.id)}>
                  {c.code} — {c.name}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className={labelClass}>Cage lot</label>
            <select
              className={inputClass}
              defaultValue=""
              onChange={(e) => {
                f.inventory_lot_id = e.target.value;
              }}
            >
              <option value="">Not binned</option>
              {cageLots.map((l) => (
                <option key={l.id} value={String(l.id)}>
                  {l.cage_code ? `${l.cage_code} · ${l.lot_number}` : l.lot_number}
                </option>
              ))}
            </select>
            {/* Location and bin are alternatives: a machine stands in one place.
                Picking neither is a lost item, which the API refuses with a 422
                the banner below already surfaces. */}
            <p className="mt-1 text-xs text-[#71717a]">
              An unplaced machine must be binned — pick a location or a cage lot.
            </p>
          </div>
        </div>
      ),
    })
      .then(async () => {
        try {
          // serial_number is server-generated (EQ-0001…) — never client-supplied.
          await api.equipment.create({
            ...(f.asset_id ? { asset_id: Number(f.asset_id) } : {}),
            ...(f.description.trim() ? { description: f.description.trim() } : {}),
            ...(f.work_center_id ? { work_center_id: Number(f.work_center_id) } : {}),
            ...(f.inventory_lot_id ? { inventory_lot_id: Number(f.inventory_lot_id) } : {}),
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          // The page banner carries it — the 422 messages are user-facing.
          setError(e instanceof Error ? e.message : 'Failed to create equipment');
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  return (
    <div className="p-6">
      <div className="mb-4 flex items-center justify-between gap-3">
        <h2 className="truncate text-xl font-semibold text-[#fafafa]">Equipment</h2>
        <button
          type="button"
          onClick={openNewEquipment}
          className="inline-flex items-center gap-2 rounded-md bg-violet-600 px-4 py-2 text-sm font-medium text-white transition-all duration-200 hover:-translate-y-0.5 hover:bg-violet-700 hover:shadow-md"
        >
          New Equipment
        </button>
      </div>
      {/* Same box and placement DataPage renders, so the page reads like the
          table pages it sits beside. */}
      <div className="mb-4 max-w-sm">
        <input
          type="text"
          value={searchQ}
          onChange={(e) => setSearchQ(e.target.value)}
          placeholder="Search by machine type or serial number…"
          className={inputClass}
        />
      </div>
      {loading ? (
        <p className="py-6 text-center text-sm text-[#71717a]">Loading equipment…</p>
      ) : error ? (
        <p className="rounded-md border border-dashed border-[#3f3f46] px-4 py-6 text-center text-sm text-red-400">{error}</p>
      ) : groups.length === 0 ? (
        <p className="rounded-md border border-dashed border-[#3f3f46] px-4 py-6 text-center text-sm text-[#71717a]">
          {searchQ.trim() ? 'No equipment matches your search.' : 'No equipment in the registry yet.'}
        </p>
      ) : (
        <div className="space-y-2">
          {groups.map((g) => {
            const open = expandedAssetId === g.asset_id;
            return (
              <div key={g.asset_id} className="rounded-lg border border-[#3f3f46] bg-[#1c1c1f]">
                <div className="flex items-center gap-2 px-4 py-3">
                  <button
                    type="button"
                    onClick={() => toggleType(g.asset_id)}
                    className="flex min-w-0 flex-1 items-center gap-2 text-left"
                    aria-expanded={open}
                  >
                    <ChevronRight className={`h-4 w-4 shrink-0 text-[#71717a] transition-transform duration-150 ${open ? 'rotate-90' : ''}`} />
                    <span className="truncate text-sm font-semibold text-[#fafafa]">{g.asset_name}</span>
                    <span className="shrink-0 text-xs text-[#71717a]">
                      {g.items.length} instance{g.items.length === 1 ? '' : 's'}
                    </span>
                  </button>
                  <button
                    type="button"
                    title={`Open the ${g.asset_name} asset`}
                    onClick={() => moduleNavigator.navigateTo(`/asset/${g.asset_id}`)}
                    className={`shrink-0 text-sm ${assetLinkClass}`}
                  >
                    Asset
                  </button>
                </div>
                {open && (
                  <div className="border-t border-[#3f3f46]">
                    {g.items.map((e) => (
                      <button
                        key={e.id}
                        type="button"
                        onClick={() => moduleNavigator.navigateTo(`/equipment/${e.id}`)}
                        className={`flex w-full items-center gap-3 px-4 py-2.5 text-left transition-colors duration-150 hover:bg-[#27272a] ${e.id === equipmentId ? 'bg-[#27272a]' : ''}`}
                      >
                        <span className="min-w-0 flex-1">
                          <span className="block truncate font-mono text-sm text-[#e4e4e7]">{e.serial_number}</span>
                          <span className="block truncate text-xs text-[#71717a]">{locationOf(e)}</span>
                        </span>
                      </button>
                    ))}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
      {instance && (
        <SideDrawer title={instance.serial_number} onClose={() => moduleNavigator.navigateTo('/equipment')}>
          <div className="space-y-4">
            <PanelField label="Machine type">
              <button
                type="button"
                title={`Open the ${instance.asset_name} asset`}
                onClick={() => moduleNavigator.navigateTo(`/asset/${instance.asset_id}`)}
                className={assetLinkClass}
              >
                {instance.asset_name} ({instance.asset_code})
              </button>
            </PanelField>
            <PanelField label="Serial number">
              <span className="font-mono text-[#e4e4e7]">{instance.serial_number}</span>
            </PanelField>
            <PanelField label="Scan to identify">
              {/* White mat keeps the QR scannable against the dark panel. */}
              <span className="inline-block rounded-md bg-white p-2">
                <QRCode value={instance.serial_number} size={128} bgColor="#ffffff" fgColor="#000000" level="M" />
              </span>
            </PanelField>
            <PanelField label="Location">
              {instanceLink != null ? (
                <button
                  type="button"
                  title={`Open ${locationOf(instance)} on the floor plan`}
                  onClick={() => moduleNavigator.navigateTo(instanceLink)}
                  className={assetLinkClass}
                >
                  {locationOf(instance)}
                </button>
              ) : (
                locationOf(instance)
              )}
            </PanelField>
            {/* Unplaced means binned, not missing — say which bin (d041 + m042). */}
            {instance.lot_number && (
              <PanelField label="Cage lot">
                <span className="font-mono text-[#e4e4e7]">{instance.lot_number}</span>
              </PanelField>
            )}
            <PanelField label="Description">{instance.description ?? '—'}</PanelField>
            <PanelField label="Registry ID">#{instance.id}</PanelField>
            {audit && <PanelField label="Audit">{audit}</PanelField>}
          </div>
        </SideDrawer>
      )}
    </div>
  );
};

export default Equipment;