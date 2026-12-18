/**
 * Assembles the asset-genealogy forest client-side from the three bulk
 * endpoints: `GET /api/assets` (camelCase rows), `GET /api/xboms` and
 * `GET /api/xbom-items` (snake_case rows). The walk mirrors the backend's
 * `rolled_up_costs()` (xboms_service.rs): path-local visited set, cycles cut,
 * diamonds exploded under every parent, every asset surfaced at least once.
 *
 * Wire shapes differ per endpoint on purpose — the assembler reads each
 * endpoint's existing keys; nothing is renamed here.
 */

export interface AssetGenealogyNodeBase {
  /** Unique instance id — the asset ids joined by path. Diamond occurrences each get their own. */
  uid: string;
  /** Quantity on the edge from the parent (roots carry none). */
  quantity?: number;
  /** BOM level of the referencing item (wire `bom_level`, serde variant name); roots carry none. */
  bomLevel?: string;
  children: AssetGenealogyNode[];
}

export interface AssetNode extends AssetGenealogyNodeBase {
  kind: 'asset';
  id: number;
  code: string;
  name: string;
  /** Raw status key (wire `statusKey`); `statusLabel` carries the display text. */
  status?: string;
  statusLabel?: string;
  /** Backend-owned short bubble labels (wire `statusShort` / `categoryShort`). */
  statusShort?: string;
  categoryShort?: string;
  category?: string;
  /** Shop-equipment tag (fix 2026-12-18): a flag, not a category. */
  isEquipment?: boolean;
  procurementType?: string;
  vendorId?: number;
  rolledUpCost?: number | string | null;
  unpricedCount?: number | null;
}

/** Reserved for future drawing/doc nodes — nothing produces these yet. */
export interface ArtifactNode extends AssetGenealogyNodeBase {
  kind: 'artifact';
  title: string;
  href?: string;
}

/** Inline marker for a search-hidden subtree (produced by `filterGenealogy`):
 *  `count` is how many nodes the cloud stands for. Children stay empty so the
 *  row helpers (`visibleRows`, `flattenNodes`, `findGenealogyNode`) work unchanged. */
export interface CloudNode extends AssetGenealogyNodeBase {
  kind: 'cloud';
  count: number;
}

export type AssetGenealogyNode = AssetNode | ArtifactNode | CloudNode;

/** Loose row shapes — the three endpoints keep their own key conventions. */
export interface AssetRow {
  id: number;
  assetCode?: string;
  name?: string;
  status?: string | null;
  statusKey?: string | null;
  statusShort?: string | null;
  categoryShort?: string | null;
  category?: string | null;
  isEquipment?: boolean | null;
  procurementType?: string | null;
  /** The list endpoint keeps these snake_case; by-id renames to camel — read both. */
  vendorId?: number | null;
  vendor_id?: number | null;
  rolledUpCost?: number | string | null;
  unpricedCount?: number | null;
}

export interface BomRow {
  id: number;
  asset_id?: number | null;
}

export interface BomItemRow {
  xbom_id?: number;
  xbomId?: number;
  component_asset_id?: number | null;
  quantity?: number | null;
  /** Serde variant name of the item's BOMLevel ('SubAssembly' etc.). */
  bom_level?: string | null;
}

/** Safety cap on walk depth — real data is ~4 levels deep. */
const MAX_WALK_DEPTH = 20;

export function buildGenealogyForest(
  assets: AssetRow[],
  boms: BomRow[],
  items: BomItemRow[],
): AssetNode[] {
  const assetById = new Map(assets.map((a) => [a.id, a]));

  // asset -> its single claimed BOM. Unclaimed BOMs (asset_id NULL) never
  // appear — they have no subject asset.
  const bomOfAsset = new Map<number, number>();
  for (const b of boms) {
    if (b.asset_id != null && !bomOfAsset.has(b.asset_id)) bomOfAsset.set(b.asset_id, b.id);
  }

  // BOM -> its items that name a component asset (NULL component lines skipped).
  const itemsOfBom = new Map<number, BomItemRow[]>();
  for (const it of items) {
    if (it.component_asset_id == null) continue;
    const bomId = it.xbom_id ?? it.xbomId;
    if (bomId == null) continue;
    const list = itemsOfBom.get(bomId);
    if (list) list.push(it);
    else itemsOfBom.set(bomId, [it]);
  }

  const childrenOf = (assetId: number): Array<{ id: number; quantity: number; bomLevel?: string }> => {
    const bomId = bomOfAsset.get(assetId);
    if (bomId == null) return [];
    return (itemsOfBom.get(bomId) ?? [])
      .filter((it) => it.component_asset_id != null && assetById.has(it.component_asset_id))
      .map((it) => ({ id: it.component_asset_id as number, quantity: it.quantity ?? 1, bomLevel: it.bom_level ?? undefined }));
  };

  // Roots: assets no BOM item names as a component (in-degree 0).
  const isComponent = new Set<number>();
  for (const it of items) if (it.component_asset_id != null) isComponent.add(it.component_asset_id);

  const seen = new Set<number>();
  const walk = (assetId: number, path: number[], depth: number, quantity?: number, bomLevel?: string): AssetNode | null => {
    if (depth > MAX_WALK_DEPTH) return null;
    // Cycle cut — path-local visited set, mirroring rolled_up_costs().
    if (path.includes(assetId)) return null;
    const a = assetById.get(assetId);
    if (!a) return null;
    path.push(assetId);
    const uid = path.join('/');
    const children: AssetNode[] = [];
    if (depth < MAX_WALK_DEPTH) {
      for (const c of childrenOf(assetId)) {
        const child = walk(c.id, path, depth + 1, c.quantity, c.bomLevel);
        if (child) children.push(child);
      }
    }
    path.pop();
    seen.add(assetId);
    return {
      uid,
      kind: 'asset',
      id: assetId,
      code: a.assetCode ?? '',
      name: a.name ?? '',
      status: a.statusKey ?? a.status ?? undefined,
      statusLabel: a.status ?? undefined,
      statusShort: a.statusShort ?? undefined,
      categoryShort: a.categoryShort ?? undefined,
      category: a.category ?? undefined,
      isEquipment: a.isEquipment ?? undefined,
      procurementType: a.procurementType ?? undefined,
      vendorId: a.vendorId ?? a.vendor_id ?? undefined,
      rolledUpCost: a.rolledUpCost,
      unpricedCount: a.unpricedCount,
      quantity,
      bomLevel,
      children,
    };
  };

  const forest: AssetNode[] = [];
  for (const a of assets) {
    if (!isComponent.has(a.id)) {
      const n = walk(a.id, [], 0);
      if (n) forest.push(n);
    }
  }
  // Cycle members and orphans (components of unclaimed BOMs only) have no
  // in-degree-0 ancestor; surface them as extra roots so every asset appears
  // at least once.
  for (const a of assets) {
    if (!seen.has(a.id)) {
      const n = walk(a.id, [], 0);
      if (n) forest.push(n);
    }
  }
  return forest;
}

/** First occurrence of `id` in the forest (DFS order). */
export function findGenealogyNode(
  forest: AssetGenealogyNode[],
  id: number,
): AssetNode | null {
  for (const n of forest) {
    if (n.kind === 'asset' && n.id === id) return n;
    const hit = findGenealogyNode(n.children, id);
    if (hit) return hit;
  }
  return null;
}

export interface VisibleGenealogyRow {
  node: AssetGenealogyNode;
  /** Indent depth in the tree column (roots = 0). */
  depth: number;
}

/**
 * Flattens the forest into visible table rows — DFS order, collapsed subtrees
 * skipped. Every row is flat so one CSS-grid template aligns columns across
 * depths; `expanded` holds the uids whose children should show.
 */
export function visibleRows(
  forest: AssetGenealogyNode[],
  expanded: Set<string>,
): VisibleGenealogyRow[] {
  const out: VisibleGenealogyRow[] = [];
  const walk = (nodes: AssetGenealogyNode[], depth: number): void => {
    for (const n of nodes) {
      out.push({ node: n, depth });
      if (n.children.length > 0 && expanded.has(n.uid)) walk(n.children, depth + 1);
    }
  };
  walk(forest, 0);
  return out;
}

