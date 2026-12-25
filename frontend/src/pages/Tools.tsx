import React, { useEffect, useMemo, useState } from 'react';
import { ChevronRight } from 'lucide-react';
import QRCode from 'react-qr-code';
import { api, moduleNavigator } from '../services/api';
import SideDrawer, { PanelField } from '../components/SideDrawer';
import { formatAuditTimestamp } from '../utils/relativeTime';
import { toolDestination } from '../utils/workInstructionRouting';
import { useDialog } from '../components/dialog';
import type { InventoryLot } from '../types';

/**
 * Tools registry (Settings → Tools, spec 2026-12-20). Grouped accordion over
 * GET /api/tools: one group per tool type — the type IS an asset, so its name
 * heads the group and links to /asset/{id} — expanding to the physical
 * instances (server-generated SN, read-only text + QR). `/tools/{id}` opens
 * one instance's drawer; `?type={asset_id}` persists the expanded group on the
 * history entry, so Back from a drawer restores it.
 */

/** One tools row — a physical instance: its type is an asset (the asset name
 *  IS the tool name), the serial is generated server-side, the home is a center. */
interface ToolRow {
  id: number;
  /** The tool-type asset this instance is one of — the accordion groups on it. */
  asset_id: number;
  asset_name: string;
  /** Server-generated (SN-0001…); read-only text + QR, never client-supplied. */
  serial_number: string;
  description?: string | null;
  /** The center this instance sits in; null/absent = Unassigned. */
  work_center_id?: number | null;
  /** The cage lot an unshelved tool is binned in. Absent for a tool in a
   *  cabinet — every seeded tool is shelved, so this never renders today. */
  lot_number?: string | null;
  created_at?: string;
  updated_at?: string;
}

/** Work-center row — backs the Location select and the drawer's Location label. */
interface CenterRow {
  id: number;
  code: string;
  name: string;
}

/** `/tools/{id}` opens one tool's drawer; the bare path is just the list. */
const readToolId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'tools' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

/** `?type={asset_id}` — the expanded accordion group (spec 2026-12-20 round 3c). */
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

const Tools: React.FC = () => {
  const { openDialog } = useDialog();
  const [tools, setTools] = useState<ToolRow[]>([]);
  const [centers, setCenters] = useState<CenterRow[]>([]);
  /** Cage lots — a tool in no cabinet has to name the bin it stands in. */
  const [cageLots, setCageLots] = useState<InventoryLot[]>([]);
  const [toolId, setToolId] = useState<number | null>(readToolId);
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
    const sync = () => setToolId(readToolId());
    window.addEventListener('popstate', sync);
    const unsubscribe = moduleNavigator.subscribe(sync);
    return () => {
      window.removeEventListener('popstate', sync);
      unsubscribe();
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    // Centers back the Location select and cage lots the bin picker; a failed
    // fetch degrades that field to empty, so the tools themselves still load.
    Promise.all([
      api.tools.getAll(),
      api.workCenters.getAll().catch(() => []),
      api.inventoryLots.getAll().catch(() => []),
    ])
      .then(([rows, centerRows, lotRows]) => {
        if (cancelled) return;
        setTools(Array.isArray(rows) ? (rows as ToolRow[]) : []);
        setCenters(Array.isArray(centerRows) ? (centerRows as CenterRow[]) : []);
        setCageLots(Array.isArray(lotRows) ? (lotRows as InventoryLot[]) : []);
      })
      .catch((e) => {
        if (!cancelled) setError(e instanceof Error ? e.message : 'Failed to load tools');
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshKey]);

  // Unfiltered on purpose: `/tools/{id}` must still open its drawer under an
  // active search, the same way /inventory/{id} resolves against `items`.
  const tool = toolId != null ? (tools.find((t) => t.id === toolId) ?? null) : null;
  const audit = tool ? formatAuditTimestamp(tool.created_at, tool.updated_at) : null;

  // The focused tool owns the open group (Back / deep-links restore the accordion
  // around the drawer); with no drawer open, the user's last toggle wins.
  const expandedAssetId = tool ? tool.asset_id : expandedType;

  /** Rows the query matches. The type name rides on every instance, so typing a
   *  type keeps its whole group and typing a serial narrows to that one machine.
   *  A group whose instances all miss simply drops out of the list. */
  const visible = useMemo(() => {
    const q = searchQ.trim().toLowerCase();
    return q
      ? tools.filter((t) => `${t.asset_name} ${t.serial_number}`.toLowerCase().includes(q))
      : tools;
  }, [tools, searchQ]);

  /** One group per tool type; instances keep the endpoint's name-then-SN order. */
  const groups = useMemo(() => {
    const byType = new Map<number, { asset_id: number; asset_name: string; items: ToolRow[] }>();
    for (const t of visible) {
      const g = byType.get(t.asset_id) ?? { asset_id: t.asset_id, asset_name: t.asset_name, items: [] };
      g.items.push(t);
      byType.set(t.asset_id, g);
    }
    return [...byType.values()].sort((a, b) => a.asset_name.localeCompare(b.asset_name));
  }, [visible]);

  /** The instance's home: the cabinet, Unassigned, or (stale id) a bare reference. */
  const locationOf = (t: ToolRow): string => {
    if (t.work_center_id == null) return 'Unassigned';
    const c = centers.find((c) => c.id === t.work_center_id);
    return c ? `${c.code} — ${c.name}` : `Work center #${t.work_center_id}`;
  };

  // One group open at a time; the choice is stamped onto the current history
  // entry (replaceState) so Back from a tool drawer restores it.
  const toggleType = (assetId: number) => {
    const next = expandedType === assetId ? null : assetId;
    setExpandedType(next);
    const url = new URL(window.location.href);
    if (next == null) url.searchParams.delete('type');
    else url.searchParams.set('type', String(next));
    window.history.replaceState(null, '', url.toString());
  };

  // New-Tool dialog — mutable form state read on confirm (WorkCenters precedent).
  const openNewTool = () => {
    const f = { name: '', description: '', work_center_id: '', inventory_lot_id: '' };
    openDialog({
      type: 'custom',
      title: 'New Tool',
      message: null,
      icon: 'none',
      children: (
        <div className="space-y-3">
          <div>
            <label className={labelClass}>Name</label>
            <input
              className={inputClass}
              defaultValue=""
              placeholder="e.g. Calibrated torque wrench"
              onChange={(e) => {
                f.name = e.target.value;
              }}
            />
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
              <option value="">Unassigned</option>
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
            {/* Location and bin are alternatives: a tool sits in one place.
                Picking neither is a lost item, which the API refuses with a 422
                the banner below already surfaces. */}
            <p className="mt-1 text-xs text-[#71717a]">
              An unassigned tool must be binned — pick a location or a cage lot.
            </p>
          </div>
        </div>
      ),
    })
      .then(async () => {
        try {
          await api.tools.create({
            name: f.name.trim(),
            ...(f.description.trim() ? { description: f.description.trim() } : {}),
            ...(f.work_center_id ? { work_center_id: Number(f.work_center_id) } : {}),
            ...(f.inventory_lot_id ? { inventory_lot_id: Number(f.inventory_lot_id) } : {}),
          });
          setRefreshKey((k) => k + 1);
        } catch (e) {
          // The page banner carries it — the 422 messages are user-facing.
          setError(e instanceof Error ? e.message : 'Failed to create tool');
        }
      })
      .catch(() => {
        /* cancelled */
      });
  };

  return (
    <div className="p-6">
      <div className="mb-4 flex items-center justify-between gap-3">
        <h2 className="truncate text-xl font-semibold text-[#fafafa]">Tools</h2>
        <button
          type="button"
          onClick={openNewTool}
          className="inline-flex items-center gap-2 rounded-md bg-violet-600 px-4 py-2 text-sm font-medium text-white transition-all duration-200 hover:-translate-y-0.5 hover:bg-violet-700 hover:shadow-md"
        >
          New Tool
        </button>
      </div>
      {/* Same box and placement DataPage renders, so the page reads like the
          table pages it sits beside. */}
      <div className="mb-4 max-w-sm">
        <input
          type="text"
          value={searchQ}
          onChange={(e) => setSearchQ(e.target.value)}
          placeholder="Search by tool type or serial number…"
          className={inputClass}
        />
      </div>
      {loading ? (
        <p className="py-6 text-center text-sm text-[#71717a]">Loading tools…</p>
      ) : error ? (
        <p className="rounded-md border border-dashed border-[#3f3f46] px-4 py-6 text-center text-sm text-red-400">{error}</p>
      ) : groups.length === 0 ? (
        <p className="rounded-md border border-dashed border-[#3f3f46] px-4 py-6 text-center text-sm text-[#71717a]">
          {searchQ.trim() ? 'No tools match your search.' : 'No tools in the registry yet.'}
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
                    {g.items.map((t) => (
                      <button
                        key={t.id}
                        type="button"
                        onClick={() => moduleNavigator.navigateTo(`/tools/${t.id}`)}
                        className={`flex w-full items-center gap-3 px-4 py-2.5 text-left transition-colors duration-150 hover:bg-[#27272a] ${t.id === toolId ? 'bg-[#27272a]' : ''}`}
                      >
                        <span className="min-w-0 flex-1">
                          <span className="block truncate font-mono text-sm text-[#e4e4e7]">{t.serial_number}</span>
                          <span className="block truncate text-xs text-[#71717a]">{locationOf(t)}</span>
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
      {tool && (
        <SideDrawer title={tool.serial_number} onClose={() => moduleNavigator.navigateTo('/tools')}>
          <div className="space-y-4">
            <PanelField label="Tool type">
              <button
                type="button"
                title={`Open the ${tool.asset_name} asset`}
                onClick={() => moduleNavigator.navigateTo(`/asset/${tool.asset_id}`)}
                className={assetLinkClass}
              >
                {tool.asset_name}
              </button>
            </PanelField>
            <PanelField label="Serial number">
              <span className="font-mono text-[#e4e4e7]">{tool.serial_number}</span>
            </PanelField>
            <PanelField label="Scan to identify">
              {/* White mat keeps the QR scannable against the dark panel. */}
              <span className="inline-block rounded-md bg-white p-2">
                <QRCode value={tool.serial_number} size={128} bgColor="#ffffff" fgColor="#000000" level="M" />
              </span>
            </PanelField>
            <PanelField label="Location">
              {tool.work_center_id != null ? (
                <button
                  type="button"
                  title={`Open the cabinet at ${locationOf(tool)}`}
                  onClick={() => moduleNavigator.navigateTo(toolDestination(tool))}
                  className={assetLinkClass}
                >
                  {locationOf(tool)}
                </button>
              ) : (
                locationOf(tool)
              )}
            </PanelField>
            {/* Unshelved means binned, not missing — say which bin (m042). */}
            {tool.lot_number && (
              <PanelField label="Cage lot">
                <span className="font-mono text-[#e4e4e7]">{tool.lot_number}</span>
              </PanelField>
            )}
            <PanelField label="Description">{tool.description ?? '—'}</PanelField>
            <PanelField label="Registry ID">#{tool.id}</PanelField>
            {audit && <PanelField label="Audit">{audit}</PanelField>}
          </div>
        </SideDrawer>
      )}
    </div>
  );
};

export default Tools;