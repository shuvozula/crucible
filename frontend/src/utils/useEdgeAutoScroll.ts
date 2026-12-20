import { useRef } from 'react';
import { edgeScrollDir } from './swimlanes';

/**
 * Drag edge auto-scroll, shared by the Asset board and the Work-Orders board:
 * while the drag pointer sits in a strip edge zone (the left/right 20% of the
 * element `stripRef` points at), a rAF loop advances scrollLeft that way so
 * lanes past the viewport come to the card. Call `autoScrollOver(clientX)`
 * from the strip's `onDragOver`; `stopAutoScroll()` when the drag ends or the
 * pointer leaves the strip.
 *
 * Extracted from AssetBoard unchanged (amendment 5, 2026-12-18).
 *
 * shortcut: native HTML5 drag events — mouse only; @dnd-kit is the upgrade
 * path if touch dragging ever matters.
 */
export function useEdgeAutoScroll() {
  const stripRef = useRef<HTMLDivElement>(null);
  const autoScrollRaf = useRef<number | null>(null);
  /** Latest zone direction (-1/0/1), re-read every frame so dragging across the strip mid-loop flips the scroll. */
  const autoScrollDir = useRef<-1 | 0 | 1>(0);
  const stopAutoScroll = () => {
    if (autoScrollRaf.current != null) cancelAnimationFrame(autoScrollRaf.current);
    autoScrollRaf.current = null;
  };
  const autoScrollOver = (clientX: number) => {
    const el = stripRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const dir = edgeScrollDir(clientX, rect.left, rect.width);
    autoScrollDir.current = dir;
    if (dir === 0) {
      stopAutoScroll();
      return;
    }
    if (autoScrollRaf.current == null) {
      const step = () => {
        // Re-reads the refs each frame so the loop ends by itself if the board unmounts.
        const cur = stripRef.current;
        if (!cur) {
          autoScrollRaf.current = null;
          return;
        }
        cur.scrollLeft += 12 * autoScrollDir.current; // ≈ 720px/s at 60Hz (2× on 120Hz — fine for a desktop MES)
        autoScrollRaf.current = requestAnimationFrame(step);
      };
      autoScrollRaf.current = requestAnimationFrame(step);
    }
  };
  return { stripRef, autoScrollOver, stopAutoScroll };
}