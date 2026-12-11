import { describe, expect, it } from 'vitest';
import {
  buildGenealogyForest,
  visibleRows,
  type AssetGenealogyNode,
  type AssetNode,
  type AssetRow,
  type BomItemRow,
  type BomRow,
} from './genealogy';

const asset = (id: number, extra: Partial<AssetRow> = {}): AssetRow => ({
  id,
  assetCode: `ASSET-${id}`,
  name: `Asset ${id}`,
  ...extra,
});
const bom = (id: number, assetId: number | null): BomRow => ({ id, asset_id: assetId });
const item = (bomId: number, componentId: number | null, quantity = 1): BomItemRow => ({
  xbom_id: bomId,
  component_asset_id: componentId,
  quantity,
});

const uids = (nodes: AssetGenealogyNode[]): string[] =>
  nodes.flatMap((n) => [n.uid, ...uids(n.children)]);

describe('buildGenealogyForest', () => {
  it('builds a linear chain with edge quantities and passthrough fields', () => {
    const forest = buildGenealogyForest(
      [
        asset(1, {
          statusKey: 'released_to_production',
          procurementType: 'make',
          rolledUpCost: '120.50',
          unpricedCount: 1,
        }),
        asset(2),
        asset(3),
      ],
      [bom(10, 1), bom(20, 2)],
      [item(10, 2, 3), item(20, 3, 2)],
    );
    expect(forest).toHaveLength(1);
    const root = forest[0];
    expect(root.uid).toBe('1');
    expect(root.status).toBe('released_to_production');
    expect(root.procurementType).toBe('make');
    expect(root.rolledUpCost).toBe('120.50');
    expect(root.unpricedCount).toBe(1);
    expect(root.quantity).toBeUndefined();
    const child = root.children[0];
    expect(child.uid).toBe('1/2');
    expect(child.quantity).toBe(3);
    const grand = child.children[0];
    expect(grand.uid).toBe('1/2/3');
    expect(grand.quantity).toBe(2);
    expect(grand.children).toHaveLength(0);
  });

  it('explodes a diamond: the shared component appears under every parent, with its own subtree per occurrence', () => {
    const forest = buildGenealogyForest(
      [asset(1), asset(2), asset(9), asset(10)],
      [bom(100, 1), bom(200, 2), bom(300, 9)],
      [item(100, 9, 2), item(200, 9, 5), item(300, 10, 1)],
    );
    expect(forest).toHaveLength(2);
    expect(uids(forest)).toEqual(['1', '1/9', '1/9/10', '2', '2/9', '2/9/10']);
    const qtyOf = (nodes: AssetGenealogyNode[], uid: string): number | undefined => {
      for (const n of nodes) {
        if (n.uid === uid) return n.quantity;
        const hit = qtyOf(n.children, uid);
        if (hit !== undefined) return hit;
      }
      return undefined;
    };
    expect(qtyOf(forest, '1/9')).toBe(2);
    expect(qtyOf(forest, '2/9')).toBe(5);
  });

  it('cuts an A↔B cycle without hanging and still surfaces both assets', () => {
    const forest = buildGenealogyForest(
      [asset(1), asset(2)],
      [bom(10, 1), bom(20, 2)],
      [item(10, 2, 1), item(20, 1, 4)],
    );
    // Neither asset has in-degree 0, so both surface via the orphan pass.
    expect(forest).toHaveLength(1);
    expect(forest[0].uid).toBe('1');
    expect(forest[0].children).toHaveLength(1);
    expect(forest[0].children[0].uid).toBe('1/2');
    expect(forest[0].children[0].children).toHaveLength(0); // the edge back to 1 is cut
  });

  it('surfaces a stand-alone asset as a single-node root', () => {
    const forest = buildGenealogyForest([asset(5)], [], []);
    expect(forest).toHaveLength(1);
    expect(forest[0].uid).toBe('5');
    expect(forest[0].children).toHaveLength(0);
  });

  it('skips NULL component lines and lines pointing at unknown assets', () => {
    const forest = buildGenealogyForest(
      [asset(1), asset(2)],
      [bom(10, 1)],
      [item(10, null, 3), item(10, 99, 1), item(10, 2, 4)],
    );
    expect(uids(forest)).toEqual(['1', '1/2']);
    expect(forest[0].children[0].quantity).toBe(4);
  });

  it('ignores unclaimed BOMs but still surfaces their component assets as roots', () => {
    const forest = buildGenealogyForest([asset(7)], [bom(50, null)], [item(50, 7, 2)]);
    // 7 is named by an unclaimed BOM, so it has no in-degree-0 ancestor —
    // the orphan pass surfaces it bare; the BOM itself never appears.
    expect(forest).toHaveLength(1);
    expect(forest[0].uid).toBe('7');
    expect(forest[0].children).toHaveLength(0);
  });

  it('caps walk depth on a pathologically deep chain, surfacing cut links as extra roots', () => {
    const ids = Array.from({ length: 25 }, (_, i) => i + 1);
    const assets = ids.map((id) => asset(id));
    const boms = ids.slice(0, -1).map((id, i) => bom(100 + i, id));
    const items = ids.slice(0, -1).map((id, i) => item(100 + i, ids[i + 1], 1));
    const forest = buildGenealogyForest(assets, boms, items);
    const all = uids(forest);
    // The main chain builds to depth 20 (assets 1..21); the orphan pass
    // re-roots the cut tail at asset 22, keeping 22→25 connected — every
    // asset still appears at least once.
    expect(forest).toHaveLength(2);
    expect(all).toHaveLength(25);
    expect(all[20].split('/')).toHaveLength(21);
    expect(all.slice(21)).toEqual(['22', '22/23', '22/23/24', '22/23/24/25']);
  });
});

describe('node metadata passthrough', () => {
  it('carries category, status label, vendor/version ids and BOM item count', () => {
    const forest = buildGenealogyForest(
      [
        asset(1, {
          category: 'production',
          status: 'Work In Progress',
          statusKey: 'work_in_progress',
          statusShort: 'Work',
          categoryShort: 'Production',
          vendorId: 9,
          versionId: 2,
        }),
        asset(2, { vendor_id: 3 }),
      ],
      [{ id: 10, asset_id: 1, item_count: 4 }],
      [item(10, 2, 3)],
    );
    const root = forest[0];
    expect(root.category).toBe('production');
    expect(root.statusLabel).toBe('Work In Progress');
    expect(root.statusShort).toBe('Work');
    expect(root.categoryShort).toBe('Production');
    expect(root.vendorId).toBe(9);
    expect(root.versionId).toBe(2);
    expect(root.bomItemCount).toBe(4);
    // The walk only ever produces AssetNodes; the union's children typing needs the cast.
    const child = root.children[0] as AssetNode;
    // The list endpoint keeps vendor/version snake_case — both spellings read.
    expect(child.vendorId).toBe(3);
    // No BOM of its own → no item count.
    expect(child.bomItemCount).toBeNull();
    expect(child.statusLabel).toBeUndefined();
    expect(child.statusShort).toBeUndefined();
  });

  it('leaves bomItemCount null when the BOM row omits item_count', () => {
    const forest = buildGenealogyForest([asset(1)], [bom(10, 1)], []);
    expect(forest[0].bomItemCount).toBeNull();
  });
});

describe('visibleRows', () => {
  const chain = () =>
    buildGenealogyForest(
      [asset(1), asset(2), asset(3)],
      [bom(10, 1), bom(20, 2)],
      [item(10, 2, 1), item(20, 3, 2)],
    );

  it('lists roots only when nothing is expanded, at depth 0', () => {
    const rows = visibleRows(chain(), new Set());
    expect(rows.map((r) => r.node.uid)).toEqual(['1']);
    expect(rows[0].depth).toBe(0);
  });

  it('descends one level per expanded uid, skipping collapsed subtrees', () => {
    expect(visibleRows(chain(), new Set(['1'])).map((r) => [r.node.uid, r.depth]))
      .toEqual([['1', 0], ['1/2', 1]]);
    const deep = visibleRows(chain(), new Set(['1', '1/2']));
    expect(deep.map((r) => r.node.uid)).toEqual(['1', '1/2', '1/2/3']);
    expect(deep[2].depth).toBe(2);
  });
});

