> **SUPERSEDED WORK-LOG — not a design spec.** Truncated capture of one implementation session (ends mid-sentence at line 1383); the shipped code amended the plan during implementation (dedicated `LotItem` pages + the detail Edit-toggle gate replace the planned `EditLots` view — see the authoritative spec's Step 8). Kept for provenance. Authoritative spec: `2026-12-12-cage-lots-design.md`.

1. api.ts — Add clients

After inventoryItems (currently getAll only), extend with create/update/delete, and add cages + inventoryLots:

  inventoryItems: {
    getAll: () => fetch('/api/inventory-items').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) =>
      fetch('/api/inventory-items', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(data) }).then(r => jsonResponse<any>(r)),
    /** Both counts are required on PUT; optional fields not present are nulled out. */
    update: (id: number, data: Record<string, unknown>) =>
      fetch(`/api/inventory-items/${id}`, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(data) }).then(r => jsonResponse<any>(r)),
    delete: (id: number) =>
      fetch(`/api/inventory-items/${id}`, { method: 'DELETE' }).then(r => jsonResponse<any>(r)),
  },
  cages: {
    getAll: () => fetch('/api/cages').then(r => jsonResponse<any[]>(r)),
    create: (data: Record<string, unknown>) => fetch('/api/cages', {...}).then(...),
    update: (id, data) => ...,
    delete: (id) => ...,
  },
  inventoryLots: {
    getAll: () => fetch('/api/inventory-lots').then(r => jsonResponse<any[]>(r)),
    create/update/delete similarly
  },

2. types/index.ts — Cage + InventoryLot interfaces

Wire format is snake_case (matching UnitOfMeasure which uses created_at/updated_at):

export interface Cage {
  id: number;
  code: string;
  name: string;
  created_at: string;
  updated_at: string;
}

export interface InventoryLot {
  id: number;
  cage_id: number;
  cage_code?: string;
  cage_name?: string;
  lot_number: string;
  created_at: string;
  updated_at: string;
}

Hmm — are these types even used? The plan says "shared shapes go in types/index.ts (used by 2 pages)." Inventory.tsx uses local LotRow/StockRow interfaces (snake_case). Cages.tsx will define its own row types locally, or use Cage/InventoryLot. To honor the plan: put Cage + InventoryLot in types/index.ts and use them in Cages.tsx and Inventory.tsx. Inventory.tsx's LotRow gains inventory_lot_id: number | null. EditLots uses InventoryLot for the catalog list. OK.

3. App.tsx — case 'cages'

import Cages from './pages/Cages';
...
      case 'inventory': return <Inventory />;
      case 'cages': return <Cages />;

4. Sidebar.tsx — Nest under Inventory

Add Warehouse to the lucide imports. Add a nested child block after the asset-genealogy block:

            {mod.id === 'inventory' && (
              // Nested child — cage catalog, no top-level row of its own.
              <button
                type="button"
                className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                  activeModule === 'cages' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                }`}
                onClick={() => goTo('cages')}
              >
                <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Warehouse className="w-5 h-5" /></span>
                <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : '...'}`}>Cages</span>
              </button>
            )}

Wait — goTo('cages') calls moduleNavigator.navigate('cages') → MODULE_SLUGS['cages'] ?? 'cages' → '/cages'. And onNavigate('cages') → App's setActivePage('cages') → case 'cages' → Cages. activeModule === 'cages' — but when navigating to /cages/5, App's activePage becomes 'cages' (moduleFromPath returns 'cages'). Good. Also when activeModule is 'inventory', should the inventory parent be highlighted while on /cages? The genealogy precedent: the parent 'asset' is only highlighted when activeModule === 'asset'. Same behavior — acceptable (copies the precedent).

5. Cages.tsx — New page

Structure (following Inventory.tsx's subpath ownership + UOMManagement's CRUD):

- Routes: /cages list; /cages/{id} detail with that cage's lots.
- readCageId(): seg[0] === 'cages', seg[1] is an integer.
- Subscribe to popstate + moduleNavigator.subscribe.
- Data: cages (getAll), lots (inventoryLots.getAll()), for list counts + detail rows.
- List view: DataPage columns: code, name, lot_count (computed client-side), created/updated? Keep: code, name, lots count. renderCell for lot count. onRowClick → navigateTo(/cages/${id}). onRowAction for delete (cage delete confirm: "its lots go with it, and lot records keep their stock but lose the cage-lot link").
- Add cage: form view (showForm) like UOMManagement — code + name. Or inline? UOMManagement uses a full form view with showForm toggle. Copy that (simpler and house style).
- Detail view (/cages/{id}): Back to Cages; header with cage code — name; table of that cage's lots (lot_number, assigned asset? — hmm, "assigned" info: lot records holding this cage lot. That requires inventoryItems.getAll() to map lot_id → asset. Useful: show what's assigned. Per the plan, detail "lists its inventory lots with add/edit/delete." Assignment display isn't in the plan's detail spec but is natural… ultra: keep it minimal — plan says add/edit/delete of lots. But showing "assigned to ASSET-xxx" is one fetch + a map. Hmm. EditLots picker needs the assigned set anyway. On the Cages detail, show a Lot Number + Assigned (asset code, via inventoryItems + cages? no — via inventoryItems rows which carry asset_code) column. inventoryItems.getAll() rows carry asset_code/asset_name. One fetch, cheap, and makes the page actually useful (you can see why a lot isn't in the dropdown). Include it — it's the difference between a catalog you can reason about and a blind list. Actually wait — ponytail ultra says push back on parts the need doesn't justify. The user asked for "specific lots from the inventory cage" + assignable dropdown. Seeing assignment on the cage detail is… the delete confirm mentions cascade; if you can't see what's assigned, deletion becomes scary. Include the Assigned column. One fetch + a map, about 6 lines.
- Lot add form (inline at top of detail, or small form): cage_id fixed, lot_number input. Lot edit: inline row form (lot_number input + Save/Cancel) — PUT with just lot_number (merge semantics!). Lot delete: confirm ("assigned lot records keep their stock; the link clears").
- Cage edit? The plan doesn't call for cage editing on the detail. PUT exists in the API + tests. UI: skip cage rename UI? Hmm — plan §Step 7 says detail "lists its inventory lots with add/edit/delete" — cage-level edit not mentioned. Ultra: skip cage edit UI (API supports it; can add later). Actually… a cage catalog page where you can create/delete but not rename is a bit odd, but YAGNI — the form is one PUT away. Skip. Wait — actually, let me reconsider: "add/edit/delete" was about lots. For cages: create + delete only. OK.

State management:
const Cages: React.FC = () => {
  const [cages, setCages] = useState<Cage[]>([]);
  const [lots, setLots] = useState<InventoryLot[]>([]);
  const [items, setItems] = useState<...lot records...>([]);  // for Assigned column — actually need inventoryItems.getAll()
  ...
}

Hmm, getting big. Let me simplify: the Assigned column needs lot_id → asset_code mapping from inventoryItems. Fetch all three lists on mount + refreshKey. About 40 lines of fetch logic. Manageable.

Actually — do I really need the Assigned column? Let me weigh it: the cage detail without it shows only lot numbers. When you delete a cage lot that's assigned, the confirm says "the assignment clears." With the column you see the impact beforehand. The EditLots picker shows unassigned-only — from the cage page you can't see which are assigned. I think it's justified (the user's mental model: "specific lots from the inventory cage" — knowing what's in them is core). Include it, but keep it minimal: 1 fetch, map, render cell.

Detail view layout (not DataPage — custom like InventoryDetail):
- Back button → navigateTo('/cages')
- Header: {cage.code} | {cage.name}
- Section: lot table + "Add Lot" inline form (lot_number text input + button)
- Rows: lot_number | Assigned (asset_code — asset_name or renderValue(null)) | Edit (inline) | Delete
- refreshKey pattern for re-fetching after writes.

List view (DataPage):
- title "Cages", addButtonLabel "Add Cage", onAddClick → showForm
- columns: code, name, lot_count; columnLabels { lot_count: 'Cage Lots' }
- renderCell for lot_count: lots.filter(l => l.cage_id === item.id).length
- onRowClick → navigateTo(/cages/${item.id})
- onRowAction delete button → confirm → api.cages.delete → refreshKey

Form view (showForm): code + name inputs, submit → api.cages.create → back to list + refresh (copy UOMManagement's success/timeout? Simpler: setForm null + refreshKey+1 immediately, no success timeout — Inventory.tsx does setForm(null) + refreshKey immediately. Copy Inventory's simpler pattern.)

Routing sync:
const [cageId, setCageId] = useState<number | null>(readCageId());
useEffect(() => {
  const sync = () => setCageId(readCageId());
  window.addEventListener('popstate', sync);
  const unsub = moduleNavigator.subscribe(sync);
  return () => { window.removeEventListener('popstate', sync); unsub(); };
}, []);

When cageId != null → render detail (resolve cage from cages list; if not found after load → show loading or "not found"). Detail needs the cage row: const cage = cages.find(c => c.id === cageId). If cages is still loading → spinner-ish (DataPage has a loading state; custom view can render a simple loading text). Keep it simple: if cageId && !cage → render null-ish/<div className="p-6 text-sm text-[#71717a]">Loading…</div>? If fetch errored… keep it minimal: render Loading text while loading.

Back handler: navigateTo('/cages') + reset showForm.

Delete flow:
- Cage delete: confirm {title: 'Delete Cage', message: Remove cage "${code} — ${name}"?, infoMessage: 'Its cage lots are deleted with it. Lot records keep their stock but lose the cage-lot link.', confirmLabel 'Delete', confirmVariant 'red', icon 'warning'} → api.cages.delete(id) → refreshKey. If deleting the currently open cage detail → also navigateTo('/cages')? Delete is only on list rows (onRowAction) — detail has no delete button (minimal). OK.
- Lot delete: confirm {title: 'Delete Cage Lot', message: Remove lot "${lot_number}" from this cage?, infoMessage: 'A lot record assigned to it keeps its stock and loses the cage-lot link.'} → api.inventoryLots.delete(id) → refreshKey.

Lot add: form with lot_number input; submit → api.inventoryLots.create({cage_id: cage.id, lot_number}) → refreshKey; clear input. Error display (e.g., duplicate → 422 message).
Lot edit: state editingLotId + editNumber; row swaps to input + Save/Cancel; save → api.inventoryLots.update(id, {lot_number}) → refreshKey.

6. Inventory.tsx changes

a) Add inventory_lot_id: number | null; to LotRow.

b) readEditLots():
/** `/inventory/{id}/lots` — the Edit-Lot page. Same sub-path ownership as readInventoryId. */
const readEditLots = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'inventory' || seg[1] == null || seg[2] !== 'lots') return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

c) Main Inventory component: track editLotsId:
const [editLotsId, setEditLotsId] = useState<number | null>(readEditLots());
useEffect(() => {
  const sync = () => { setDeepLinkId(readInventoryId()); setEditLotsId(readEditLots()); };
  ...
Wait — readInventoryId() returns id even for /inventory/5/lots (seg[1] = '5', seg[0] = 'inventory'). So deepLinkId is non-null AND editLotsId is non-null. Rendering order: if (editLotsId != null) return <EditLots .../> before if (detail) return <InventoryDetail .../>. And the deep-link sync effect sets both.

But note: /inventory/{id} (no lots) — readEditLots returns null → detail. /inventory/{id}/lots → both parse; EditLots wins. Back from EditLots: navigateTo(/inventory/${id}) → sync sets editLotsId to null → detail re-renders.

Also, the existing sync effect (lines 118-123) only sets deepLinkId. Update it to set both.

EditLots needs the stock row (for asset_id + header label): resolve from items list by editLotsId, like detail. If not found (e.g., pasted URL to a deleted row) → fall back to list? detail becomes null → list renders. Same for EditLots: const editRow = items.find(r => r.id === editLotsId) ?? null; if (editLotsId != null && editRow) return <EditLots row={editRow} .../>; If editLotsId is set but row not found (loading) → render nothing/continue? During initial load items=[] → editRow is null → falls through to DataPage list render — a flash of list for a pasted URL. Hmm. detail has the same issue today (deepLinkId set, items loading → detail null → list renders, then detail appears). Existing behavior — accept the same flash for consistency. Actually wait, for deepLinkId the list renders momentarily… yeah, existing quirk. Match it.

d) InventoryDetail: "Edit Lots" button in Lots & Containers section header:
<div className="flex items-center justify-between mb-1">
  <h3 ...>Lots &amp; Containers</h3>
  <button type="button" onClick={() => moduleNavigator.navigateTo(`/inventory/${row.id}/lots`)} className="...">Edit Lots</button>
</div>
Also the Cage Lot column in the read-only table. Needs the cage-lot map: id → "CAGE-XX · LOT-YY". InventoryDetail receives lots as props; the map needs inventoryLots + cages data. Where to fetch? Options: (1) fetch in the main Inventory component (alongside lots effect) and pass down; (2) fetch inside InventoryDetail. Main component already fetches inventoryItems for lotCount; add one effect that fetches inventoryLots + cages when detail is open…

Simplest: in main Inventory component, add state cageLotLabels: Map<number, string> — fetch inventoryLots.getAll() + cages.getAll() once on mount (small tables), build id → ${cage_code} · ${lot_number} map, pass to InventoryDetail. EditLots fetches its own data anyway (needs the full lot objects for the picker).

Actually EditLots needs more: the assigned set (from inventoryItems.getAll()) + the lot catalog (with cage codes for sub-labels) + its own items. Self-fetching inside EditLots is cleaner (like other form views). Detail only needs labels — pass cageLotLabel: (id: number | null) => React.ReactNode? Or pass a lotCatalog array. Hmm, minimal: main component fetches inventoryLots.getAll() once on mount → state cageLots: InventoryLot[]; InventoryDetail receives a cageLots prop; renders cell: look up lot by inventory_lot_id → ${cage_code} · ${lot_number}… but cage_code is on the inventory-lots row (enriched by the API's to_json!). The inventory-lots list is enriched with cage_code/cage_name — no need to fetch cages for labels.

So: main Inventory fetches cageLots once on mount ( alongside the lotCount effect), passes to InventoryDetail for the Cage Lot column. EditLots fetches its own inventoryLots + inventoryItems (needs fresh assigned set after writes).

e) Cage Lot column in detail table: header ['Lot', 'License Plate', ..., 'Work Order', 'Cage Lot']? Where to place — after 'Lot'? The plan says "add a Cage Lot column." Put it right after 'Lot' (identity columns adjacent): ['Lot', 'Cage Lot', 'License Plate', ...]. Cell:
<td className="py-2 px-3 whitespace-nowrap">{renderValue(cageLotLabel(l.inventory_lot_id))}</td>
Where cageLotLabel returns a string or null:
const cageLot = cageLots.find((c) => c.id === l.inventory_lot_id);
{cageLot ? `${cageLot.cage_code} · ${cageLot.lot_number}` : renderValue(null)}
Inline it.

f) EditLots component (new, co-located):

/** The Edit-Lot page: full CRUD on this asset's lot records + cage-lot
 *  assignment from the catalog dropdown. `/inventory/{id}/lots`. */
const EditLots: React.FC<{ row: StockRow; onBack: () => void }> = ({ row, onBack }) => {
  const [lots, setLots] = useState<LotRow[]>([]);
  const [catalog, setCatalog] = useState<InventoryLot[]>([]);   // cage-lot catalog
  const [allItems, setAllItems] = useState<any[]>([]);          // for the assigned set
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [form, setForm] = useState<LotForm | null>(null); // editing/add form state
  const [adding, setAdding] = useState(false);
  const [saving, setSaving] = useState(false);
  const { confirm: showConfirm } = useDialog();
  ...
};

This is getting big. Let me design the EditLots UI concretely and minimally:

- Back link → onBack (navigateTo(/inventory/${row.id})).
- Header: {row.asset_code} | {row.asset_name} — Lots & Containers.
- Table: existing columns + Cage Lot. Each row: Edit button (swaps row to inline form) + Delete button.
- Inline edit form: quantity, allocated, plate, lot number, serial, supplier lot, manufacture date, expiry date, cage-lot SearchSelect. Save/Cancel. Save → api.inventoryItems.update(id, {quantity, quantity_allocated, ...all fields, inventory_lot_id}) → refreshKey.
  - Note: PUT requires quantity + quantity_allocated present; other fields not present → nulled out. So the edit form must send all fields (initialize form from row).
- Add form (toggle button "Add Lot"): same fields, asset_id fixed; POST → refreshKey.
- Cage-lot picker per row/form: SearchSelect with fetchQuery narrowing to unassigned ∪ current:
fetchQuery={(q) =>
  api.inventoryLots.getAll().then((data) => {
    const rows = (Array.isArray(data) ? data : []) as InventoryLot[];
    // One cage lot belongs to one lot record: offered options are the
    // unassigned ones plus whatever this form already holds.
    const held = new Set(allItems.filter((it) => it.id !== editingId && it.inventory_lot_id != null).map((it) => it.inventory_lot_id));
    const current = form?.inventory_lot_id ?? null;
    return rows
      .filter((l) => !held.has(l.id) || l.id === current)
      .filter((l) => !q || `${l.lot_number} ${l.cage_code}`.toLowerCase().includes(q.toLowerCase()))
      .slice(0, 50)
      .map((l) => ({ id: l.id, label: l.lot_number, sublabel: l.cage_code }));
  })
}
Wait — the held set: lots assigned to other records (excluding the record being edited). allItems.filter(it => it.id !== editingId && it.inventory_lot_id != null). For add form, editingId is null → all assigned are held. Current pick is always offered.

selectedLabel: current pick's label: catalog.find(l => l.id === form.inventory_lot_id) → ${cage_code} · ${lot_number}; onClear → set inventory_lot_id to null.

Hmm — SearchSelect shows selectedLabel above the input and a clear button. Good.

Form state shape:
interface LotForm {
  quantity: string;
  quantity_allocated: string;
  license_plate_number: string;
  lot_number: string;
  serial_number: string;
  supplier_lot_number: string;
  manufacture_date: string;   // dayOnly format YYYY-MM-DD
  expiration_date: string;
  inventory_lot_id: number | null;
}
Initialize from LotRow: dayOnly(manufacture_date) ?? '', etc.

Payload on save:
{
  quantity: Number(form.quantity || 0),
  quantity_allocated: Number(form.quantity_allocated || 0),
  license_plate_number: form.license_plate_number.trim(),
  lot_number: form.lot_number.trim(),
  serial_number: form.serial_number.trim(),
  supplier_lot_number: form.supplier_lot_number.trim(),
  manufacture_date: form.manufacture_date || null,   // '' → omit? backend parse_day: opt_str '' → None. Send ''? JSON '' → opt_str filters empty → None. Send the string as-is; '' is treated as absent. Simpler: send raw strings; backend handles ''.
  expiration_date: ...,
  inventory_lot_id: form.inventory_lot_id,
}
Backend: opt_str treats "" as absent → null. parse_day("") → None. inventory_lot_id: null → unassign. So send strings directly (trimmed), and inventory_lot_id as number|null.

Add: POST with asset_id: row.asset_id + same payload.

EditLots data fetching:
const refresh = () => {
  Promise.all([api.inventoryItems.getAll(), api.inventoryLots.getAll()])
    .then(([items, catalog]) => { ... })
};
useEffect(() => { ...fetch... }, [refreshKey]);
Actually one effect keyed on refreshKey (skip 0? no — EditLots mounts fresh; fetch on mount). Lots for this asset: filter items by asset_id === row.asset_id. Catalog: all lots. allItems: all items (for assigned set).

State: items (all lot records), catalog. Derive: myLots = items.filter(l => l.asset_id === row.asset_id); held set from items.

Row re-targeting (Back/forward between rows): useEffect on row.id → reset editing/add state, like InventoryDetail.

Delete: confirm → api.inventoryItems.delete(id) → refreshKey. Info message: assignment clears? Deleting a lot record frees its cage lot. Message: 'The cage-lot assignment, if any, is freed with it.'

g) Wire in main component render:
if (editLotsId != null) {
  const editRow = items.find((r) => r.id === editLotsId) ?? null;
  if (editRow) {
    return <EditLots row={editRow} onBack={handleEditLotsBack} />;
  }
}
if (detail) { ... existing ... }
handleEditLotsBack:
const handleEditLotsBack = () => {
  setError(null);
  setRefreshKey((k) => k + 1);
  if (readEditLots() !== null) moduleNavigator.navigateTo(`/inventory/${readEditLots()}`);
};
Hmm — navigateTo(/inventory/${editLotsId})? editLotsId state. But note: after navigating back to /inventory/{id}, deepLinkId re-syncs → detail renders. Also existing handleBack navigates to '/inventory' when readInventoryId() !== null — for /inventory/5/lots, readInventoryId() returns 5 (not null!) — existing handleBack (detail's Back) would navigateTo('/inventory')… but handleBack is only used from the detail view, which isn't rendered during /lots. EditLots has its own back. OK.

Wait, subtle point: existing sync effect sets deepLinkId = readInventoryId() — for /inventory/5/lots deepLinkId = 5. My render order checks editLotsId first → EditLots renders. Good. But detail is also resolved (items.find id===5) — unused while EditLots renders. No problem.

Also: clicking a row navigates to /inventory/{id} — readEditLots returns null → no problem.

One more: Inventory's handleBack bumps refreshKey, which re-fetches inventory list. EditLots' onBack should also bump refreshKey so the detail's lots refresh after edits. Yeah — handleEditLotsBack bumps refreshKey. But the refreshKey effect re-fetches api.inventory (items). EditLots' own data is internal. When returning to detail, the lots effect depends on [detail] — detail object identity changes after refetch → lots refetch. OK good.

Also the lotCount effect (fetches inventoryItems count on mount) — after EditLots writes, the count is stale until remount. Minor; refreshKey effect only re-fetches items. Could include lotCount refetch in the refreshKey effect… existing comment says "Lots change only through the inventory-items API (no UI writes them yet)" — now there IS a UI. Update: make the lotCount effect depend on refreshKey too:
useEffect(() => {
  let cancelled = false;
  api.inventoryItems.getAll()
    .then((data) => { if (!cancelled && Array.isArray(data)) setLotCount(data.length); })
    .catch(() => {});
  return () => { cancelled = true; };
}, [refreshKey]);
Change deps from [] to [refreshKey] and update comment ("lots can now change through the Edit-Lot page"). Small and correct.

And the cageLots fetch (new): once on mount + on refreshKey (labels can change when catalog is edited… catalog edits happen on Cages page; going back to inventory remounts? App re-renders pages with key={activePage} — switching modules unmounts. cageLots fetch on mount is sufficient; but cage-lot assignment changes happen in EditLots (same page, no remount). Labels are derived from catalog (lot_number + cage_code) — assignment changes don't alter catalog labels. Mount-only is fine. But if user edits catalog on Cages page then comes back — page remounts (key change) → refetch. Good: mount-only.

Hmm wait — does App actually remount pages on module switch? <div key={activePage}>{renderPage()}</div> — key change remounts. Yeah.

h) Imports for Inventory.tsx: InventoryLot type from '../types'.

Now — does Inventory.tsx's LotRow need created_at/updated_at? No.

Let me also recheck the SearchSelect usage signature: props fetchQuery, onSelect, selectedLabel, onClear, placeholder. onSelect receives SearchSelectOption {id, label, sublabel?, meta?}.

EditLots row-level layout: table with inline edit is cramped. Alternative (house style): InventoryDetail swaps read-only grid → form. XBomItem? Per plan "per-row Edit swaps the row to an inline form." For 9 fields, an inline form within a table row is ugly. Better: per-row edit expands a form panel below the row (colspan row), or when editingId is set, the table hides and a full form section renders. Simplest and cleanest: when editingId != null → render the edit form (same layout as add form) instead of the table; same for adding. So three modes: table (default), edit form, add form. This mirrors InventoryDetail's grid↔form swap and UOM's list↔form. Less code than colspan gymnastics.

Actually — combine add/edit into one form component (LotFormView) with optional initial values. Mode state: view: {kind:'table'} | {kind:'add'} | {kind:'edit', id}. Simpler: editing: LotRow | null and adding: boolean; form state initialized on transition.

Let me write EditLots:

/** Edit-Lot page form state — strings for inputs, `dayOnly` dates. */
interface LotForm {
  quantity: string;
  quantity_allocated: string;
  license_plate_number: string;
  lot_number: string;
  serial_number: string;
  supplier_lot_number: string;
  manufacture_date: string;
  expiration_date: string;
  inventory_lot_id: number | null;
}

const lotFormFromRow = (l: LotRow): LotForm => ({
  quantity: String(l.quantity),
  quantity_allocated: String(l.quantity_allocated),
  license_plate_number: l.license_plate_number ?? '',
  lot_number: l.lot_number ?? '',
  serial_number: l.serial_number ?? '',
  supplier_lot_number: l.supplier_lot_number ?? '',
  manufacture_date: dayOnly(l.manufacture_date) ?? '',
  expiration_date: dayOnly(l.expiration_date) ?? '',
  inventory_lot_id: l.inventory_lot_id,
});

const EMPTY_LOT_FORM: LotForm = { quantity: '', quantity_allocated: '', license_plate_number: '', lot_number: '', serial_number: '', supplier_lot_number: '', manufacture_date: '', expiration_date: '', inventory_lot_id: null };

lotPayload(form, assetId?) → Record:
const lotPayload = (f: LotForm) => ({
  quantity: Number(f.quantity || 0),
  quantity_allocated: Number(f.quantity_allocated || 0),
  license_plate_number: f.license_plate_number,
  lot_number: f.lot_number,
  serial_number: f.serial_number,
  supplier_lot_number: f.supplier_lot_number,
  manufacture_date: f.manufacture_date,
  expiration_date: f.expiration_date,
  inventory_lot_id: f.inventory_lot_id,
});
'' is treated as absent by backend opt_str/parse_day.

EditLots component:

const EditLots: React.FC<{ row: StockRow; onBack: () => void }> = ({ row, onBack }) => {
  const [items, setItems] = useState<LotRow[]>([]);
  const [catalog, setCatalog] = useState<InventoryLot[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);
  // One of: table (both null), add form, edit form for `editing`.
  const [adding, setAdding] = useState(false);
  const [editing, setEditing] = useState<LotRow | null>(null);
  const [form, setForm] = useState<LotForm>(EMPTY_LOT_FORM);
  const [saving, setSaving] = useState(false);
  const { confirm: showConfirm } = useDialog();

  const fetchAll = () => {
    Promise.all([api.inventoryItems.getAll(), api.inventoryLots.getAll()])
      .then(([lotRows, cageLots]) => {
        setItems(Array.isArray(lotRows) ? lotRows : []);
        setCatalog(Array.isArray(cageLots) ? cageLots : []);
        setLoading(false);
      })
      .catch((err) => { setError(err.message); setLoading(false); });
  };
  useEffect(() => { fetchAll(); }, [refreshKey]);

Hmm — fetchAll on mount: useEffect(fetchAll, [refreshKey]) runs on mount (refreshKey initial 0) → fetches. Bumping refreshKey re-fetches. OK, single effect. But eslint exhaustive-deps would complain about fetchAll — no lint configured, no problem. Actually, to keep the "re-fetch after writes" pattern (house uses refreshKey effect with if (refreshKey === 0) return; guard + separate mount effect)… Inventory main uses both patterns. Simpler: one effect [refreshKey] that always fetches. Good.

Wait — but after save (refreshKey bump), editing/adding state should close. handleSave: on success → setEditing(null); setAdding(false); setRefreshKey+1.

Row re-targeting on row.id change (Back/forward):
useEffect(() => {
  setAdding(false);
  setEditing(null);
  setError(null);
}, [row.id]);

Derived:
const myLots = items.filter((l) => l.asset_id === row.asset_id);
const heldElsewhere = new Set(items.filter((l) => l.id !== editing?.id && l.inventory_lot_id != null).map((l) => l.inventory_lot_id));
const cageLotLabel = (id: number | null) => {
  if (id == null) return null;
  const c = catalog.find((l) => l.id === id);
  return c ? `${c.cage_code} · ${c.lot_number}` : null;
};

Picker fetchQuery:
const pickerQuery = (q: string, currentId: number | null) =>
  api.inventoryLots.getAll().then((data) => {
    const rows: InventoryLot[] = Array.isArray(data) ? data : [];
    const current = catalog.find((l) => l.id === currentId);
    return rows
      .filter((l) => !heldElsewhere.has(l.id) || l.id === currentId)
      .filter((l) => !q || `${l.lot_number} ${l.cage_code ?? ''}`.toLowerCase().includes(q.toLowerCase()))
      .slice(0, 50)
      .map((l) => ({ id: l.id as number, label: l.lot_number, sublabel: l.cage_code ?? undefined }));
  });
Hmm — fetching inside fetchQuery hits the API per keystroke (debounced 250ms). House SearchSelect usage fetches server-side per query (api.assets.getAll(q)). But narrowing needs heldElsewhere from items — client-side. Fetching getAll() fresh per query is correct (assigned set can change) and cheap (small table). But could also use the catalog state (fetched on mount/refresh) — stale after writes? refreshKey bumps re-fetch catalog. heldElsewhere derives from items (also refreshed). Using state avoids extra fetches:

fetchQuery={(q) => Promise.resolve(
  catalog
    .filter((l) => !heldElsewhere.has(l.id) || l.id === (form.inventory_lot_id ?? null))
    .filter(...)
    .map(...)
)}
But fetchQuery must return a Promise — Promise.resolve(...) or an async wrapper. House pattern returns api.*.then. Since catalog state is fresh enough (refreshed after each write), use it. But heldElsewhere depends on editing?.id — for add form editing is null → all held are excluded. Current pick: form.inventory_lot_id. Good.

Actually wait — subtle point: for the edit form, current pick = editing.inventory_lot_id (form is initialized from there). Use form.inventory_lot_id uniformly. OK.

Save handler:
const handleSave = async (e: React.FormEvent) => {
  e.preventDefault();
  setError(null);
  setSaving(true);
  try {
    const payload = lotPayload(form);
    if (editing) {
      await api.inventoryItems.update(editing.id, payload);
    } else {
      await api.inventoryItems.create({ ...payload, asset_id: row.asset_id });
    }
    setEditing(null);
    setAdding(false);
    setRefreshKey((k) => k + 1);
  } catch (err: unknown) {
    setError(err instanceof Error ? err.message : 'Failed to save the lot record');
  } finally {
    setSaving(false);
  }
};

Delete:
const handleDelete = async (l: LotRow) => {
  try {
    await showConfirm({
      title: 'Delete Lot Record',
      message: `Remove the lot record${l.lot_number ? ` "${l.lot_number}"` : ` #${l.id}`} for "${row.asset_code}"?`,
      infoMessage: l.inventory_lot_id != null ? 'Its cage-lot assignment is freed with it.' : 'This action cannot be undone.',
      confirmLabel: 'Delete',
      confirmVariant: 'red',
      icon: 'warning',
    });
    await api.inventoryItems.delete(l.id);
    setRefreshKey((k) => k + 1);
  } catch { /* User cancelled */ }
};

Render:
- If loading → simple text? DataPage handles loading for lists; custom views: InventoryDetail doesn't have a loading state (data is already loaded). EditLots fetches on its own — need a loading guard: if (loading) return <div className="p-6 text-sm text-[#71717a]">Loading…</div>; Hmm, house style? Keep it minimal: render table area only when !loading; show error banner always.

Layout:
return (
  <div className="p-6">
    <div className="flex items-center gap-4 mb-6">
      <button onClick={onBack} className="...">← Back to {row.asset_code}</button>
      <h2 className="text-xl font-semibold text-[#fafafa]">{row.asset_code}<span className="text-violet-400"> | {row.asset_name}</span> — Lots</h2>
      {!adding && !editing && (
        <button type="button" onClick={() => { setForm(EMPTY_LOT_FORM); setAdding(true); }} className="ml-auto ...violet border...">Add Lot</button>
      )}
    </div>
    {error && <banner/>}
    {(adding || editing) ? (
      <form onSubmit={handleSave} className="max-w-2xl space-y-4">
        <h3>{editing ? `Edit Lot #${editing.id}` : 'New Lot Record'}</h3>
        grid md:grid-cols-2 gap-4:
          Quantity on hand * (number)
          Allocated (number)
          License plate
          Lot number
          Serial number
          Supplier lot
          Mfg date (type="date")
          Expiry date (type="date")
        cage-lot picker (full width):
          <div>
            <label className={labelClass}>Cage lot</label>
            {form.inventory_lot_id != null && (
              <div className="mb-2 ..."> selectedLabel chip + clear
            )}
            <SearchSelect
              fetchQuery={(q) => Promise.resolve(pickOptions(q))}
              onSelect={(o) => setForm((p) => ({ ...p, inventory_lot_id: o.id }))}
              selectedLabel={form.inventory_lot_id != null ? cageLotLabel(form.inventory_lot_id) : null}
              onClear={form.inventory_lot_id != null ? () => setForm((p) => ({ ...p, inventory_lot_id: null })) : undefined}
              placeholder="Search cage lots…"
            />
            <p className="mt-1 text-xs text-[#71717a]">Only unassigned cage lots are offered — one cage lot belongs to one lot record.</p>
          </div>
        buttons: Save/Cancel
      </form>
    ) : (
      table (myLots) with Cage Lot column + Edit/Delete row buttons
    )}
  </div>
);

  },
  cages: {
    getAll: () => fetch('/api/cages').then(r => jsonResponse<any[]>(r)),
    create: ... POST /api/cages
    update: ... PUT /api/cages/{id}
    delete: ... DELETE /api/cages/{id}
  },
  inventoryLots: {
    getAll: () => fetch('/api/inventory-lots').then(r => jsonResponse<any[]>(r)),
    create: ... POST /api/inventory-lots
    update: ... PUT /api/inventory-lots/{id}
    delete: ... DELETE /api/inventory-lots/{id}
  },

Now let me check on the background test run… it'll notify me. Continue writing frontend files. Order: api.ts edit, types edit, App.tsx edit, Sidebar edit, Cages.tsx new, Inventory.tsx edits. All files have been Read in this session.  Let me write the edits. api.ts: replace the inventoryItems block and add cages/inventoryLots after it.

Old:
  inventoryItems: {
    getAll: () => fetch('/api/inventory-items').then(r => jsonResponse<any[]>(r)),
  },
};
New:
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

types/index.ts — append at end:
/** A physical storage cage — the catalog the Edit-Lot dropdown draws from. */
export interface Cage {
  id: number;
  code: string;
  name: string;
  created_at: string;
  updated_at: string;
}

/** One row of `GET /api/inventory-lots`: a cage lot — physical identity +
 *  location, no quantity. List/detail rows carry the cage's code and name. */
export interface InventoryLot {
  id: number;
  cage_id: number;
  cage_code?: string;
  cage_name?: string;
  lot_number: string;
  created_at: string;
  updated_at: string;
}

App.tsx: import + case.

Sidebar.tsx: Warehouse import + nested block.

Cages.tsx: new file (Write).

Inventory.tsx: multiple edits:
1. Import InventoryLot type.
2. Add inventory_lot_id to LotRow.
3. readEditLots after readInventoryId.
4. Main component: editLotsId state + sync; cageLots state + fetch; lotCount deps; handleEditLotsBack; render order; pass cageLots to InventoryDetail.
5. InventoryDetail: props + section header button + Cage Lot column + comment update.
6. EditLots + LotForm helpers (append before export default Inventory;? EditLots is used in Inventory component's render — function component defined later in the file? JS function declarations are hoisted; const EditLots: React.FC = ... is NOT hoisted — but it's only referenced inside Inventory's render callback, which runs after module evaluation. The module-level const must be initialized before Inventory renders — module evaluation defines all consts top-to-bottom; Inventory's render happens at runtime after the entire module is evaluated. So placing EditLots after Inventory (like InventoryDetail which is defined after Inventory) works. InventoryDetail is defined at line 455, after Inventory (line 99) and referenced inside Inventory's render. Same pattern. Place EditLots + LotForm helpers after InventoryDetail, before export default.

Now let me carefully write out all Inventory.tsx edits.

Edit A — imports (line 1-10 area):
Old:
import DataPage, { renderValue } from './DataPage';
New:
import DataPage, { renderValue } from './DataPage';
import type { InventoryLot } from '../types';

Edit B — LotRow:
Old:
  parent_work_order_id: number | null;
}
New:
  parent_work_order_id: number | null;
  /** The cage lot this stock sits in, if assigned. */
  inventory_lot_id: number | null;
}
Wait — parent_work_order_id: number | null;\n} — unique? LotRow ends with that. StockRow doesn't have parent_work_order_id. Yeah, unique.

Edit C — readEditLots after readInventoryId:
Old:
/** `/inventory/{id}` — App switches on the first path segment only, so this page
 *  owns the sub-path, exactly as Assets owns `/asset/{id}`. */
const readInventoryId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'inventory' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};
New: same + readEditLots:
/** `/inventory/{id}` — App switches on the first path segment only, so this page
 *  owns the sub-path, exactly as Assets owns `/asset/{id}`. */
const readInventoryId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'inventory' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

/** `/inventory/{id}/lots` — the Edit-Lot page for one stock row. Wins over
 *  `readInventoryId` in the render order below, which also parses this path. */
const readEditLots = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'inventory' || seg[1] == null || seg[2] !== 'lots') return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

Edit D — state + effects. Old:
  const [deepLinkId, setDeepLinkId] = useState<number | null>(readInventoryId());

  useEffect(() => {
    const sync = () => setDeepLinkId(readInventoryId());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);
New:
  const [deepLinkId, setDeepLinkId] = useState<number | null>(readInventoryId());
  /** The Edit-Lot page's stock row — `/inventory/{id}/lots` resolves here. */
  const [editLotsId, setEditLotsId] = useState<number | null>(readEditLots());

  useEffect(() => {
    const sync = () => { setDeepLinkId(readInventoryId()); setEditLotsId(readEditLots()); };
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

Edit E — lotCount effect deps + comment. Old:
  // The status strip's lot total. Lots change only through the inventory-items
  // API (no UI writes them yet), so one fetch on mount is enough.
  useEffect(() => {
    let cancelled = null...
Exact old text (lines 152-160):
  // The status strip's lot total. Lots change only through the inventory-items
  // API (no UI writes them yet), so one fetch on mount is enough.
  useEffect(() => {
    let cancelled = false;
    api.inventoryItems.getAll()
      .then((data) => { if (!cancelled && Array.isArray(data)) setLotCount(data.length); })
      .catch(() => {});
    return () => { cancelled = true; };
  }, []);
New:
  // The status strip's lot total. The Edit-Lot page writes lots, so re-fetch
  // whenever the page's own refreshKey moves (Back into this page re-mounts).
  useEffect(() => {
    let cancelled = false;
    api.inventoryItems.getAll()
      .then((data) => { if (!cancelled && Array.isArray(data)) setLotCount(data.length); })
      .catch(() => {});
    return () => { cancelled = true; };
}, [refreshKey]);
Wait, indentation:   }, [refreshKey]); — keep 2 spaces. Also add the cageLots fetch — where? After this effect:
  // Cage-lot catalog for the detail's "Cage Lot" labels. Assignment changes
  // don't alter labels, and leaving the page re-mounts it — mount-only fetch.
  const [cageLots, setCageLots] = useState<InventoryLot[]>([]);
  useEffect(() => {
    let cancelled = false;
    api.inventoryLots.getAll()
      .then((data) => { if (!cancelled && Array.isArray(data)) setCageLots(data); })
      .catch(() => {});
    return () => { cancelled = true; };
  }, []);
Hook order stability: state declarations must be unconditional — fine, they're at component top level. But placing const [cageLots...] in the middle of the component (after effects) is legal (hooks are called unconditionally in the same order each render). House style declares all state at top… cleaner to add cageLots state near the lotCount state declaration and the effect after the lotCount effect. Let me restructure Edit E:

Old:
  /** Total lot records across every asset — null until the count lands; a
   *  failed fetch must not read as "0 lots". */
  const [lotCount, setLotCount] = useState<number | null>(null);
New:
  /** Total lot records across every asset — null until the Edit-Lot page's
   *  writes move it. A failed fetch must not read as "0 lots". */
  const [lotCount, setLotCount] = useState<number | null>(null);
  /** Cage-lot catalog for the detail's "Cage Lot" column — id -> row. */
  const [cageLots, setCageLots] = useState<InventoryLot[]>([]);

And Edit E2 — lotCount effect + new cageLots effect. Old (exact):
  // The status strip's lot total. Lots change only through the inventory-items
  // API (no UI writes them yet), +
Replace the whole block as above, plus append the cageLots effect.

Edit F — handleBack area: add handleEditLotsBack after handleBack. Old:
  const handleBack = () => {
    setForm(null);
    setError(null);
    setRefreshKey((k) => k + 1);
    // Leave /inventory/{id} or the route effect above would immediately reopen it.
    if (readInventoryId() !== null) moduleNavigator.navigateTo('/inventory');
  };
New: same +
  /** Leave the Edit-Lot page for its stock row's detail view. */
  const handleEditLotsBack = () => {
    setError(null);
    setRefreshKey((k) => k + 1);
    if (editLotsId != null) moduleNavigator.navigateTo(`/inventory/${editLotsId}`);
  };

Hmm wait — issue: handleEditLotsBack bumps refreshKey → items re-fetch → detail's lots effect depends on [detail] — detail identity changes → refetch. OK. And editLotsId stays set until navigateTo triggers sync → setEditLotsId(null). navigateTo → pushState + notify listeners → sync runs → editLotsId null → detail renders. Good.

Edge case: EditLots' own internal refreshKey is separate. Good.

Edit G — render order. Old:
  if (detail) {
    return (
      <InventoryDetail
        row={detail}
        lots={lots}
        onBack={handleBack}
        onSaved={() => setRefreshKey((k) => k + 1)}
      />
    );
  }
New:
  /** The Edit-Lot page wins over the detail view — `/inventory/5/lots` parses
   *  as both, and the `/lots` suffix is the more specific route. */
  const editRow = editLotsId != null ? items.find((r) => r.id === editLotsId) ?? null : null;

  if (editRow) {
    if (loading) return <div className="index page loading"...
Hmm wait — loading flash: if editLotsId != null but items not loaded yet (pasted URL), editRow is null → falls through to if (detail) (also null) → DataPage list renders → flash. When items arrive, editRow resolves → EditLots. Acceptable (matches detail's existing flash behavior).

But if (editLotsId != null && !editRow) during loading → should show loading? detail has the same behavior (flash). For consistency and simplicity: only render EditLots when editRow is found:

  // The Edit-Lot page (`/inventory/{id}/lots`) wins over the detail view —
  // that path parses as both, and the `/lots` suffix is the more specific route.
  const editRow = editLotsId != null ? items.find((r) => r.id === editLotsId) ?? null : null;
  if (editRow) {
    return <EditLots row={editRow} onBack={handleEditLotsBack} />;
  }

  if (detail) {
    return (
      <InventoryDetail
        row={detail}
        lots={lots}
        onBack={handleBack}
        cageLots={cageLots}
        onSaved={() => setRefreshKey((k) => k + 1)}
      />
    );
  }

Edit H — InventoryDetail signature + section. Old:
const InventoryDetail: React.FC<{
  row: StockRow;
  lots: LotRow[];
  onBack: () => void;
  onSaved: () => void;
}> = ({ row, lots, onBack, onSaved }) => {
New:
const InventoryDetail: React.FC<{
  row: StockRow;
  lots: LotRow[];
  cageLots: InventoryLot[];
  onBack: () => void;
  onSaved: () => void;
}> = ({ row, lots, cageLots, onBack, onSaved }) => {

Edit I — section header + comment. Old (lines 614-623):
      {/* The physical stock behind the counts. Read-only here: lots are written
          by receiving and by work orders, neither of which exists yet — the API
          (`/api/inventory-items`) is live and tested, the UI for it is not. */}
      <section className="mt-8 max-w-5xl">
        <h3 className="text-sm font-semibold text-[#e4e4e7] mb-1">Lots &amp; Containers</h3>
        <p className="text-xs text-[#71717a] mb-3">
New:
      {/* The physical stock behind the counts. Writes live on the Edit-Lot page
          (`/inventory/{id}/lots`); this table stays read-only. */}
      <section className="mt-8 max-w-5xl">
        <div className="flex items-center justify-between mb-1">
          <h3 className="text-sm font-semibold text-[#e4e4e7]">Lots &amp; Containers</h3>
          <button
            type="button"
            onClick={() => moduleNavigator.navigateTo(`/inventory/${row.id}/lots`)}
            className="px-4 py-1.5 rounded-md border border-violet-500/50 text-sm font-medium text-violet-400 hover:bg-violet-500/10 hover:border-violet-500 transition-colors duration-150"
          >
            Edit Lots
          </button>
          </div>
        <p className="text-xs text-[#71717a] mb-3">

Edit J — table header + rows with Cage Lot column. Old:
                <tr className="text-[10px] uppercase text-[#71717a]">
                  {['Lot', 'License Plate', 'Serial', 'Supplier Lot', 'Qty', 'Allocated', 'Mfg', 'Expires', 'Work Order'].map((h) => (
New:
                <tr className="text-[10px] uppercase text-[#71717a]">
                  {['Lot', 'Cage Lot', 'License Plate', 'Serial', 'Supplier Lot', 'Qty', 'Allocated', 'Mfg', 'Expires', 'Work Order'].map((h) => (

Old row cells:
                {lots.map((l) => (
                  <tr key={l.id} className="border-t border-[#27272a]/50 text-[#e4e4e7]">
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.lot_number)}</td>
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.license_plate_number)}</td>
New:
                {lots.map((l) => {
                  const cageLot = l.inventory_lot_id != null ? cageLots.find((c) => c.id === l.inventory_lot_id) : null;
                  return (
                  <tr key={l.id} className="border-t border-[#27272a]/50 text-[#e4e4e7] tr">
Wait, careful — full replacement of the map block. Old block (lines 635-647):
                {lots.map((l) => (
                  <tr key={l.id} className="border-t border-[#2727252a]/50...
Let me copy exactly:
                {lots.map((l) => (
                  <tr key={l.id} className="border-t border-[#27272a]/50 text-[#e4e4e7]">
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.lot_number)}</td>
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.license_plate_number)}</td>
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.serial_number)}</td>
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.supplier_lot_number)}</td>
                    <td className="py-2 px-3 tabular-nums">{l.quantity}</td>
                    <td className="py-2 px-3 tabular-nums text-[#a1a1aa]">{l.quantity_allocated}</td>
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(dayOnly(l.manufacture_date))}</td>
                    <td className="py-2 px-3 whitespace-nowrap">{renderValue(dayOnly(l.expiration_date))}</td>
                    <td className="py-2 px-3 tabular-nums">{renderValue(l.parent_work_order_id)}</td>
                  </tr>
                ))}
New:
                {lots.map((l) => {
                  const cageLot = l.inventory_lot_id != null ? cageLots.find((c) => c.id === l.inventory_lot_id) : null;
                  return (
                    <tr key={l.id} className="border-t border-[#27272a]/50 text-[#e4e4e7]">
                      <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.lot_number)}</td>
                      <td className="py-2 px-3 whitespace-nowrap">
                        {cageLot ? renderValue(`${cageLot.cage_code} · ${cageLot.lot_number}`) : renderValue(null)}
                      </td>
                      <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.license_plate_number)}</td>
                      <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.serial_number)}</td>
                      <td className="py-2 px-3 whitespace-nowrap">{renderValue(l.supplier_lot_number)}</td>
                      <td className="py-2 px-3 tabular-nums">{l.quantity}</td>
                      <td className="py-2 px-3 tabular-nums text-[#a1a1aa]">{l.quantity_allocated}</td>
                      <td className="py-2 px-3 whitespace-nowrap">{renderValue(dayOnly(l.manufacture_date))}</td>
                      <td className="py-2 px-3 whitespace-nowrap">{renderValue(dayOnly(l.expiration_date))}</td>
                      <td className="py-2 px-3 tabular-nums">{renderValue(l.parent_work_order_id)}</td>
                    </tr>
                  );
                })}

Edit K — EditLots component + form helpers. Append before export default Inventory;:

Old:
export default Inventory;
New: [LotForm interface + EMPTY_LOT_FORM + lotFormFromRow + lotPayload + EditLots component] + export default.

Now let me fully compose EditLots. Key detail — SearchSelect's onSelect option id: SearchSelectOption.id is number. onSelect={(o) => setForm((p) => ({ ...p, inventory_lot_id: o.id }))}.

selectedLabel prop: string | null | undefined. cageLotLabel(form.inventory_lot_id) returns string|null.

pickOptions function inside component:
  /** Picker options: unassigned cage lots ∪ this form's current pick. One cage
   *  lot belongs to one lot record, so anything held elsewhere is not offered. */
  const pickOptions = (q: string): Array<{ id: number; label: string; sublabel?: string }> => {
    const current = form.inventory_lot_id;
    return catalog
      .filter((l) => !heldElsewhere.has(l.id) || l.id === current)
      .filter((l) => !q || `${l.lot_number} ${l.cage_code ?? ''}`.toLowerCase().includes(q.toLowerCase()))
      .slice(0, 50)
      .map((l) => ({ id: l.id, label: l.lot_number, sublabel: l.cage_code }));
  };

heldElsewhere:
  // Cage lots claimed by *other* lot records — the complement is the picker's pool.
  const heldElsewhere = new Set(
    items.filter((l) => l.id !== editing?.id && l.inventory_lot_id != null).map((l) => l.inventory_lot_id as number),
  );

Form field JSX (grid): quantity, allocated, plate, lot number, serial, supplier, manufacture date, expiry date, then picker full-width.

Now — one more consideration about the table in EditLots: columns are Lot, Cage Lot, License Plate, Serial, Supplier Lot, Qty, Allocated, Mfg, Expires, actions. Same cell rendering as detail + Edit/Delete buttons.

Row action buttons: copy the svg icons (pencil + trash) from DataPage/UOM. Pencil svg from DataPage's onEdit button: <svg ... viewBox="0 0 20 20" fill="currentColor"><path d="M17.352 4.648a2.5 2.5 2.5.... Use the same one. Trash: the one from Inventory's handleDelete button svg (viewBox 24, stroke).

Empty state: myLots.length === 0 → message + Add Lot.

Also add max-w consistency: detail table uses max-w-5xl section. EditLots content max-w-5xl.

Alright — also don't forget import type { InventoryLot } from '../types'; — used in Inventory.tsx for cageLots state + InventoryDetail props + EditLots catalog state.

LotRow gains inventory_lot_id — the lots filter in main component (lines 135-141) maps raw rows to LotRow via (l: LotRow) cast — fine.

Potential TS issue: api.inventoryItems.getAll() returns Promise<any[]> — setItems(Array.isArray(data) ? data : []) with useState<LotRow[]> — assigning any[] to LotRow[] is fine.

Cages.tsx: lotRecords any[] — assignedTo: items.find(it => it.inventory_lot_id === l.id) — any type, has .asset_code. Fine.

Now let me write all the frontend edits + the Cages.tsx file. Also check on background tests… not yet — notification will come.

One more thing: App.tsx — add import Cages from './pages/Cages'; and the case. Old:
import Inventory from './pages/Inventory';
New:
import Inventory from './pages/Inventory';
import Cages from './pages/Cages';
And case:
      case 'inventory': return <Inventory />;
→
      case 'inventory': return <Inventory />;
      case 'cages': return <Cages />;

Sidebar import line:
import { Factory, ListTree, Package, AlertTriangle, ClipboardList, ShoppingCart, Settings as SettingsIcon, TestTube, BookOpen, Users, Ruler, Pin, PinOff } from 'lucide-react';
→ add Warehouse:
import { Factory, ListTree, Package, Warehouse, AlertTriangle, ClipboardList, ShoppingCart, Settings as SettingsIcon, TestTube, BookOpen, Users, Ruler, Pin, PinOff } from 'lucide-react';

Nested block insertion after the genealogy block:
Old:
                <span className="w-5 h-5 shrink-0 flex items-center justify-center">{GENEALOGY_ICON}</span>
                <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Genealogy</span>
              </button>
            )}
          </React.Fragment>
New:
                <span className="w-5 h-5 shrink-0 flex items-center justify-center">
                  {GENEALOGY_ICON}
                </span>
                ...
No wait — insert the inventory block between )} and </React.Fragment>:
              </button>
            )}
            {mod.id === 'inventory' && (
              // Nested child — the cage catalog the Edit-Lot dropdown draws from.
              <button
                type="button"
                className={`relative w-[calc(100%-8px)] mx-auto flex items-center gap-3 min-h-[40px] py-1.5 pr-4 text-[#71717a] hover:bg-violet-600/10 hover:text-violet-400 cursor-pointer transition-all duration-200 rounded-lg text-left ${pinned ? 'pl-10' : 'pl-4 group-hover:pl-10'} ${
                  activeModule === 'cages' ? 'bg-violet-600/20 text-violet-400 shadow-[0_0_12px_rgba(139,92,246,0.15)]' : ''
                }`}
                onClick={() => goTo('cages')}
              >
                <span className="w-5 h-5 shrink-0 flex items-center justify-center"><Warehouse className="w-5 h-5" /></span>
                <span className={`text-sm font-medium text-[#a1a1aa] whitespace-nowrap transition-all duration-300 delay-150 ${pinned ? 'opacity-100' : 'w-0 overflow-hidden opacity-0 group-hover:opacity-100 group-hover:w-auto group-hover:overflow-visible'}`}>Cages</span>
              </button>
            )}
          </React.Fragment>

OK. Let me write everything now. Big batch:
1. Edit api.ts
2. Edit types/index.ts
3. Edit App.tsx (2 edits)
4. Edit Sidebar.tsx (2 edits)
5. Write Cages.tsx
6. Edit Inventory.tsx (many edits)

Let me carefully compose Cages.tsx.

import React, { useEffect, useState } from 'react';
import { api, moduleNavigator } from '../services/api';
import { useDialog } from '../components/dialog';
import DataPage, { renderValue } from './DataPage';
import type { Cage, InventoryLot } from '../types';

/** `/cages/{id}` — App switches on the first path segment only, so this page
 *  owns the sub-path, exactly as Inventory owns `/inventory/{id}`. */
const readCageId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'cages' || seg[1] == null) return null;
  const id = Number(seg).let me just write it out properly:

/** `/cages/{id}` — App switches on the first path segment only, so this page
 *  owns the sub-path, exactly as Inventory owns `/inventory/{id}`. */
const readCageId = (): number | null => {
  const seg = window.location.pathname.split('?')[0].split('/').filter(Boolean);
  if (seg[0] !== 'cages' || seg[1] == null) return null;
  const id = Number(seg[1]);
  return Number.isInteger(id) ? id : null;
};

const inputClass = "w-full px-3 py-2 bg-[#27272a] border border-[#3f3f46] rounded-md text-[#fafafa] text-sm focus:outline-none focus:ring-2 focus:ring-violet-500 focus:border-transparent placeholder:text-[#71717a]";
const labelClass = "block text-sm font-medium text-[#a1a1aa] mb-1";

const Cages: React.FC = () => {
  const [cages, setCages] = useState<Cage[]>([]);
  /** Cage-lot catalog + the lot records that may be assigned to them — the
   *  detail's "Assigned To" column and delete confirms read both. */
  const [catalog, setCatalog] = useState<InventoryLot[]>([]);
  const [lotRecords, setLotRecords] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] / error
  const [refreshKey, setRefreshKey] = useState(0);
  const [showForm, setShowForm] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [form, setForm] = useState({ code: '', name: '' });
  const [addingLot, setAddingLot] = useState(false);
  const [lotNumber, setLotNumber] = useState('');
  const [editingLot, setEditingLot] = useState<InventoryLot | null>(null);
  const [editingNumber, setEditingNumber] = useState('');
  const [lotError, setLotError] = useState<string | null>(null);
  const { confirm: showConfirm } = useDialog();

  // The route carries which cage is open — Back button and pasted URLs work.
  const [cageId, setCageId] = useState<number | null>(readCageId());
  useEffect(() => {
    const sync = () => setCageId(readCageId());
    window.addEventListener('popstate', sync);
    const unsub = moduleNavigator.subscribe(sync);
    return () => { window.removeEventListener('popstate', sync); unsub(); };
  }, []);

  // One fetch for all three small tables; refreshKey re-runs it after any write.
  useEffect(() => {
    Promise.all([api.cages.getAll(), api.inventoryLots.getAll(), api.inventoryItems.getAll()])
      .then(([cageRows, lotRows, recordRows]) => {
        setCages(Array.isArray(cageRows) ? cageRows : []);
        setCatalog(Array.isArray(lotRows) ? lotRows : []);
        setLotRecords(Array.isArray(recordRows) ? recordRows : []);
        setLoading(false);
      })
      .catch((err) => { setError(err.message); setLoading(false); });
  }, [refreshKey]);

  const cage = cageId != null ? cages.find((c) => c.id === cageId) ?? null : null;
  const cageLots = cage ? catalog.filter((l) => l.cage_id === cage.id) : [];
  const lotCount = (id: number) => catalog.filter((l) => l.cage_id === id).length;
  /** The lot record a cage lot is assigned to, if one is — null reads "—". */
  const assignedTo = (lotId: number) => lotRecords.find((r) => r.inventory_lot_id === lotId) ?? null;

  const handleBackToList = () => {
    setShowForm(false);
    setAddingLot(false);
    setEditingLot(null);
    setError(null);
    setLotError(null);
    moduleNavigator.navigateTo('/cages');
  };

  const handleDeleteCage = async (c: Cage) => {
    try {
      await showConfirm({
        title: 'Delete Cage',
        message: `Remove cage "${c.code} — ${c.name}"?`,
        infoMessage: 'Its cage lots are deleted with it. Lot records assigned to them keep their stock but lose the cage-lot link.',
        confirmLabel: 'Delete',
        confirmVariant: 'red',
        icon: 'warning',
      });
      await api.cages.delete(c.id);
      if (c.id === cageId) moduleNavigator.navigateTo('/cages');
      setRefreshKey((k) => k + 1);
    } catch {
      /* User cancelled */
    }
  };

  const handleCreateCage = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      await api.cages.create({ code: form.code.trim(), name: form.name.trim() });
      setShowForm(false);
      setForm({ code: '', name: '' });
      setRefreshKey((k) => k + 1);
      // Stay on the list — the new cage is a row in it.
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to create the cage');
    } finally {
      setSubmitting(false);
    }
  };

  const handleAddLot = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!cage) return;
    setLotError(null);
    setSubmitting(true);
    try {
      await api.inventoryLots.create({ cage_id: cage.id, lot_number: lotNumber.trim() });
      setLotNumber('');
      setAddingLot(false);
      setRefreshKey((k) => k + 1);
    } catch (err: unknown) {
      setLotError(err instanceof Error ? err.message : 'Failed to add the cage lot');
    } finally {
      setSubmitting(false);
    }
  };

  const handleSaveLot = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!editingLot) return;
    setLotError(null);
    setSubmitting(true);
    try {
      // Merge semantics: sending lot_number alone keeps the lot's cage.
      await api.inventoryLots.update(editingLot.id, { lot_number: editingNumber.trim() });
      setEditingLot(null);
      setRefreshKey((k) => k + 1);
    } catch (err: unknown) => {
      setLotError(err instanceof Error ? err.message : 'Failed to update the cage lot');
    } finally {
      setSubmitting(false);
    }
  };
(Typo — fix: } catch (err: unknown) {)

  const handleDeleteLot = async (l: InventoryLot) => {
    try {
      const assigned = assignedTo(l.id);
      await showConfirm's infoMessage: assigned
        ? `Lot record #${assigned.id} (${assigned.asset_code}) is assigned to it — that record keeps its stock and loses the link.`
        : 'This action cannot be undone.',
      ...
      await api.inventoryLots.delete(l.id);
      setRefreshKey((k) => k + 1);
    } catch { /* User cancelled */ }
  };

  // ── Views ──

  if (showForm) {
    return (
      <div className="p-6">
        <div className="flex items-center gap-4 mb-6">
          <button onClick={handleBackToList} ...>Back to Cages</button>
          <h2 className="text-xl font-semibold text-[#fafafa]">New Cage</h2>
        </div>
        {error && banner}
        <form onSubmit={handleCreateCage} className="max-w-2xl">
          grid md:grid-cols-2 gap-4:
            Code * input placeholder "e.g. CAGE-A1"
            Name * input placeholder "e.g. Electronics Cage A"
          submit row: Cancel + Add Cage (violet)
        </form>
      </div>
    );
  }

  if (cageId != null) {
    if (loading) return <div className="p-6 text-sm text-[#71717a]">Loading…</div>;
    if (!cage) {
      return (
        <div className="p-6">
          <button onClick={handleBackToList} ...>Back to Cages</button>
          <p className="mt-6 text-sm text-[#f87171]">Cage not found.</p>
        </div>
      );
    }
    return (
      <div className="p-6">
        <div className="flex items-center gap-4 mb-6">
          <button onClick={handleBackToList} ...>Back to Cages</button>
          <h2 className="text-xl font-semibold text-[#fafafa]">
            {cage.code}
            <span className="text-violet-400"> | {cage.name}</span>
          </h2>
        </div>

        {lotError && banner}

        <section className="max-w-3xl">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-[#e4e4e7]">Cage Lots</h3>
            {!addingLot && !editingLot && (
              <button
                type="button"
                onClick={() => { setLotError(null); setLotNumber(''); setAddingLot(true); }}
                className="px-4 py-1.5 rounded-md border border-violet-500/50 text-sm font-medium text-violet-400 hover:bg-violet-500/10 hover:border-violet-500 transition-colors duration-150"
              >
                Add Lot
              </button>
            )}
          </div>

          {addingLot ? (
            <form onSubmit={handleAddLot} className="flex items-end gap-3 max-w-md">
              <div className="flex-1">
                <label className={labelClass}>Lot number *</label>
                <input
                  type="text"
                  value={lotNumber}
                  onChange={(e) => setLotNumber(e.target.value)}
                  placeholder="e.g. LOT-STM32H7-331"
                  className={inputClass}
                  required
                />
              </div>
              <button type="submit" disabled={submitting} className="px-6 py-2 bg-violet-600 text-white rounded-md text-sm font-medium hover:bg-violet-700 transition-all duration-200 disabled:opacity-50 disabled:cursor-not-allowed">
                {submitting ? 'Adding…' : 'Add'}
              </button>
              <button type="button" onClick={() => { setAddingLot(false); setLotError(null); }} disabled={submitting} className="px-4 py-2 text-sm text-[#a1a1aa] hover:text-[#fafafa] transition-colors duration-150 disabled:opacity-50">
                Cancel
              </button>
            </form>
          ) : cageLots.length > 0 ? (
            <div className="overflow-x-auto rounded-lg border border-[#27272a]">
              <table className="w-full text-sm">
                <thead>
                  <tr className="text-[10px] uppercase text-[#71717a]">
                    {['Lot Number', 'Assigned To', ''].map((h) => (
                      <th key={h} className="text-left py-2 px-3 font-semibold whitespace-nowrap">{h || 'Actions'}</th>
                    ))}
                  </tr>
                </tr>
                </thead>
                <tbody>
                  {cageLots.map((l) => {
                    const assigned = assignedTo(l.id);
                    const editing = editingLot?.id === l.id;
                    return (
                      <tr key={l.id} className="border-t border-[#27272a]/50 text-[#e4e4e7]">
                        <td className="py-2 px-3 whitespace-nowrap">
                          {editing ? (
                            <form onSubmit={handleSaveLot} className="flex items-center gap-2">
                              <input
                                type="text"
                                value={editingNumber}
                                onChange={(e) => setEditingNumber(e.target.value)}
                                className={`${inputClass} py-1`}
                                required
                              />
                              <button type="submit" disabled={submitting} className="text-xs text-violet-400 hover:text-violet-300 whitespace-nowrap">Save</button>
                              <button type="button" onClick={() => setEditingLot(null)} className="text-xs text-[#71717a] hover:text-[#a1a1aa] whitespace-nowrap">Cancel</button>
                            </form>
                          ) : (
                            l.lot_number
                          )}
                        </td> Number
                        <td className="py-2 px-3 whitespace-nowrap">
                          {assigned ? (
                            <span className="text-[#a1a1aa]">{assigned.asset_code} — {assigned.asset_name}</span>
                          ) : renderValue(null)}
                        </td>
                        <td className="py-2 px-3 text-right whitespace-nowrap">
                          {!editing && (
                            <>
                              <button type="button" onClick={() => { setLotError(null); setEditingNumber(l.lot_number); setEditingLot(l); }} className="inline-flex items-center justify-center w-7 h-7 rounded transition-all duration-150 hover:bg-amber-500/20 text-amber-400 hover:text-amber-500" title="Edit">
                                pencil svg
                              </button>
                              <button type="button" onClick={() => handleDeleteLot(l)} className="inline-flex items-center justify-center w-7 h-7 rounded transition-all duration-150 hover:bg-red-500/20 text-red-400 hover:text-red-500" title="Delete">
                                trash svg
          </button>
                            </>
                          )}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          ) : (
            <p className="text-xs text-[#71717a]">
              No cage lots in this cage yet — add one to make it assignable from the Edit-Lot page.
            </p>
          )}
        </section>
      </div>
    );
  }

  return (
    <DataPage
      title="Cages"
      addButtonLabel="Add Cage"
      onAddClick={() => { setError(null); setShowForm(true); }}
      loading={loading}
      error={error}
      emptyMessage="No cages yet. Click \"Add Cage\" to start the catalog — the Edit-Lot dropdown fills as cage lots get created."
      emptyMessage="No cages yet — the Edit-Lot dropdown fills as cage lots get created."
      columns={['code', 'name', 'lot_count']}
      columnLabels={{ lot_count: 'Cage Lots' }}
      items={cages}
      renderCell={(col, item) => {
        if (col === 'code') return <span className="font-medium text-[#fafafa]">{item.code}</span>;
        'lot_count' — item is any; item.id.
        if (col === 'lot_count') return <span className="tabular-nums">{lotCount(item.id)}</span>;
        return undefined;
      }}
      onRowClick={(item: Cage) => moduleNavigator? no — moduleNavigator.navigateTo(`/cages/${item.id}`)}
      onRowAction={(item) => {
        const id = (item as Cage).id;
        return (
          <button onClick={(e) => { e.stopPropagation(); handleDeleteCage(item as Cage); }} className="..." title="Delete">
            trash svg
          </button>
        );
      }}
    />
  );
};

export default Cages;

Wait — handleBackToList navigates to '/cages' — but if showForm is open and user clicks Back… the form view's Back should just close the form (like UOM's handleBack), not navigate (we're already on /cages). handleBackToList does navigateTo('/cages') — from /cages it pushes '/cages' again (navigateTo checks pathname !== path → if already '/cages' no push, just notify). Harmless. But resetting showForm etc — handleBackToList resets showForm. OK, but for the form view's back, UOM uses a local handleBack. handleBackToList works (resets showForm + navigates to /cages, which is a no-op push if already there). Fine — one handler.

Hmm wait, one issue: if (showForm) view renders when cageId == null. But if user is on /cages/5 and clicks "Add Lot"… showForm is false. OK. If showForm is true and cageId is set? Can't happen (Add Cage is only from list). OK.

View order: showForm first, then cageId detail, then list.

Also lot_count renderCell — DataPage's renderCell signature: (col: string, item: any) => unknown; returning undefined delegates to default. Default renders item[col] — for 'lot_count' the default would render item.lot_count (undefined → probably "—"). We return a node. Good.

Also DataPage's sortValue — lot_count column sorts by item.lot_count (undefined) — add sortValue? Minor; skip (house's Inventory provides sortValue for computed columns; without it lot_count sorting is weird). Add one-liner: sortValue={(item, col) => (col === 'lot_count' ? lotCount(item.id) : undefined)}. Cheap and correct. Include.


Now Inventory.tsx's EditLots — let me compose it fully:

/** Edit-Lot page form state — strings for inputs, `YYYY-MM-DD` dates. */
interface LotForm {
  quantity: string;
  quantity: string;
  quantity_allocated: — wait, watch out for typos.

Let me write it cleanly:

/** Edit-Lot page form state — strings for inputs, `YYYY-MM-DD` dates. Empty
 *  strings are how the UI clears a field: the API treats present-but-empty as
 *  absent (and therefore null). */
interface LotForm {
  quantity: string;
  quantity_allocated: string;
  license_plate_number: string;
