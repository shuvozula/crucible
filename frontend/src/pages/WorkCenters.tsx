import React, { useEffect, useState } from 'react';
import { Pencil, Trash2, X } from 'lucide-react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import SearchSelect, { type SearchSelectOption } from '../components/SearchSelect';
import DataPage, { renderValue } from './DataPage';
import { backButtonClass, backArrow } from './XBomItem';
import WorkCenterMap, { STATION_KINDS } from '../components/WorkCenterMap';
import type { WorkCenter, WorkStation } from '../types';

/** `/work-centers/{id}` — App switches on the first path segment only, so this
 *  page owns the sub-path, exactly as Inventory owns `/inventory/{id}`. */
const readWorkCenterId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'work-centers' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

const inputClass =
  'w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]';
const labelClass = 'block text-sm font-medium text-[#a1a1aa] mb-1';

const msg = (e: unknown): string => (e instanceof Error ? e.message : 'Something went wrong');

/** Default created-station footprint (round 4.5): the draft card probes a free
 *  spot for this size and commits exactly this rect as an open ring. */
const STATION_SIZE = { width: 160, height: 100 };

/** The house dialog always renders its footer Cancel/Confirm; custom children
 *  carry the fields and Confirm triggers the save. Field values live in a plain
 *  object captured by the (frozen) children element — no state needed. */
const Field: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <label className="block">
    <span className={labelClass}>{label}</span>
    {children}
  </label>
);

/** Label/value row for the read-only detail views — same shape as Edit-Asset's. */
const DetailRow: React.FC<{ label: string; children: React.ReactNode }> = ({ label, children }) => (
  <div>
    <div className="block text-sm font-medium text-[#a1a1aa] mb-1">{label}</div>
    <div className="text-sm text-[#e4e4e7] break-words">{children}</div>
  </div>
);

/** Station details slide in over the map — same side-window pattern as the
 *  swimlane board's card drawer (AssetBoard): backdrop + fixed right panel. */
const StationDrawer: React.FC<{
  station: WorkStation;
  onEdit: (st: WorkStation) => void;
  onDelete: (st: WorkStation) => void;
  onAssign: (stationId: number, assetId: number) => void;
  onUnassign: (assignmentId: number) => void;
  onClose: () => void;
  fetchEquipment: (q: string) => Promise<SearchSelectOption[]>;
}> = ({ station, onEdit, onDelete, onAssign, onUnassign, onClose, fetchEquipment }) => (
  <>
    <div className="fixed inset-0 z-40 bg-black/50" onClick={onClose} />
    <aside className="fixed inset-y-0 right-0 z-50 flex w-[28rem] flex-col overflow-y-auto border-l border-[#3f3f46] bg-[#18181b] p-4 shadow-2xl">
      <div className="mb-3 flex items-center justify-between gap-2">
        <h3 className="truncate text-sm font-semibold text-[#fafafa]">{station.code}</h3>
        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            onClick={() => onEdit(station)}
            className="rounded-md border border-[#3f3f46] p-1.5 text-[#a1a1aa] transition-colors duration-150 hover:border-[#52525b] hover:text-[#fafafa]"
            title="Edit station"
            aria-label={`Edit station ${station.code}`}
          >
            <Pencil className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => onDelete(station)}
            className="rounded-md border border-[#3f3f46] p-1.5 text-red-400 transition-colors duration-150 hover:border-[#52525b] hover:text-red-500"
            title="Delete station"
            aria-label={`Delete station ${station.code}`}
          >
            <Trash2 className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={onClose}
            className="rounded-md border border-[#3f3f46] p-1.5 text-[#a1a1aa] transition-colors duration-150 hover:border-[#52525b] hover:text-[#fafafa]"
            title="Close"
            aria-label="Close station details"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="mb-4 space-y-3">
        <DetailRow label="Name:">{station.name || '—'}</DetailRow>
        <DetailRow label="Description:">
          {station.description ? (
            <span className="whitespace-pre-wrap">{station.description}</span>
          ) : (
            '—'
          )}
        </DetailRow>
        <DetailRow label="Kind:">{station.kind}</DetailRow>
      </div>

      <p className="mb-1 text-[11px] font-semibold uppercase tracking-wide text-[#71717a]">Equipment</p>
      {station.equipment && station.equipment.length > 0 ? (
        <ul className="mb-2 space-y-1">
          {station.equipment.map((eq) => (
            <li
              key={eq.id}
              className="flex items-center gap-2 rounded border border-[#3f3f46] bg-[#18181b] px-2 py-1 text-xs"
            >
              <span className="min-w-0 flex-1 truncate text-[#e4e4e7]" title={`${eq.assetCode} — ${eq.name}`}>
                {eq.assetCode} — {eq.name}
              </span>
              <button
                type="button"
                onClick={() => onUnassign(eq.id)}
                className="shrink-0 text-red-400 hover:text-red-500"
                title="Unassign"
                aria-label={`Unassign ${eq.assetCode}`}
              >
                <X className="h-3 w-3" />
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="mb-2 text-xs text-[#71717a]">No equipment assigned.</p>
      )}
      <SearchSelect
        placeholder="Assign equipment…"
        fetchQuery={fetchEquipment}
        onSelect={(o) => onAssign(station.id, o.id)}
      />
    </aside>
  </>
);

const WorkCenters: React.FC = () => {
  const { openDialog, confirm: showConfirm } = useDialog();
  const [workCenterId, setWorkCenterId] = useState<number | null>(readWorkCenterId);

  // List state
  const [centers, setCenters] = useState<WorkCenter[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Detail state
  const [detail, setDetail] = useState<{ center: WorkCenter; stations: WorkStation[] } | null>(null);
  const [detailLoading, setDetailLoading] = useState(true);
  const [detailError, setDetailError] = useState<string | null>(null);
  const [selectedStationId, setSelectedStationId] = useState<number | null>(null);
  /** Inline create card position (round-3 fix) — null when no card is open. */
  const [draftStation, setDraftStation] = useState<{ x: number; y: number } | null>(null);

  const [refreshKey, setRefreshKey] = useState(0);

  // App only re-renders the page on module change, so sync the sub-path here.
  useEffect(() => {
    const sync = () => {
      setWorkCenterId(readWorkCenterId());
    };
    window.addEventListener('popstate', sync);
    const unsubscribe = moduleNavigator.subscribe(sync);
    return () => {
      window.removeEventListener('popstate', sync);
      unsubscribe();
    };
  }, []);

  // Reset detail selections on center switch (not on mutation refetches).
  useEffect(() => {
    setSelectedStationId(null);
    setDraftStation(null);
  }, [workCenterId]);

  useEffect(() => {
    if (workCenterId == null) {
      setDetail(null);
      return;
    }
    let cancelled = false;
    setDetailLoading(true);
    Promise.all([api.workCenters.getById(workCenterId), api.workStations.getByCenter(workCenterId)])
      .then(([center, stations]) => {
        if (cancelled) return;
        setDetail({ center, stations });
        setDetailError(null);
      })
      .catch((e) => {
        if (!cancelled) setDetailError(msg(e));
      })
      .finally(() => {
        if (!cancelled) setDetailLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [workCenterId, refreshKey]);

  useEffect(() => {
    if (workCenterId != null) return;
    let cancelled = false;
    setLoading(true);
    api.workCenters
      .getAll()
      .then((rows) => {
        if (cancelled) return;
        setCenters(rows);
        setError(null);
      })
      .catch((e) => {
        if (cancelled) return;
        setError(msg(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [workCenterId, refreshKey]);

  const center = detail?.center ?? null;
  const stations = detail?.stations ?? [];
  const selectedStation = stations.find((s) => s.id === selectedStationId) ?? null;

  // Only equipment with stock on hand is offered: installed units are consumed
  // from inventory (note 2026-12-18), so the aggregate quantity is the filter.
  const equipmentFetch = (q: string) =>
    Promise.all([api.assets.getAll(q), api.inventory.getAll()]).then(([rows, stock]) => {
      const onHand = new Map<number, number>();
      for (const r of (Array.isArray(stock) ? stock : []) as any[]) {
        onHand.set(r.asset_id as number, (r.quantity as number) ?? 0);
      }
      return (Array.isArray(rows) ? rows : [])
        // Equipment is a tag now, not a category (fix 2026-12-18).
        .filter((a: any) => a.isEquipment === true && (onHand.get(a.id as number) ?? 0) > 0)
        .slice(0, 20)
        .map((a: any) => ({ id: a.id as number, label: `${a.assetCode} — ${a.name}` }));
    });

  // Clicking the floor/pane resets selection (fix 2026-12-18).
  const handleDeselect = () => setSelectedStationId(null);

  // Inline create card (round-3 fix): "+ New Station" drops a Cages-style card
  // on the canvas instead of navigating to a create page.
  const startDraftStation = async () => {
    if (draftStation || !center) return;
    try {
      // Round 4: PostGIS computes the spot inside the floor polygon — the old
      // bbox scan could drop the card into the notch of an L-shaped floor.
      // Round 4.5: probe with the station's own footprint, not the bigger card.
      setDraftStation(await api.workCenters.getFreeSpot(center.id, STATION_SIZE.width, STATION_SIZE.height));
    } catch (e) {
      setDetailError(msg(e)); // 422 "No free spot fits" — no card is dropped
    }
  };

  const handleDraftCommit = async (code: string, name: string, kind: string) => {
    if (!center || !draftStation) return;
    try {
      // Round 4.5: the footprint goes as an open ring — PostGIS re-validates
      // containment and overlap server-side, so the card can't cheat placement.
      const { x, y } = draftStation;
      await api.workStations.create({
        workCenterId: center.id,
        code,
        name,
        kind,
        description: null,
        shape: [
          [x, y],
          [x + STATION_SIZE.width, y],
          [x + STATION_SIZE.width, y + STATION_SIZE.height],
          [x, y + STATION_SIZE.height],
        ],
      });
      setDraftStation(null);
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e)); // the card stays so the code can be corrected
    }
  };

  const handlePositionChange = async (stationId: number, shape: number[][]) => {
    try {
      await api.workStations.update(stationId, { shape });
      setDetail((d) =>
        d ? { ...d, stations: d.stations.map((s) => (s.id === stationId ? { ...s, shape } : s)) } : d,
      );
    } catch (e) {
      setDetailError(msg(e));
      setRefreshKey((k) => k + 1); // refetch snaps the station back to its stored polygon
    }
  };

  const openEditCenter = (c: WorkCenter) => {
    const f = {
      name: c.name,
      location: c.location ?? '',
      capacity: c.capacity != null ? String(c.capacity) : '',
      description: c.description ?? '',
    };
    openDialog({
      type: 'custom',
      title: `Edit ${c.code}`,
      message: null,
      icon: 'none',
      children: (
        <div className="space-y-3">
          <Field label="Name">
            <input className={inputClass} defaultValue={f.name} onChange={(e) => { f.name = e.target.value; }} />
          </Field>
          <Field label="Location">
            <input
              className={inputClass}
              defaultValue={f.location}
              onChange={(e) => { f.location = e.target.value; }}
            />
          </Field>
          <Field label="Capacity">
            <input
              type="number"
              className={inputClass}
              defaultValue={f.capacity}
              onChange={(e) => { f.capacity = e.target.value; }}
            />
          </Field>
          <Field label="Description">
            <input
              className={inputClass}
              defaultValue={f.description}
              onChange={(e) => { f.description = e.target.value; }}
            />
          </Field>
        </div>
      ),
    })
      .then(async () => {
        const capacity = f.capacity.trim() === '' ? null : Number(f.capacity);
        try {
          await api.workCenters.update(c.id, {
            name: f.name.trim() || undefined,
            location: f.location.trim() || null,
            capacity: capacity != null && Number.isNaN(capacity) ? null : capacity,
            description: f.description.trim() || null,
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          setDetailError(msg(e));
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  const openEditStation = (st: WorkStation) => {
    const f = {
      code: st.code,
      name: st.name,
      kind: st.kind,
      description: st.description ?? '',
    };
    openDialog({
      type: 'custom',
      title: `Edit ${st.code}`,
      message: null,
      icon: 'none',
      children: (
        <div className="space-y-3">
          <Field label="Code">
            <input className={inputClass} defaultValue={f.code} onChange={(e) => { f.code = e.target.value; }} />
          </Field>
          <Field label="Name">
            <input className={inputClass} defaultValue={f.name} onChange={(e) => { f.name = e.target.value; }} />
          </Field>
          <Field label="Kind">
            <select className={inputClass} defaultValue={st.kind} onChange={(e) => { f.kind = e.target.value; }}>
              {STATION_KINDS.map((k) => (
                <option key={k} value={k}>
                  {k}
                </option>
              ))}
            </select>
          </Field>
          <Field label="Description">
            <input
              className={inputClass}
              defaultValue={f.description}
              onChange={(e) => { f.description = e.target.value; }}
            />
          </Field>
        </div>
      ),
    })
      .then(async () => {
        try {
          await api.workStations.update(st.id, {
            code: f.code.trim() || undefined,
            name: f.name.trim() || undefined,
            kind: f.kind,
            description: f.description.trim() || null,
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          setDetailError(msg(e));
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  const deleteStation = async (st: WorkStation) => {
    try {
      await showConfirm({
        title: `Delete ${st.code}?`,
        message: `"${st.name}" and its equipment assignments will be removed.`,
        infoMessage: st.equipment?.length
          ? `This station currently holds ${st.equipment.length} equipment assignment(s).`
          : undefined,
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
    } catch {
      return;
    }
    try {
      await api.workStations.remove(st.id);
      if (selectedStationId === st.id) setSelectedStationId(null);
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e));
    }
  };

  const assignEquipment = async (stationId: number, assetId: number) => {
    try {
      await api.workStations.assignAsset(stationId, { assetId });
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e));
    }
  };

  const unassignEquipment = async (assignmentId: number) => {
    try {
      await api.workStations.unassignAsset(assignmentId);
      setRefreshKey((k) => k + 1);
    } catch (e) {
      setDetailError(msg(e));
    }
  };

  if (workCenterId == null) {
    return (
      <DataPage
        title="Work Centers"
        loading={loading}
        error={error}
        emptyMessage="No work centers yet."
        columns={['code', 'name', 'location', 'stationCount', 'capacity', 'is_active']}
        columnLabels={{
          code: 'Code',
          name: 'Name',
          location: 'Location',
          stationCount: 'Stations',
          capacity: 'Capacity',
          is_active: 'Active',
        }}
        items={centers}
        renderCell={(col, item) => {
          if (col === 'code') return <span className="font-medium text-[#fafafa]">{item.code}</span>;
          if (col === 'stationCount') return renderValue(item.stationCount);
          if (col === 'is_active') {
            return (
              <span className={item.is_active ? 'text-emerald-400' : 'text-[#71717a]'}>
                {item.is_active ? 'Active' : 'Inactive'}
              </span>
            );
          }
          return undefined;
        }}
        onRowClick={(item: WorkCenter) => moduleNavigator.navigateTo(`/work-centers/${item.id}`)}
      />
    );
  }

  return (
    <div className="bg-[#18181b] p-6">
      {detailError && (
        <div className="mb-4 rounded-lg border border-[#ef4444]/30 bg-[rgba(239,68,68,0.05)] p-4 text-sm text-[#f87171]">
          {detailError}
        </div>
      )}
      {detailLoading && !detail && <p className="text-sm text-[#71717a]">Loading…</p>}
      {!detailLoading && !detail && !detailError && (
        <p className="text-sm text-[#71717a]">Work center not found.</p>
      )}
      {center && (
        <>
          {/* Header — Assets/BOM detail convention: plain back link + violet-piped title. */}
          <div className="mb-1 flex items-center gap-4">
            <button
              type="button"
              onClick={() => moduleNavigator.navigateTo('/work-centers')}
              className={backButtonClass}
            >
              {backArrow} Back to Work Centers
            </button>
            <h2 className="truncate text-xl font-semibold text-[#fafafa]">
              Work Centers
              <span className="text-violet-400">
                {' | '}
                {center.code} {center.name}
              </span>
            </h2>
            <div className="ml-auto flex shrink-0 items-center gap-2">
              <button
                type="button"
                onClick={() => openEditCenter(center)}
                className="rounded-md border border-violet-500/50 px-4 py-1.5 text-sm font-medium text-violet-400 transition-colors duration-150 hover:border-violet-500 hover:bg-violet-500/10"
              >
                Edit
              </button>
              <button
                type="button"
                onClick={() => {
                  void startDraftStation();
                }}
                className="inline-flex items-center gap-2 rounded-md bg-violet-600 px-4 py-2 text-sm font-medium text-white transition-all duration-200 hover:-translate-y-0.5 hover:bg-violet-700 hover:shadow-md"
              >
                + New Station
              </button>
            </div>
          </div>
          <p className="mb-4 text-xs text-[#71717a]">
            {center.location || '—'} · capacity {center.capacity ?? '—'} · {stations.length} stations
          </p>

          <div className="h-[480px] min-w-0 lg:h-[620px]">
            <WorkCenterMap
              center={center}
              stations={stations}
              selectedStationId={selectedStationId}
              draftStation={draftStation}
              onPositionChange={(id, shape) => {
                void handlePositionChange(id, shape);
              }}
              onStationClick={(id) => setSelectedStationId(id)}
              onDeselect={handleDeselect}
              onDraftCommit={(code, name, kind) => {
                void handleDraftCommit(code, name, kind);
              }}
              onDraftDiscard={() => setDraftStation(null)}
              onDraftValidationError={(m) => setDetailError(m)}
            />
          </div>

          {selectedStation && (
            <StationDrawer
              station={selectedStation}
              onEdit={openEditStation}
              onDelete={(st) => {
                void deleteStation(st);
              }}
              onAssign={(stationId, assetId) => {
                void assignEquipment(stationId, assetId);
              }}
              onUnassign={(assignmentId) => {
                void unassignEquipment(assignmentId);
              }}
              onClose={() => setSelectedStationId(null)}
              fetchEquipment={equipmentFetch}
            />
          )}
        </>
      )}
    </div>
  );
};

export default WorkCenters;