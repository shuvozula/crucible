import { describe, expect, it } from 'vitest';
import { buildSwimlanes, categoryKeyOf, edgeScrollDir, rowMatches, type BoardRow } from './swimlanes';

const row = (id: number, extra: Partial<BoardRow> = {}): BoardRow => ({
  id,
  assetCode: `ASSET-${id}`,
  name: `Asset ${id}`,
  ...extra,
});

describe('buildSwimlanes', () => {
  it('creates every status lane of the category, in order, empty lanes included', () => {
    const lanes = buildSwimlanes(
      [row(1, { category: 'part_design', statusKey: 'design_under_review' })],
      'part_design',
    );
    expect(lanes.map((l) => l.key)).toEqual([
      'design_draft',
      'design_under_review',
      'released_as_prototype',
      'released_to_production',
      'obsolete_design',
      'planned_scheduled', // bridge into order_serialization
    ]);
    expect(lanes[0]!.cards).toEqual([]);
    expect(lanes[1]!.cards.map((c) => c.id)).toEqual([1]);
    expect(lanes[5]!.bridgeOf).toBe('order_serialization');
  });

  it('keeps only rows of the tab category, normalizing separator forms', () => {
    const lanes = buildSwimlanes(
      [
        row(1, { category: 'part_design', statusKey: 'design_draft' }),
        row(2, { category: 'production', statusKey: 'planned_scheduled' }),
        row(3, { category: 'order-serialization', statusKey: 'kitted_allocated' }),
      ],
      'order_serialization',
    );
    expect(lanes.map((l) => l.key)).toEqual([
      'planned_scheduled',
      'kitted_allocated',
      'serialized_for_pre_production',
      'queued_for_production', // bridge into production
    ]);
    expect(lanes[0]!.cards).toEqual([]); // other categories' rows are dropped
    expect(lanes[1]!.cards.map((c) => c.id)).toEqual([3]);
  });

  it('buckles unknown and missing statusKey rows into a trailing Other lane', () => {
    const lanes = buildSwimlanes(
      [
        row(1, { category: 'production', statusKey: 'queued_for_production' }),
        row(2, { category: 'production', statusKey: 'work_in_progress' }), // legacy post-queue status
        row(3, { category: 'production' }), // no statusKey at all
      ],
      'production',
    );
    expect(lanes).toHaveLength(2); // the single production lane + Other
    expect(lanes[0]!.key).toBe('queued_for_production');
    expect(lanes[0]!.cards.map((c) => c.id)).toEqual([1]);
    expect(lanes[1]!.key).toBe('other');
    expect(lanes[1]!.cards.map((c) => c.id)).toEqual([2, 3]);
  });

  it('omits the Other lane when every row has a known status', () => {
    const lanes = buildSwimlanes(
      [row(1, { category: 'part_design', statusKey: 'obsolete_design' })],
      'part_design',
    );
    expect(lanes).toHaveLength(6); // 5 own lanes + the order_serialization bridge
    expect(lanes.some((l) => l.key === 'other')).toBe(false);
  });

  it('bridges the next category: its first status lands in the bridge lane, tagged', () => {
    const lanes = buildSwimlanes(
      [row(1, { category: 'part_design', statusKey: 'planned_scheduled' })],
      'part_design',
    );
    const bridge = lanes[5]!;
    expect(bridge.key).toBe('planned_scheduled');
    expect(bridge.bridgeOf).toBe('order_serialization');
    expect(bridge.cards.map((c) => c.id)).toEqual([1]); // the bridge, not Other
    expect(lanes.some((l) => l.key === 'other')).toBe(false);
  });

  it('mirrors the next category into the bridge: handed-off cards stay until they move on', () => {
    const lanes = buildSwimlanes(
      [
        row(1, { category: 'order_serialization', statusKey: 'planned_scheduled' }),
        row(2, { category: 'order_serialization', statusKey: 'kitted_allocated' }), // moved on
      ],
      'part_design',
    );
    const bridge = lanes[5]!;
    expect(bridge.bridgeOf).toBe('order_serialization');
    expect(bridge.cards.map((c) => c.id)).toEqual([1]); // only the first status mirrors
    expect(bridge.cards[0]!.crossCategory).toBe(true);
    expect(lanes.some((l) => l.key === 'other')).toBe(false);
  });

  it("mirrors production's queue into the order_serialization bridge lane", () => {
    const lanes = buildSwimlanes(
      [row(1, { category: 'production', statusKey: 'queued_for_production' })],
      'order_serialization',
    );
    const bridge = lanes[3]!;
    expect(bridge.key).toBe('queued_for_production');
    expect(bridge.bridgeOf).toBe('production');
    expect(bridge.cards.map((c) => c.id)).toEqual([1]);
    expect(bridge.cards[0]!.crossCategory).toBe(true);
  });

  it('production — the last category — is one handoff lane with no bridge', () => {
    const lanes = buildSwimlanes(
      [row(1, { category: 'production', statusKey: 'queued_for_production' })],
      'production',
    );
    expect(lanes.map((l) => l.key)).toEqual(['queued_for_production']);
    expect(lanes[0]!.bridgeOf).toBeUndefined();
    expect(lanes[0]!.cards.map((c) => c.id)).toEqual([1]);
  });

  it('falls back to snake_case asset_code, the id, and unitCost for card fields', () => {
    const lanes = buildSwimlanes(
      [
        row(9, {
          category: 'part_design',
          statusKey: 'design_draft',
          assetCode: undefined,
          asset_code: 'OLD-9',
          rolledUpCost: '12.50',
        }),
        row(10, { category: 'part_design', statusKey: 'design_draft', unitCost: 3 }),
        row(11, {
          category: 'part_design',
          statusKey: 'design_draft',
          assetCode: undefined,
          name: undefined,
        }),
      ],
      'part_design',
    );
    const cards = lanes[0]!.cards;
    expect(cards[0]).toEqual({ id: 9, code: 'OLD-9', name: 'Asset 9', cost: '12.50', isEquipment: false });
    expect(cards[1]!.cost).toBe(3);
    expect(cards[2]).toEqual({ id: 11, code: '#11', name: '', cost: null, isEquipment: false });
  });
});

describe('categoryKeyOf', () => {
  // Same normalization as the list's Category cell — words are kept, so a
  // label like "Order and Serialization" does NOT map to its key; rows carry
  // the snake_case key, and this only folds legacy separator/case variants.
  it('lowercases and folds separators; junk maps to an empty key', () => {
    expect(categoryKeyOf('Part Design')).toBe('part_design');
    expect(categoryKeyOf('part-design')).toBe('part_design');
    expect(categoryKeyOf('PRODUCTION')).toBe('production');
    expect(categoryKeyOf(null)).toBe('');
  });
});

describe('rowMatches', () => {
  it('matches asset code or name, case-insensitively; blank query matches all', () => {
    const r = row(1, { assetCode: 'PLATE-01', name: 'Aluminum Plate' });
    expect(rowMatches(r, 'plate')).toBe(true);
    expect(rowMatches(r, 'PLATE-01')).toBe(true);
    expect(rowMatches(r, '  plate-01 ')).toBe(true); // trimmed like the list's search
    expect(rowMatches(r, 'steel')).toBe(false);
    expect(rowMatches(r, '   ')).toBe(true);
    expect(rowMatches(row(2, { assetCode: undefined, asset_code: 'OLD-2' }), 'old-2')).toBe(true);
  });
});

describe('edgeScrollDir', () => {
  // A strip at left=0, width=1000: zones are x <= 200 (left) and x >= 800 (right).
  it('is -1 in the left 20%, +1 in the right 20%, 0 between; offsets shift the zones', () => {
    expect(edgeScrollDir(0, 0, 1000)).toBe(-1); // at the left edge
    expect(edgeScrollDir(200, 0, 1000)).toBe(-1); // boundary is inclusive
    expect(edgeScrollDir(201, 0, 1000)).toBe(0);
    expect(edgeScrollDir(500, 0, 1000)).toBe(0); // middle of the strip
    expect(edgeScrollDir(799, 0, 1000)).toBe(0);
    expect(edgeScrollDir(800, 0, 1000)).toBe(1); // boundary is inclusive
    expect(edgeScrollDir(1000, 0, 1000)).toBe(1); // at the right edge
    expect(edgeScrollDir(1100, 1000, 500)).toBe(-1); // strip at x=1000..1500: left zone to 1100
    expect(edgeScrollDir(1101, 1000, 500)).toBe(0);
    expect(edgeScrollDir(1400, 1000, 500)).toBe(1); // right zone from 1400
    expect(edgeScrollDir(1399, 1000, 500)).toBe(0);
  });
});