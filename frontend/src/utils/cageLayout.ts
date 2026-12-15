/**
 * Floor-plan layout math for the CageLotMap canvas — pure, so the grid and
 * stack rules are testable without React. Saved `pos_x`/`pos_y`
 * (`m20261213_023`) win; NULL rows fall back to deterministic auto-layout:
 * cages grid three per row, lots stack inside their cage below the header.
 * Cage heights grow to fit their deepest lot, so a saved layout never clips.
 *
 * Lot positions are relative to their parent cage (React Flow's grouped-node
 * convention) — moving a cage carries its lots with it.
 */

import type { Cage, InventoryLot } from '../types';

export const CAGE_W = 260;
export const CAGE_HEADER = 56;
export const CAGE_PAD = 12;
export const LOT_W = CAGE_W - CAGE_PAD * 2;
export const LOT_H = 40;
export const LOT_GAP = 8;
export const GRID_COLS = 3;
export const GRID_GAP_X = 60;
export const GRID_GAP_Y = 48;
/** An empty cage is still a drop target — this tall. */
export const MIN_CAGE_H = CAGE_HEADER + 56;

export interface PlacedCage {
  cage: Cage;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PlacedLot {
  lot: InventoryLot;
  /** Relative to the parent cage's top-left. */
  x: number;
  y: number;
  width: number;
  height: number;
}

const isPlaced = (x: number | null | undefined, y: number | null | undefined): boolean =>
  x != null && y != null;

export function layout(
  cages: Cage[],
  lots: InventoryLot[],
): { cages: PlacedCage[]; lots: PlacedLot[] } {
  // 1. Lots per cage: a saved position wins, the rest stack in catalog order.
  const lotsByCage = new Map<number, PlacedLot[]>();
  for (const c of cages) {
    const placed: PlacedLot[] = [];
    let stackY = CAGE_HEADER + CAGE_PAD;
    for (const l of lots.filter((l) => l.cage_id === c.id)) {
      if (isPlaced(l.pos_x, l.pos_y)) {
        placed.push({ lot: l, x: l.pos_x!, y: l.pos_y!, width: LOT_W, height: LOT_H });
      } else {
        placed.push({ lot: l, x: CAGE_PAD, y: stackY, width: LOT_W, height: LOT_H });
        stackY += LOT_H + LOT_GAP;
      }
    }
    lotsByCage.set(c.id, placed);
  }

  // 2. Cage heights fit their deepest lot (empty cages keep the drop target).
  const heightOf = (c: Cage): number => {
    const childBottom = Math.max(0, ...(lotsByCage.get(c.id) ?? []).map((p) => p.y + p.height));
    return Math.max(MIN_CAGE_H, childBottom + CAGE_PAD);
  };

  // 3. Cages: a saved position wins, the rest grid into rows of GRID_COLS.
  const placedCages: PlacedCage[] = [];
  const unplaced: Cage[] = [];
  for (const c of cages) {
    if (isPlaced(c.pos_x, c.pos_y)) {
      placedCages.push({ cage: c, x: c.pos_x!, y: c.pos_y!, width: CAGE_W, height: heightOf(c) });
    } else {
      unplaced.push(c);
    }
  }
  let rowY = 0;
  for (let i = 0; i < unplaced.length; i += GRID_COLS) {
    const row = unplaced.slice(i, i + GRID_COLS);
    const heights = row.map(heightOf);
    row.forEach((c, col) => {
      placedCages.push({ cage: c, x: col * (CAGE_W + GRID_GAP_X), y: rowY, width: CAGE_W, height: heights[col] });
    });
    rowY += Math.max(...heights, MIN_CAGE_H) + GRID_GAP_Y;
  }

  return { cages: placedCages, lots: [...lotsByCage.values()].flat() };
}