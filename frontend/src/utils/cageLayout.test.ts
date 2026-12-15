import { describe, expect, it } from 'vitest';
import type { Cage, InventoryLot } from '../types';
import {
  layout,
  CAGE_W,
  CAGE_HEADER,
  CAGE_PAD,
  LOT_H,
  LOT_GAP,
  LOT_W,
  GRID_COLS,
  GRID_GAP_X,
  GRID_GAP_Y,
  MIN_CAGE_H,
} from './cageLayout';

const cage = (id: number, pos?: [number | null, number | null]): Cage => ({
  id,
  code: `C-${id}`,
  name: `Cage ${id}`,
  pos_x: pos?.[0] ?? null,
  pos_y: pos?.[1] ?? null,
  created_at: '',
  updated_at: '',
});

const lot = (id: number, cageId: number, pos?: [number | null, number | null]): InventoryLot => ({
  id,
  cage_id: cageId,
  lot_number: `L-${id}`,
  pos_x: pos?.[0] ?? null,
  pos_y: pos?.[1] ?? null,
  created_at: '',
  updated_at: '',
});

describe('cageLayout', () => {
  it('grids unplaced cages three per row', () => {
    const { cages } = layout([cage(1), cage(2), cage(3), cage(4)], []);
    expect(cages.map((c) => [c.x, c.y])).toEqual([
      [0, 0],
      [CAGE_W + GRID_GAP_X, 0],
      [2 * (CAGE_W + GRID_GAP_X), 0],
      // Row two starts below the tallest cage of row one.
      [0, MIN_CAGE_H + GRID_GAP_Y],
    ]);
    expect(cages.every((c) => c.width === CAGE_W && c.height === MIN_CAGE_H)).toBe(true);
  });

  it('lets a saved cage position override the grid', () => {
    const { cages } = layout([cage(1, [500, 300]), cage(2)], []);
    const placed = cages.find((c) => c.cage.id === 1)!;
    const auto = cages.find((c) => c.cage.id === 2)!;
    expect([placed.x, placed.y]).toEqual([500, 300]);
    // The unplaced cage takes the first grid slot, regardless of the saved one.
    expect([auto.x, auto.y]).toEqual([0, 0]);
  });

  it('stacks unplaced lots inside their cage in catalog order', () => {
    const { lots } = layout([cage(1)], [lot(10, 1), lot(11, 1)]);
    expect(lots.map((l) => [l.x, l.y])).toEqual([
      [CAGE_PAD, CAGE_HEADER + CAGE_PAD],
      [CAGE_PAD, CAGE_HEADER + CAGE_PAD + LOT_H + LOT_GAP],
    ]);
    expect(lots.every((l) => l.width === LOT_W && l.height === LOT_H)).toBe(true);
  });

  it("keeps each cage's stack independent", () => {
    const { lots } = layout([cage(1), cage(2)], [lot(10, 1), lot(11, 2)]);
    // Both stacks start at the same relative slot — positions are per-cage.
    expect(lots.every((l) => l.y === CAGE_HEADER + CAGE_PAD)).toBe(true);
  });

  it('lets a saved lot position override the stack', () => {
    const { lots } = layout([cage(1)], [lot(10, 1, [40, 200]), lot(11, 1)]);
    const saved = lots.find((l) => l.lot.id === 10)!;
    const auto = lots.find((l) => l.lot.id === 11)!;
    expect([saved.x, saved.y]).toEqual([40, 200]);
    // The auto-stacked lot still starts at the top of the stack area.
    expect([auto.x, auto.y]).toEqual([CAGE_PAD, CAGE_HEADER + CAGE_PAD]);
  });

  it('grows the cage height to fit its deepest lot', () => {
    const { cages } = layout([cage(1)], [lot(10, 1, [0, 200])]);
    expect(cages[0].height).toBe(200 + LOT_H + CAGE_PAD);
    // …but never below the empty-cage drop target.
    const empty = layout([cage(2)], []).cages[0];
    expect(empty.height).toBe(MIN_CAGE_H);
  });

  it('respects GRID_COLS when rowing', () => {
    const many = Array.from({ length: 7 }, (_, i) => cage(i + 1));
    const { cages } = layout(many, []);
    const rows = new Set(cages.map((c) => c.y));
    expect(rows.size).toBe(Math.ceil(7 / GRID_COLS));
  });
});