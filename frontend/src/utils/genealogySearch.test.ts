import { describe, expect, it } from 'vitest';
import {
  bareTextToChip,
  buildFilterPredicate,
  chipToText,
  filterGenealogy,
  parseExpressionList,
  parseGenealogyQuery,
  readChips,
  resolveEnumValue,
  storeChips,
  suggestGenealogyQuery,
  type GenealogyChip,
} from './genealogySearch';
import {
  buildGenealogyForest,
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

/** Asset nodes of a forest, keyed by uid (path-joined, so diamonds stay apart). */
const assetsByUid = (nodes: AssetGenealogyNode[]): Map<string, AssetNode> => {
  const out = new Map<string, AssetNode>();
  const walk = (list: AssetGenealogyNode[]): void => {
    for (const n of list) {
      if (n.kind === 'asset') out.set(n.uid, n);
      walk(n.children);
    }
  };
  walk(nodes);
  return out;
};

/** uid → child uids (clouds included), for structural assertions. */
const childUids = (nodes: AssetGenealogyNode[]): Map<string, string[]> => {
  const out = new Map<string, string[]>();
  const walk = (list: AssetGenealogyNode[]): void => {
    for (const n of list) {
      out.set(n.uid, n.children.map((c) => c.uid));
      walk(n.children);
    }
  };
  walk(nodes);
  return out;
};

const clouds = (nodes: AssetGenealogyNode[]): Array<{ uid: string; count: number }> => {
  const out: Array<{ uid: string; count: number }> = [];
  const walk = (list: AssetGenealogyNode[]): void => {
    for (const n of list) {
      if (n.kind === 'cloud') out.push({ uid: n.uid, count: n.count });
      walk(n.children);
    }
  };
  walk(nodes);
  return out;
};

describe('parseGenealogyQuery', () => {
  it('resolves every field alias, case- and separator-insensitive', () => {
    expect(parseGenealogyQuery('proc = Buy')).toMatchObject({ field: 'procurement' });
    expect(parseGenealogyQuery('PROCUREMENT = Buy')).toMatchObject({ field: 'procurement' });
    expect(parseGenealogyQuery('cat = Production')).toMatchObject({ field: 'category' });
    expect(parseGenealogyQuery('category = Production')).toMatchObject({ field: 'category' });
    expect(parseGenealogyQuery('status = completed')).toMatchObject({ field: 'status' });
    expect(parseGenealogyQuery('level = Part')).toMatchObject({ field: 'bomLevel' });
    expect(parseGenealogyQuery('bom_level = Part')).toMatchObject({ field: 'bomLevel' });
    expect(parseGenealogyQuery('bom = Part')).toMatchObject({ field: 'bomLevel' });
    expect(parseGenealogyQuery('bomLevel = Part')).toMatchObject({ field: 'bomLevel' });
    expect(parseGenealogyQuery('BOM Qty >= 2')).toMatchObject({ field: 'qty', op: '>=' });
    expect(parseGenealogyQuery('quantity > 1')).toMatchObject({ field: 'qty', op: '>' });
    expect(parseGenealogyQuery('bom_qty < 5')).toMatchObject({ field: 'qty', op: '<' });
    expect(parseGenealogyQuery('On Hand > 0')).toMatchObject({ field: 'onHand', op: '>' });
    expect(parseGenealogyQuery('on_hand >= 1')).toMatchObject({ field: 'onHand', op: '>=' });
    expect(parseGenealogyQuery('stock > 0')).toMatchObject({ field: 'onHand' });
    expect(parseGenealogyQuery('inventory < 9')).toMatchObject({ field: 'onHand', op: '<' });
    expect(parseGenealogyQuery('name = rocket')).toMatchObject({ field: 'name', op: '=' });
    expect(parseGenealogyQuery('code = ASSET-1')).toMatchObject({ field: 'code' });
  });

  it('keeps values verbatim and splits "|" into an OR list', () => {
    expect(parseGenealogyQuery('procurement = Buy | Make')).toEqual({
      field: 'procurement',
      op: '=',
      values: ['Buy', 'Make'],
    });
    expect(parseGenealogyQuery('PROCUREMENT = buy |MAKE')).toEqual({
      field: 'procurement',
      op: '=',
      values: ['buy', 'MAKE'],
    });
  });

  it('reads all five operators', () => {
    expect(parseGenealogyQuery('qty = 2')?.op).toBe('=');
    expect(parseGenealogyQuery('qty > 2')?.op).toBe('>');
    expect(parseGenealogyQuery('qty >= 2')?.op).toBe('>=');
    expect(parseGenealogyQuery('onHand < 2')?.op).toBe('<');
    expect(parseGenealogyQuery('onHand <= 2')?.op).toBe('<=');
  });

  it('rejects comparisons on non-numeric fields and non-numeric values', () => {
    expect(parseGenealogyQuery('status > completed')).toBeNull();
    expect(parseGenealogyQuery('procurement < buy')).toBeNull();
    expect(parseGenealogyQuery('category >= Production')).toBeNull();
    expect(parseGenealogyQuery('name > rocket')).toBeNull();
    expect(parseGenealogyQuery('qty > abc')).toBeNull();
    expect(parseGenealogyQuery('onHand >= two')).toBeNull();
    expect(parseGenealogyQuery('bom qty = 2x')).toBeNull();
  });

  it('rejects unknown fields, bare text, missing field and empty values', () => {
    expect(parseGenealogyQuery('vendor = Acme')).toBeNull();
    expect(parseGenealogyQuery('rocket')).toBeNull(); // bare text = live name substring, not an expression
    expect(parseGenealogyQuery('')).toBeNull();
    expect(parseGenealogyQuery('procurement =')).toBeNull();
    expect(parseGenealogyQuery('procurement = Buy |')).toBeNull();
    expect(parseGenealogyQuery('= Buy')).toBeNull();
  });

  it('resolves typed enum values to canonical keys for chip bubbles', () => {
    expect(resolveEnumValue('procurement', 'Buy')).toMatchObject({ key: 'buy' });
    expect(resolveEnumValue('procurement', 'Make (In-house)')).toMatchObject({ key: 'make' });
    expect(resolveEnumValue('status', 'Released to Production')).toMatchObject({
      key: 'released_to_production',
    });
    expect(resolveEnumValue('category', 'part_design')).toMatchObject({ key: 'part_design' });
    expect(resolveEnumValue('bomLevel', 'Sub-Assembly')).toMatchObject({ key: 'SubAssembly' });
    expect(resolveEnumValue('status', 'nonexistent')).toBeNull();
    expect(resolveEnumValue('qty', '2')).toBeNull();
    expect(resolveEnumValue('name', 'rocket')).toBeNull();
  });
});

describe('buildFilterPredicate', () => {
  const noStock = new Map<number, number>();
  const stock = new Map<number, number>([[1, 7]]);

  // Root 1: work_in_progress / 'Work In Progress' / short 'Work', make, production.
  // Child 1/2: completed, buy, edge qty 3, BOM level SubAssembly.
  const nodesOf = () => {
    const forest = buildGenealogyForest(
      [
        asset(1, {
          statusKey: 'work_in_progress',
          status: 'Work In Progress',
          statusShort: 'Work',
          procurementType: 'make',
          category: 'production',
        }),
        asset(2, { statusKey: 'completed', procurementType: 'buy' }),
      ],
      [bom(10, 1)],
      [{ xbom_id: 10, component_asset_id: 2, quantity: 3, bom_level: 'SubAssembly' }],
    );
    const byUid = assetsByUid(forest);
    return { root: byUid.get('1')!, child: byUid.get('1/2')! };
  };

  const chip = (field: GenealogyChip['field'], values: string[], op: GenealogyChip['op'] = '=') =>
    buildFilterPredicate([{ field, op, values }], '', noStock);

  it('matches enum values by key, label or backend short, normalized', () => {
    const { root, child } = nodesOf();
    expect(chip('status', ['work_in_progress'])(root)).toBe(true);
    expect(chip('status', ['Work In Progress'])(root)).toBe(true);
    expect(chip('status', ['WORK IN PROGRESS'])(root)).toBe(true);
    expect(chip('status', ['Work'])(root)).toBe(true); // backend-owned short label
    expect(chip('status', ['completed'])(root)).toBe(false);
    expect(chip('status', ['completed'])(child)).toBe(true);
    expect(chip('procurement', ['make'])(root)).toBe(true);
    expect(chip('procurement', ['Buy'])(child)).toBe(true);
    expect(chip('procurement', ['Buy (Off-the-shelf)'])(child)).toBe(true);
    expect(chip('procurement', ['make'])(child)).toBe(false);
  });

  it('matches category and BOM level', () => {
    const { root, child } = nodesOf();
    expect(chip('category', ['production'])(root)).toBe(true);
    expect(chip('category', ['Production'])(root)).toBe(true);
    expect(chip('category', ['production'])(child)).toBe(false);
    expect(chip('bomLevel', ['SubAssembly'])(child)).toBe(true);
    expect(chip('bomLevel', ['Sub-Assembly'])(child)).toBe(true);
    expect(chip('bomLevel', ['Part'])(child)).toBe(false);
  });

  it('treats >= and <= as inclusive, > and < as exclusive at the boundary', () => {
    const { child } = nodesOf(); // edge qty 3
    expect(chip('qty', ['3'], '>=')(child)).toBe(true);
    expect(chip('qty', ['3'], '>')(child)).toBe(false);
    expect(chip('qty', ['3'], '<=')(child)).toBe(true);
    expect(chip('qty', ['3'], '<')(child)).toBe(false);
    expect(chip('qty', ['2'], '>')(child)).toBe(true);
  });

  it('never matches qty on roots and defaults uncounted onHand to 0', () => {
    const { root } = nodesOf(); // root: no edge quantity, not in stock
    expect(chip('qty', ['0'], '>=')(root)).toBe(false);
    expect(chip('onHand', ['0'], '>')(root)).toBe(false);
    expect(chip('onHand', ['0'], '>=')(root)).toBe(true); // 0 >= 0
    expect(buildFilterPredicate([{ field: 'onHand', op: '>', values: ['0'] }], '', stock)(root)).toBe(true);
  });

  it('substring-matches name and code case-insensitively, OR across values', () => {
    const { child } = nodesOf();
    const renamed = { ...child, name: 'Rocket Upper Stage' };
    const pred = (values: string[], field: GenealogyChip['field'] = 'name') =>
      buildFilterPredicate([{ field, op: '=', values }], '', noStock);
    expect(pred(['upper'])(renamed)).toBe(true);
    expect(pred(['UPPER'])(renamed)).toBe(true);
    expect(pred(['rocket', 'fin'])(renamed)).toBe(true); // OR list
    expect(pred(['zzz'])(renamed)).toBe(false);
    expect(pred(['asset-2'], 'code')(renamed)).toBe(true);
    expect(pred(['ASSET-2'], 'code')(renamed)).toBe(true);
  });

  it('ANDs multiple chips', () => {
    const { root, child } = nodesOf();
    const both = buildFilterPredicate(
      [
        { field: 'status', op: '=', values: ['completed'] },
        { field: 'qty', op: '>=', values: ['3'] },
      ],
      '',
      noStock,
    );
    expect(both(child)).toBe(true);
    expect(both(root)).toBe(false); // wrong status (and no edge qty)
  });

  it('applies the live box: DSL text parses, bare text is a name substring', () => {
    const { child } = nodesOf();
    const renamed = { ...child, name: 'Rocket Fin' };
    expect(buildFilterPredicate([], 'procurement = buy', noStock)(child)).toBe(true);
    expect(buildFilterPredicate([], 'procurement = make', noStock)(child)).toBe(false);
    expect(buildFilterPredicate([], 'rocket', noStock)(renamed)).toBe(true);
    expect(buildFilterPredicate([], 'fin', noStock)(child)).toBe(false);
    // live DSL text ANDs with committed chips
    expect(
      buildFilterPredicate([{ field: 'status', op: '=', values: ['completed'] }], 'rocket', noStock)(renamed),
    ).toBe(true);
    expect(
      buildFilterPredicate([{ field: 'status', op: '=', values: ['completed'] }], 'zzz', noStock)(renamed),
    ).toBe(false);
  });

  it('live box honors & joins between expressions', () => {
    const { child } = nodesOf();
    const renamed = { ...child, name: 'Rocket Fin' };
    expect(buildFilterPredicate([], 'procurement = buy & fin', noStock)(renamed)).toBe(true);
    expect(buildFilterPredicate([], 'procurement = buy & zzz', noStock)(renamed)).toBe(false);
    expect(buildFilterPredicate([], 'procurement = make & fin', noStock)(renamed)).toBe(false);
    // An unparseable part drops the whole live expression → plain name substring.
    expect(buildFilterPredicate([], 'procurement = buy &', noStock)(renamed)).toBe(false);
  });
});

describe('filterGenealogy', () => {
  // root 1 → children 2 (→ 4) and 3 (→ 5); a second unrelated root 7 (→ 8).
  const branched = () =>
    buildGenealogyForest(
      [asset(1), asset(2), asset(3), asset(4), asset(5), asset(7), asset(8)],
      [bom(10, 1), bom(20, 2), bom(30, 3), bom(70, 7)],
      [item(10, 2, 1), item(10, 3, 1), item(20, 4, 1), item(30, 5, 1), item(70, 8, 1)],
    );

  it('preserves the ancestor chain down to a deep match, no clouds', () => {
    const forest = buildGenealogyForest(
      [asset(1), asset(2), asset(3)],
      [bom(10, 1), bom(20, 2)],
      [item(10, 2, 1), item(20, 3, 2)],
    );
    const filtered = filterGenealogy(forest, (n) => n.id === 3);
    const kids = childUids(filtered);
    expect(kids.get('1')).toEqual(['1/2']);
    expect(kids.get('1/2')).toEqual(['1/2/3']);
    expect(clouds(filtered)).toEqual([]);
  });

  it('collapses a match-free branch into one cloud counting its hidden nodes', () => {
    // Only asset 4 matches: the whole 3 → 5 branch is hidden (2 nodes), and
    // irrelevant root 7 still renders with its whole-subtree cloud.
    const filtered = filterGenealogy(branched(), (n) => n.id === 4);
    const kids = childUids(filtered);
    expect(kids.get('1')).toEqual(['1/2', '1/3#hidden']);
    expect(kids.get('1/2')).toEqual(['1/2/4']);
    expect(clouds(filtered)).toEqual([
      { uid: '1/3#hidden', count: 2 },
      { uid: '7#hidden', count: 1 },
    ]);
  });

  it('shows an irrelevant root with one whole-subtree cloud (descendants only)', () => {
    const filtered = filterGenealogy(branched(), (n) => n.id === 4);
    const kids = childUids(filtered);
    // Root 7 has no match anywhere below: root row + one cloud over 7's subtree.
    expect(kids.get('7')).toEqual(['7#hidden']);
    expect(clouds(filtered)).toContainEqual({ uid: '7#hidden', count: 1 });
    // Nothing matches inside root 1's chain to 4 beyond 2 → 4; 2's siblings cut.
    expect(filtered).toHaveLength(2);
  });

  it('clouds the children of a match whose descendants do not match', () => {
    const filtered = filterGenealogy(branched(), (n) => n.id === 1);
    const kids = childUids(filtered);
    expect(kids.get('1')).toEqual(['1/2#hidden', '1/3#hidden']);
    expect(clouds(filtered)).toContainEqual({ uid: '1/2#hidden', count: 2 }); // 2 + 4
    expect(clouds(filtered)).toContainEqual({ uid: '1/3#hidden', count: 2 }); // 3 + 5
  });

  it('counts a diamond asset per occurrence, with unique cloud uids', () => {
    const forest = buildGenealogyForest(
      [asset(1), asset(2), asset(9), asset(10)],
      [bom(100, 1), bom(200, 2), bom(300, 9)],
      [item(100, 9, 2), item(200, 9, 5), item(300, 10, 1)],
    );
    const filtered = filterGenealogy(forest, (n) => n.id === 9);
    const kids = childUids(filtered);
    expect(kids.get('1')).toEqual(['1/9']);
    expect(kids.get('2')).toEqual(['2/9']);
    expect(kids.get('1/9')).toEqual(['1/9/10#hidden']);
    expect(kids.get('2/9')).toEqual(['2/9/10#hidden']);
    const cs = clouds(filtered);
    expect(cs.map((c) => c.uid).sort()).toEqual(['1/9/10#hidden', '2/9/10#hidden']);
    expect(new Set(cs.map((c) => c.uid)).size).toBe(cs.length); // React keys stay unique
  });

  it('keeps cloud uids unique across roots and branches', () => {
    // Only asset 3 matches: 2 is cut under root 1, 3 keeps its child 5's cloud,
    // root 7 is irrelevant.
    const filtered = filterGenealogy(branched(), (n) => n.id === 3);
    const cs = clouds(filtered);
    expect(cs.map((c) => c.uid).sort()).toEqual(['1/2#hidden', '1/3/5#hidden', '7#hidden']);
    expect(new Set(cs.map((c) => c.uid)).size).toBe(cs.length);
    expect(childUids(filtered).get('1')).toEqual(['1/2#hidden', '1/3']);
    expect(childUids(filtered).get('1/3')).toEqual(['1/3/5#hidden']);
    expect(childUids(filtered).get('7')).toEqual(['7#hidden']);
  });

  it('renders an isolated non-matching root bare — nothing hidden to cloud', () => {
    const forest = buildGenealogyForest([asset(5)], [], []);
    const filtered = filterGenealogy(forest, () => false);
    expect(filtered).toHaveLength(1);
    expect(filtered[0].children).toEqual([]);
  });

  it('renders every root with clouds when nothing matches at all', () => {
    const filtered = filterGenealogy(branched(), () => false);
    expect(filtered).toHaveLength(2); // roots 1 and 7 both survive
    expect(filtered.every((r) => r.kind === 'asset')).toBe(true);
    expect(clouds(filtered).map((c) => c.uid).sort()).toEqual(['1#hidden', '7#hidden']);
    // Root 1's cloud counts all 4 hidden descendants (2, 3, 4, 5); root 7's counts its 1.
    expect(clouds(filtered).find((c) => c.uid === '1#hidden')?.count).toBe(4);
    expect(clouds(filtered).find((c) => c.uid === '7#hidden')?.count).toBe(1);
  });
});

describe('chipToText round-trip', () => {
  it('re-parses to an equivalent chip (click-to-edit)', () => {
    const chips: GenealogyChip[] = [
      { field: 'name', op: '=', values: ['Rocket Upper Stage'] },
      { field: 'code', op: '=', values: ['ASSET-048'] },
      { field: 'procurement', op: '=', values: ['Buy', 'Make'] },
      { field: 'category', op: '=', values: ['Order and Serialization'] },
      { field: 'status', op: '=', values: ['released_to_production'] },
      { field: 'bomLevel', op: '=', values: ['Sub-Assembly'] },
      { field: 'qty', op: '>=', values: ['2'] },
      { field: 'onHand', op: '>', values: ['0'] },
      { field: 'qty', op: '<=', values: ['10'] },
    ];
    for (const chip of chips) {
      expect(parseGenealogyQuery(chipToText(chip))).toEqual(chip);
    }
  });
});

describe('bareTextToChip', () => {
  it('splits bare text on "|" into an OR list that round-trips', () => {
    // A literal pipe in a name chip used to break click-to-edit: chipToText
    // re-joined it into text the parser split (or rejected) again.
    const chip = bareTextToChip('proc |')!;
    expect(chip).toEqual({ field: 'name', op: '=', values: ['proc'] });
    expect(parseGenealogyQuery(chipToText(chip))).toEqual(chip);
    expect(bareTextToChip('foo|bar')).toEqual({ field: 'name', op: '=', values: ['foo', 'bar'] });
  });

  it('rejects pipe-only text and keeps plain bare text as one value', () => {
    expect(bareTextToChip('||')).toBeNull();
    expect(bareTextToChip('rocket')).toEqual({ field: 'name', op: '=', values: ['rocket'] });
  });
});

describe('parseExpressionList', () => {
  it('joins &-separated expressions into multiple chips', () => {
    expect(parseExpressionList('procurement = Buy & status = completed')).toEqual([
      { field: 'procurement', op: '=', values: ['Buy'] },
      { field: 'status', op: '=', values: ['completed'] },
    ]);
    expect(parseExpressionList('procurement = Buy | Make & rocket')).toEqual([
      { field: 'procurement', op: '=', values: ['Buy', 'Make'] },
      { field: 'name', op: '=', values: ['rocket'] },
    ]);
    expect(parseExpressionList('rocket & fin')).toEqual([
      { field: 'name', op: '=', values: ['rocket'] },
      { field: 'name', op: '=', values: ['fin'] },
    ]);
  });

  it('rejects the whole list when any part fails — trailing & or a bad expression', () => {
    expect(parseExpressionList('procurement = Buy &')).toBeNull();
    expect(parseExpressionList('& status = completed')).toBeNull();
    expect(parseExpressionList('status > completed & procurement = Buy')).toBeNull();
    expect(parseExpressionList('')).toBeNull();
  });

  it('round-trips each chip back through chipToText', () => {
    const list = parseExpressionList('procurement = Buy & bom qty >= 2')!;
    for (const chip of list) {
      expect(parseGenealogyQuery(chipToText(chip))).toEqual(chip);
    }
  });
});

describe('chip persistence (storeChips / readChips)', () => {
  it('round-trips chips through their stored text', () => {
    const chips: GenealogyChip[] = [
      { field: 'procurement', op: '=', values: ['Buy', 'Make'] },
      { field: 'name', op: '=', values: ['rocket'] },
      { field: 'onHand', op: '>', values: ['0'] },
    ];
    expect(readChips(storeChips(chips))).toEqual(chips);
  });

  it('drops malformed or stale entries instead of throwing', () => {
    expect(readChips(null)).toEqual([]);
    expect(readChips('not json')).toEqual([]);
    expect(readChips('{"a":1}')).toEqual([]);
    expect(readChips('["Name = rocket", 42, null, "bogus = x"]')).toEqual([
      { field: 'name', op: '=', values: ['rocket'] },
    ]);
  });
});

describe('suggestGenealogyQuery', () => {
  it('completes field keys as the user types, replacing the whole field token', () => {
    expect(suggestGenealogyQuery('proc')).toEqual([
      { insert: 'Procurement', replaceStart: 0, replaceEnd: 4 },
    ]);
    expect(suggestGenealogyQuery('on_h')).toEqual([
      { insert: 'On Hand', replaceStart: 0, replaceEnd: 4 },
    ]);
    expect(suggestGenealogyQuery('bom qty')).toEqual([
      { insert: 'BOM Qty', replaceStart: 0, replaceEnd: 7 },
    ]);
  });

  it('lets an exact normalized alias win outright — `bom` never also offers qty', () => {
    expect(suggestGenealogyQuery('bom')).toEqual([
      { insert: 'BOM Level', replaceStart: 0, replaceEnd: 3 },
    ]);
  });

  it('completes canonical enum values after `field =`, bare (the DSL has no quoting)', () => {
    expect(suggestGenealogyQuery('procurement = ')).toEqual([
      { insert: 'Buy (Off-the-shelf)', replaceStart: 14, replaceEnd: 14 },
      { insert: 'Make (In-house)', replaceStart: 14, replaceEnd: 14 },
      { insert: 'Outsource (Contract Manufacturer)', replaceStart: 14, replaceEnd: 14 },
    ]);
  });

  it('narrows values by prefix and replaces only the value token', () => {
    expect(suggestGenealogyQuery('procurement = Buy | M')).toEqual([
      { insert: 'Make (In-house)', replaceStart: 20, replaceEnd: 21 },
    ]);
    expect(suggestGenealogyQuery('status = rele')).toEqual([
      { insert: 'Released as Prototype', replaceStart: 9, replaceEnd: 13 },
      { insert: 'Released to Production', replaceStart: 9, replaceEnd: 13 },
    ]);
  });

  it('offers every status value and closes once the typed value is already canonical', () => {
    // The trimmed vocabulary (ends at queued_for_production) is under the cap of 10.
    expect(suggestGenealogyQuery('status = ')).toHaveLength(9);
    expect(suggestGenealogyQuery('procurement = Buy (Off-the-shelf)')).toEqual([]);
  });

  it('offers nothing for numeric or free-text fields, comparisons and garbage', () => {
    expect(suggestGenealogyQuery('qty >= ')).toEqual([]);
    expect(suggestGenealogyQuery('on_hand > 1')).toEqual([]);
    expect(suggestGenealogyQuery('name = rocket')).toEqual([]);
    expect(suggestGenealogyQuery('status > completed')).toEqual([]);
    expect(suggestGenealogyQuery('')).toEqual([]);
    expect(suggestGenealogyQuery('   ')).toEqual([]);
    expect(suggestGenealogyQuery('rocket')).toEqual([]);
    expect(suggestGenealogyQuery('foo = b')).toEqual([]);
    expect(suggestGenealogyQuery('___')).toEqual([]);
  });

  it('completes within the last &-separated segment', () => {
    expect(suggestGenealogyQuery('procurement = Buy & st')).toEqual([
      { insert: 'Status', replaceStart: 20, replaceEnd: 22 },
      { insert: 'On Hand', replaceStart: 20, replaceEnd: 22 },
    ]);
    expect(suggestGenealogyQuery('procurement = Buy & status = rel')).toEqual([
      { insert: 'Released as Prototype', replaceStart: 29, replaceEnd: 32 },
      { insert: 'Released to Production', replaceStart: 29, replaceEnd: 32 },
    ]);
    expect(suggestGenealogyQuery('procurement = Buy &')).toEqual([]);
  });
});