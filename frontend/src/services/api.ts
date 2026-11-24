// ============================================
// API Service — fetches from backend, navigates between modules
// ============================================

async function jsonResponse<T>(res: Response): Promise<T> {
  if (!res.ok) throw new Error(`API error ${res.status}: ${res.statusText}`);
  const raw = await res.json();
  return (raw as any).data ?? raw; // unwrap { status, data } wrapper
}

export const api = {
  assets: { getAll: () => fetch('/api/assets').then(r => jsonResponse<any[]>(r)) },
  users: { getAll: () => fetch('/api/users').then(r => jsonResponse<any[]>(r)) },
  workOrders: { getAll: () => fetch('/api/work-orders').then(r => jsonResponse<any[]>(r)) },
  purchaseOrders: { getAll: () => fetch('/api/purchase-orders').then(r => jsonResponse<any[]>(r)) },
  mboms: { getAll: () => fetch('/api/mboms').then(r => jsonResponse<any[]>(r)) },
  productionRuns: { getAll: () => fetch('/api/production-runs').then(r => jsonResponse<any[]>(r)) },
  qualityRecords: { getAll: () => fetch('/api/quality-control-records').then(r => jsonResponse<any[]>(r)) },
  workInstructions: { getAll: () => fetch('/api/work-instructions').then(r => jsonResponse<any[]>(r)) },
  workCenters: { getAll: () => fetch('/api/work-centers').then(r => jsonResponse<any[]>(r)) },
  manufacturingOrders: { getAll: () => fetch('/api/manufacturing-orders').then(r => jsonResponse<any[]>(r)) },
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
