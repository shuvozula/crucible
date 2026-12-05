// ============================================
// API Service — fetches from backend, navigates between modules
// ============================================

async function jsonResponse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    const body = (await res.json()) as any;
    throw new Error(body.message ?? `API error ${res.status}: ${res.statusText}`);
  }
  const raw = await res.json();
  return (raw as any).data ?? raw; // unwrap { status, data } wrapper
}

export const api = {
  assets: {
    getAll: () => fetch('/api/assets').then(r => jsonResponse<any[]>(r)),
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
  workOrders: { getAll: () => fetch('/api/work-orders').then(r => jsonResponse<any[]>(r)) },
  purchaseOrders: { getAll: () => fetch('/api/purchase-orders').then(r => jsonResponse<any[]>(r)) },
  mboms: {
    getAll: () => fetch('/api/mboms').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/mboms/${id}`).then(r => jsonResponse<any>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/mboms', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/mboms/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/mboms/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  mbomItems: {
    getAll: () => fetch('/api/mbom-items').then(r => jsonResponse<any[]>(r)),
    getById: (id: number) => fetch(`/api/mbom-items/${id}`).then(r => jsonResponse<any>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/mbom-items', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/mbom-items/${id}`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(data),
      }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/mbom-items/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  productionRuns: { getAll: () => fetch('/api/production-runs').then(r => jsonResponse<any[]>(r)) },
  qualityRecords: { getAll: () => fetch('/api/quality-control-records').then(r => jsonResponse<any[]>(r)) },
  workInstructions: { getAll: () => fetch('/api/work-instructions').then(r => jsonResponse<any[]>(r)) },
  workCenters: { getAll: () => fetch('/api/work-centers').then(r => jsonResponse<any[]>(r)) },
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
};

// Stat-configured modules: maps frontend module IDs to backend endpoints
const STAT_MODULES: Array<{ id: string; url: string; label: string; path: string }> = [
  { id: 'asset', url: '/api/assets', label: 'Total Assets', path: '/asset' },
  { id: 'bom', url: '/api/mboms', label: 'BOM Items', path: '/bom' },
  { id: 'non-conformances', url: '/api/quality-control-records', label: 'Non-Conformances', path: '/non-conformances' },
  { id: 'work-orders', url: '/api/work-orders', label: 'Work Orders', path: '/work-orders' },
  { id: 'purchase-orders', url: '/api/manufacturing-orders', label: 'Purchase Orders', path: '/purchase-orders' },
  { id: 'production-runs', url: '/api/production-runs', label: 'Production Runs', path: '/production-runs' },
  { id: 'test-data', url: '/api/quality-control-records', label: 'Quality Records', path: '/test-data' },
  { id: 'unit-of-measures', url: '/api/unit-of-measures', label: 'UOMs', path: '/unit-of-measures' },
  { id: 'work-instructions', url: '/api/work-instructions', label: 'Instructions', path: '/work-instructions' },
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

// Build stat cards: top 4 by count (if any have data), else fallback order
export function buildStatCards(counts: Record<string, number>): Array<{
  key: string;
  value: string;
  label: string;
  navigateId: string;
  count: number;
}> {
  const withCounts = STAT_MODULES
    .filter(m => counts[m.id] > 0)
    .sort((a, b) => counts[b.id] - counts[a.id])
    .slice(0, 4);

  // Always show the top 4 default stat cards, with actual counts (0 if none)
  return STAT_MODULES.slice(0, 4).map(m => ({
    key: m.id,
    value: (counts[m.id] ?? 0).toString(),
    label: m.label,
    navigateId: m.id,
    count: counts[m.id] ?? 0,
  }));
};

// Module navigation dispatcher — handles URL changes + cross-component sync
export const moduleNavigator = {
  listeners: new Set<(moduleId: string) => void>(),

  subscribe(fn: (moduleId: string) => void) {
    this.listeners.add(fn);
    return () => { this.listeners.delete(fn); };
  },

  navigate(moduleId: string) {
    // Always navigate to '/' for home
    const url = moduleId === 'home' ? '/' : `/${moduleId}`;

    // Notify subscribers immediately (even if URL unchanged)
    this.listeners.forEach(fn => fn(moduleId));

    // Push to history (only if different from current)
    if (window.location.pathname !== url) {
      window.history.pushState({ module: moduleId }, '', url);
    }
  },

  // Get the current module from the URL — always returns 'home' for root
  getCurrentModule(): string {
    const path = window.location.pathname;
    if (path === '/' || path === '' || path === '/home') return 'home';
    return path.replace(/^\//, '');
  },
};
