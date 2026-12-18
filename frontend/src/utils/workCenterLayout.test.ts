import { describe, expect, it } from 'vitest';
import { normalizePolygon, translateRing } from './workCenterLayout';

describe('normalizePolygon', () => {
  it('translates the polygon so min-x/min-y sits at the origin', () => {
    const { points } = normalizePolygon([[100, 50], [300, 50], [300, 250], [100, 250]]);
    expect(points).toEqual([
      { x: 0, y: 0 },
      { x: 200, y: 0 },
      { x: 200, y: 200 },
      { x: 0, y: 200 },
    ]);
  });

  it('reports the bounding-box width and height', () => {
    const { width, height } = normalizePolygon([[10, 20], [210, 45]]);
    expect([width, height]).toEqual([200, 25]);
  });

  it('leaves an already-at-origin polygon unchanged', () => {
    const { points, width, height } = normalizePolygon([[0, 0], [120, 0], [120, 80]]);
    expect(points).toEqual([{ x: 0, y: 0 }, { x: 120, y: 0 }, { x: 120, y: 80 }]);
    expect([width, height]).toEqual([120, 80]);
  });

  it('handles negative coordinates (translates to min, not to zero)', () => {
    const { points, width } = normalizePolygon([[-40, -10], [60, 10]]);
    expect(points[0]).toEqual({ x: 0, y: 0 });
    expect(width).toBe(100);
  });

  it('collapses empty, null and malformed polygons to zeros', () => {
    const zeros = { points: [], width: 0, height: 0 };
    expect(normalizePolygon(null)).toEqual(zeros);
    expect(normalizePolygon(undefined)).toEqual(zeros);
    expect(normalizePolygon([])).toEqual(zeros);
    // A non-array point, a lone coordinate and a NaN each poison the whole polygon.
    expect(normalizePolygon([[1, 2], null as unknown as number[]])).toEqual(zeros);
    expect(normalizePolygon([[1]])).toEqual(zeros);
    expect(normalizePolygon([[NaN, 0]])).toEqual(zeros);
  });
});

describe('translateRing', () => {
  it('moves every point of an open ring, keeping it open', () => {
    expect(translateRing([[10, 20], [170, 20], [170, 120], [10, 120]], 5, -3)).toEqual([
      [15, 17],
      [175, 17],
      [175, 117],
      [15, 117],
    ]);
  });

  it('handles negative and zero deltas', () => {
    expect(translateRing([[-10, -10], [10, 10]], 0, 0)).toEqual([[-10, -10], [10, 10]]);
    expect(translateRing([[100, 50]], -100, -50)).toEqual([[0, 0]]);
  });

  it('leaves an empty ring empty', () => {
    expect(translateRing([], 4, 4)).toEqual([]);
  });
});