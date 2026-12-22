// ============================================
// Work-center floor layout math — pure, no React
// ============================================

export interface PolygonLayout {
  points: { x: number; y: number }[];
  width: number;
  height: number;
}

const EMPTY: PolygonLayout = { points: [], width: 0, height: 0 };

/**
 * Translates a canvas polygon so its min-x/min-y corner sits at (0,0) and
 * reports the bounding box the map node is sized to. Empty, null or malformed
 * polygons (non-array points, non-finite coordinates) collapse to zeros so
 * callers can render "no outline" without special-casing.
 */
export function normalizePolygon(polygon: number[][] | null | undefined): PolygonLayout {
  if (!Array.isArray(polygon) || polygon.length === 0) return EMPTY;
  const valid = polygon.every(
    (p) => Array.isArray(p) && p.length >= 2 && Number.isFinite(p[0]) && Number.isFinite(p[1]),
  );
  if (!valid) return EMPTY;
  const xs = polygon.map((p) => p[0]);
  const ys = polygon.map((p) => p[1]);
  const minX = Math.min(...xs);
  const minY = Math.min(...ys);
  return {
    points: polygon.map((p) => ({ x: p[0] - minX, y: p[1] - minY })),
    width: Math.max(...xs) - minX,
    height: Math.max(...ys) - minY,
  };
}

/**
 * Translates an open ring `[[x,y],…]` by (dx, dy), keeping absolute canvas
 * coordinates — dragging a station moves its stored polygon (round 4.5)
 * instead of flattening it to a top-left corner. Empty ring stays empty.
 */
export function translateRing(ring: number[][], dx: number, dy: number): number[][] {
  return ring.map(([x, y]) => [x + dx, y + dy]);
}

/**
 * React Flow viewport that fits `bounds` into a visible area of the given
 * size and centers it there, with breathing room, zoom clamped to
 * [minZoom, maxZoom]. Zero-size bounds fit to maxZoom instead of dividing
 * by zero — callers keep the visible dims positive.
 */
export function focusViewport(
  bounds: { x: number; y: number; width: number; height: number },
  visibleWidth: number,
  visibleHeight: number,
  minZoom: number,
  maxZoom: number,
): { x: number; y: number; zoom: number } {
  const fit = Math.min(
    visibleWidth / (bounds.width * 1.25),
    visibleHeight / (bounds.height * 1.25),
  );
  const zoom = Math.min(maxZoom, Math.max(minZoom, fit));
  return {
    zoom,
    x: visibleWidth / 2 - (bounds.x + bounds.width / 2) * zoom,
    y: visibleHeight / 2 - (bounds.y + bounds.height / 2) * zoom,
  };
}