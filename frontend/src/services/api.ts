// ============================================
// API Service — fetches from backend, navigates between modules
// ============================================

import type { Equipment, WorkCenter, WorkStation } from '../types';

async function jsonResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const body = (await res.json()) as any;
    throw new Error(body.message ?? `API error ${res.status}: ${res.statusText}`);
  }
  const raw = await res.json();
  return (raw as any).data ?? raw; // unwrap { status, data } wrapper
}

// Normalized product record from the McMaster-Carr Product Information API
// (via our backend proxy — the API is mTLS-gated, so the browser can't call
// it directly). See docs/mcmaster-api-research-brief.md.
export interface McMasterSpec {
  attribute: string;
  values: string[];
}

export interface McMasterCadLink {
  format: string;
  path: string;
}

export interface McMasterProductInfo {
  partNumber: string;
  name: string;
  familyDescription?: string | null;
  productStatus?: string | null;
  discontinued: boolean;
  /** Decimal string, e.g. "3.46" (qty-1 or lowest tier). */
  unitCost?: string | null;
  unitCostMinimumQuantity?: number | null;
  unitOfMeasure?: string | null;
  /** Mapped unit_of_measures code (EA, BX, …) when recognized. */
  uomCode?: string | null;
  dimensions?: string | null;
  /** Raw API weight spec, may carry units (e.g. "2.5 lb"). */
  weight?: string | null;
  specifications: McMasterSpec[];
  imagePath?: string | null;
  cadLinks: McMasterCadLink[];
  datasheetPath?: string | null;
  suggestedProductUrl?: string | null;
  suggestedPartNumber?: string | null;
}

export const api = {
  assets: {
    getAll: (q?: string) => fetch(q ? `/api/assets?q=${encodeURIComponent(q)}` : '/api/assets').then(r => jsonResponse<any[]>(r)),
    /** Assets no BOM has claimed — the pool the BOM edit page's subject picker offers. */
    getAvailable: (q?: string) => fetch(q ? `/api/assets?available=1&q=${encodeURIComponent(q)}` : '/api/assets?available=1').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/assets/${id}`).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/assets/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/assets', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    getStatuses: () =>
      fetch('/api/assets/statuses').then(r => jsonResponse<Array<{ key: string; label: string }>>(r)),
    getCategories: () =>
      fetch('/api/assets/categories').then(r => jsonResponse<Array<{ key: string; label: string }>>(r)),
    getProcurementTypes: () =>
      fetch('/api/assets/procurement-types').then(r => jsonResponse<Array<{ key: string; label: string }>>(r)),
    delete: (id: number) =>
      fetch(`/api/assets/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
    getStatusesByCategory: (category: string) =>
      fetch(`/api/assets/statuses${category ? `?category=${encodeURIComponent(category)}` : ''}`).then(r => jsonResponse<Array<{ key: string; label: string }>>(r)),
  },
  users: { getAll: () => fetch('/api/users').then(r => jsonResponse<any[]>(r)) },
  workOrders: {
    getAll: () => fetch('/api/work-orders').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/work-orders', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/work-orders/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    /** Attach a catalog instruction to a work order (the WO form's Add). */
    attachInstruction: (woId: number, instructionId: number) =>
      fetch(`/api/work-orders/${woId}/instructions`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ instruction_id: instructionId }),
      }).then(r => jsonResponse<any>(r)),
    /** Detach an instruction from a work order — the "X" on attached WO-form rows. */
    detachInstruction: (woId: number, instructionId: number) =>
      fetch(`/api/work-orders/${woId}/instructions/${instructionId}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  workInstructions: {
    /** Create a standalone catalog instruction (the catalog's New button); the
     *  backend forces status `draft` and detaches any work-order link. */
    create: (data: Record<string, unknown>) =>
      fetch('/api/work-instructions', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    /** The instruction catalog; `woId` narrows to that work order's attachments. */
    getAll: (woId?: number) =>
      fetch(woId ? `/api/work-instructions?work_order_id=${woId}` : '/api/work-instructions').then(r => jsonResponse<any[]>(r)),
    /** Status change (Approve) — the backend stamps `approved_at` server-side. */
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/work-instructions/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    /** One instruction's steps, ordered by step number. */
    getSteps: (id: number) => fetch(`/api/work-instructions/${id}/steps`).then(r => jsonResponse<any[]>(r)),
  },
  /** Cross-center routing view (spec 2026-12-20); both filters optional. */
  workInstructionSteps: {
    getAll: (filters: { workCenterId?: number; workOrderId?: number } = {}) => {
      const q = new URLSearchParams();
      if (filters.workCenterId != null) q.set('work_center_id', String(filters.workCenterId));
      if (filters.workOrderId != null) q.set('work_order_id', String(filters.workOrderId));
      const qs = q.toString();
      return fetch(`/api/work-instruction-steps${qs ? `?${qs}` : ''}`).then(r => jsonResponse<any[]>(r));
    },
    /** Author one step (spec 2026-12-26). POST parents before children, mapping
     *  each child's `parent_step_id` from the parent's returned id. */
    create: (instructionId: number, data: Record<string, unknown>) =>
      fetch(`/api/work-instructions/${instructionId}/steps`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
  },
  /** The tools registry (Settings → Tools) — the instruction detail pane's
   *  tool bubbles resolve each step's `tool_ids` against these rows. */
  tools: {
    getAll: () => fetch('/api/tools').then(r => jsonResponse<any[]>(r)),
    /** Body: {name, description?, work_center_id?} — absent/null location = Unassigned. */
    create: (data: Record<string, unknown>) =>
      fetch('/api/tools', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
  },
  purchaseOrders: { getAll: () => fetch('/api/purchase-orders').then(r => jsonResponse<any[]>(r)) },
  xboms: {
    getAll: (q?: string) => fetch(q ? `/api/xboms?q=${encodeURIComponent(q)}` : '/api/xboms').then(r => jsonResponse<any[]>(r)),
    /** BOMs no asset has claimed — the pool every "attach a BOM" picker offers. */
    getAvailable: (q?: string) => fetch(q ? `/api/xboms?available=1&q=${encodeURIComponent(q)}` : '/api/xboms?available=1').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/xboms/${id}`).then(r => jsonResponse<any>(r)),
    getStatuses: () =>
      fetch('/api/xboms/statuses').then(r => jsonResponse<Array<{ key: string; label: string }>>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/xboms', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/xboms/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/xboms/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  xbomItems: {
    getAll: () => fetch('/api/xbom-items').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/xbom-items/${id}`).then(r => jsonResponse<any>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/xbom-items', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/xbom-items/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/xbom-items/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  productionRuns: { getAll: () => fetch('/api/production-runs').then(r => jsonResponse<any[]>(r)) },
  workCenters: {
    getAll: () => fetch('/api/work-centers').then(r => jsonResponse<WorkCenter[]>(r)),
    getById: (id: number) => fetch(`/api/work-centers/${id}`).then(r => jsonResponse<WorkCenter>(r)),
    /** First grid spot where a width×height station fits inside the floor polygon (PostGIS placement, round 4). */
    getFreeSpot: (id: number, width: number, height: number) =>
      fetch(`/api/work-centers/${id}/free-spot?width=${width}&height=${height}`).then(r => jsonResponse<{ x: number; y: number }>(r)),
    /** Partial update, camelCase body: {name?, description?, location?, capacity?, isActive?, shape?}. */
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/work-centers/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
  },
  workStations: {
    // The list filter is snake_case `work_center_id` server-side.
    getByCenter: (workCenterId: number) =>
      fetch(`/api/work-stations?work_center_id=${workCenterId}`).then(r => jsonResponse<WorkStation[]>(r)),
    /** Body: {workCenterId, code, name, kind?, description?, shape?}. Omitted shape →
     *  the backend auto-places a default 160×100 rect at the first free spot. */
    create: (data: Record<string, unknown>) =>
      fetch('/api/work-stations', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/work-stations/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    remove: (id: number) =>
      fetch(`/api/work-stations/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  /** Physical machine instances, spec 2026-12-24. Wire casing is snake_case. */
  equipment: {
    getAll: () => fetch('/api/equipment').then(r => jsonResponse<Equipment[]>(r)),
    getById: (id: number) => fetch(`/api/equipment/${id}`).then(r => jsonResponse<Equipment>(r)),
    /** Body: `{asset_id}` (required) plus `description`, `work_center_id`,
     *  `work_station_id`, `pos_x`, `pos_y`. `serial_number` is generated
     *  server-side, so a client-supplied one is ignored. */
    create: (data: Record<string, unknown>) =>
      fetch('/api/equipment', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    /** Merge: an absent key keeps the stored value. `work_station_id: null`
     *  clears the placement. Neither direction touches inventory. */
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/equipment/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/equipment/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  manufacturingOrders: { getAll: () => fetch('/api/manufacturing-orders').then(r => jsonResponse<any[]>(r)) },
  unitOfMeasures: {
    getAll: () => fetch('/api/unit-of-measures').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/unit-of-measures/${id}`).then(r => jsonResponse<any>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/unit-of-measures', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/unit-of-measures/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  vendors: {
    getAll: () => fetch('/api/vendors').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/vendors/${id}`).then(r => jsonResponse<any>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/vendors', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/vendors/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/vendors/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  mcmaster: {
    /** Fetch normalized product details for a pasted McMaster-Carr URL
     *  (or bare part number). Used by the Add-Asset wizard's Buy flow. */
    product: (url: string) =>
      fetch(`/api/vendors/mcmaster/product?url=${encodeURIComponent(url)}`).then(r =>
        jsonResponse<McMasterProductInfo>(r),
      ),
    /** Builds the backend-proxied image URL for a product (relative
     *  /v1/images/… path from `imagePath`). */
    imageUrl: (path: string) => `/api/vendors/mcmaster/image?path=${encodeURIComponent(path)}`,
  },
  referenceDesignators: {
    getAll: () => fetch('/api/reference-designators').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/reference-designators/${id}`).then(r => jsonResponse<any>(r)),
    getCategories: () =>
      fetch('/api/reference-designators/categories').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/reference-designators', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
  },
  assetVersions: {
    getAll: () => fetch('/api/asset-versions').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/asset-versions/${id}`).then(r => jsonResponse<any>(r)),
    getFormats: () =>
      fetch('/api/asset-versions/formats').then(r => jsonResponse<any[]>(r)),
  },
  inventory: {
    getAll: () => fetch('/api/inventory').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/inventory', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    /** Both counts are required by the API; `asset_id` is immutable server-side. */
    update: (id: number, counts: { quantity: number; quantity_allocated: number }) =>
      fetch(`/api/inventory/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(counts),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/inventory/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  inventoryItems: {
    getAll: () => fetch('/api/inventory-items').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/inventory-items', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    /** Both counts are required on a PUT; optional fields absent from the body
     *  are nulled server-side (absent-means-null). */
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/inventory-items/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/inventory-items/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  cages: {
    getAll: () => fetch('/api/cages').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/cages', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/cages/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/cages/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  inventoryLots: {
    getAll: () => fetch('/api/inventory-lots').then(r => jsonResponse<any[]>(r)),
    /** The lot records sitting in one cage lot — many records per cage lot. */
    getItems: (id: number) =>
      fetch(`/api/inventory-lots/${id}/items`).then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/inventory-lots', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/inventory-lots/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/inventory-lots/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
};

// Stat-configured modules: maps frontend module IDs to backend endpoints
const STAT_MODULES: Array<{ id: string; url: string; label: string; path: string }> = [
  { id: 'asset', url: '/api/assets', label: 'Total Assets', path: '/asset' },
  { id: 'bom', url: '/api/xboms', label: 'BOMs', path: '/bom' },
  { id: 'work-orders', url: '/api/work-orders', label: 'Work Orders', path: '/work-orders' },
  { id: 'purchase-orders', url: '/api/manufacturing-orders', label: 'Purchase Orders', path: '/purchase-orders' },
  { id: 'production-runs', url: '/api/production-runs', label: 'Production Runs', path: '/production-runs' },
  { id: 'unit-of-measures', url: '/api/unit-of-measures', label: 'UOMs', path: '/unit-of-measures' },
  { id: 'user-management', url: '/api/users', label: 'Users', path: '/user-management' },
];

// Fetch record counts for all stat-configured modules
export const moduleStats = async (): Promise<Record<string, number>> => {
  const results = await Promise.allSettled(
    STAT_MODULES.map(m =>
      fetch(m.url).then(r => jsonResponse<any[]>(r)).then(items => ({ id: m.id, count: items.length }))
    )
  );
  const counts: Record<string, number> = {};
  results.forEach(r => {
    if (r.status === 'fulfilled') {
      counts[r.value.id] = r.value.count;
    }
  });
  return counts;
};

// Build stat cards: the first four modules, with their actual counts (0 if none)
export function buildStatCards(counts: Record<string, number>): Array<{
  key: string;
  value: string;
  label: string;
  navigateId: string;
  count: number;
}> {
  return STAT_MODULES.slice(0, 4).map(m => ({
    key: m.id,
    value: (counts[m.id] ?? 0).toString(),
    label: m.label,
    navigateId: m.id,
    count: counts[m.id] ?? 0,
  }));
};

// Module navigation dispatcher — handles URL changes + cross-component sync.
// Internal module ids can differ from their URL slug (id 'bom' ↔ slug 'boms').
// Sub-paths carry extra segments beyond the slug, e.g. /boms/{id}/items/new.
const MODULE_SLUGS: Record<string, string> = { bom: 'boms' };
const SLUG_MODULES: Record<string, string> = { boms: 'bom' };

// The first path segment is the module; map the slug back to its module id.
// The query string is stripped first, so '/boms?asset_id=4' still resolves to
// the 'bom' module instead of becoming its own module name.
const moduleFromPath = (path: string): string => {
  const seg = path.split('?')[0].split('/').filter(Boolean)[0] ?? '';
  if (!seg || seg === 'home') return 'home';
  return SLUG_MODULES[seg] ?? seg;
};

export const moduleNavigator = {
  listeners: new Set<(moduleId: string) => void>(),

  subscribe(fn: (moduleId: string) => void) {
    this.listeners.add(fn);
    return () => { this.listeners.delete(fn); };
  },

  // Push an arbitrary path, then notify with its module so subscribers that
  // re-read window.location observe the new path.
  navigateTo(path: string) {
    const moduleId = moduleFromPath(path);
    if (window.location.pathname !== path) {
      window.history.pushState({ path }, '', path);
    }
    this.listeners.forEach(fn => fn(moduleId));
  },

  navigate(moduleId: string) {
    // Always navigate to '/' for home
    const slug = MODULE_SLUGS[moduleId] ?? moduleId;
    this.navigateTo(moduleId === 'home' ? '/' : `/${slug}`);
  },

  getCurrentPath(): string {
    return window.location.pathname;
  },

  // Get the current module from the URL — always returns 'home' for root
  getCurrentModule(): string {
    return moduleFromPath(window.location.pathname);
  },
};
