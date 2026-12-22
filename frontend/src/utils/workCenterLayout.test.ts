import { describe, expect, it } from 'vitest';
import { focusViewport, normalizePolygon, translateRing } from './workCenterLayout';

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

describe('focusViewport', () => {
  const box = { x: 0, y: 0, width: 160, height: 100 };

  it('centers the bounds in the visible area, zoom capped at maxZoom', () => {
    // The fit would be 4×; the cap holds it at 2×, so the box center (80, 50)
    // lands at screen (240 + 160, 200 + 100) = (400, 300) — the area center.
    expect(focusViewport(box, 800, 600, 0.1, 2)).toEqual({ x: 240, y: 200, zoom: 2 });
  });

  it('zooms out to fit bounds larger than the visible area', () => {
    // fit = min(400/1250, 300/1000) = 0.3.
    expect(focusViewport({ x: 0, y: 0, width: 1000, height: 800 }, 400, 300, 0.1, 2)).toEqual({
      x: 50,
      y: 30,
      zoom: 0.3,
    });
  });

  it('clamps huge bounds in a tiny area to minZoom', () => {
    // fit = 200/12500 = 0.016, below the 0.1 floor.
    expect(focusViewport({ x: 0, y: 0, width: 10000, height: 10000 }, 200, 200, 0.1, 2)).toEqual({
      x: -400,
      y: -400,
      zoom: 0.1,
    });
  });

  it('centers in the drawer-inset area, not the full canvas', () => {
    // The side drawer covers the right 448px of an 800px canvas: the box center
    // must land at the center of the remaining 352px, not at 400.
    const visW = 800 - 448;
    const vp = focusViewport(box, visW, 600, 0.1, 2);
    const screenCx = vp.x + (box.x + box.width / 2) * vp.zoom;
    const screenCy = vp.y + (box.y + box.height / 2) * vp.zoom;
    expect(screenCx).toBeCloseTo(visW / 2);
    expect(screenCy).toBeCloseTo(300);
  });

  it('degenerate 0×0 bounds clamp to maxZoom without NaN', () => {
    const vp = focusViewport({ x: 10, y: 20, width: 0, height: 0 }, 800, 600, 0.1, 2);
    expect(vp.zoom).toBe(2);
    expect(vp.x).toBe(400 - 10 * 2);
    expect(vp.y).toBe(300 - 20 * 2);
    expect(Number.isNaN(vp.x)).toBe(false);
    expect(Number.isNaN(vp.y)).toBe(false);
  });
});