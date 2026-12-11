import React from 'react';

interface TooltipProps {
  /** The hover/focus target. Decorative — the panel's link is the action. */
  children: React.ReactNode;
  /** Shown on hover or keyboard focus. Keep it one line: the bubble is anchored
   *  to the trigger's upper-right and the scrolling <main> is what clips it. */
  content: React.ReactNode;
}

/**
 * CSS-only hover/focus tooltip for table cells and inline markers.
 *
 * The panel is a child of the same wrapper as the trigger, so moving the pointer
 * from trigger into panel keeps :hover true and the panel's link stays clickable.
 * The group is named (`group/tip`) because DataPage's rows already carry a bare
 * `group` class for their hover-revealed actions — an unnamed group would light
 * the tooltip up on any row hover.
 *
 * Hidden with opacity rather than visibility: the triggers are hover-only markers,
 * so nothing else in the group is focusable, and keeping the panel's link in the
 * tab order is what lets Tab reveal it. A tap focuses the trigger too, which is
 * how touch reaches the link without hover.
 *
 * Anchored to the trigger's upper-right (`top-1/2` + `-translate-y-full` puts the
 * bubble's bottom edge on the trigger's mid-line, to its right). Only the top half
 * rises above the trigger, which is what keeps it inside the scrolling `<main>`:
 * the table's own `<thead>` gives the first row ~36px of headroom, and every later
 * row has the row above it. DataPage's table wrapper deliberately carries no
 * overflow — it would kill the sticky header — so `<main>` is the clipper now, and
 * the bubble's z-50 still paints over the header's z-10.
 */
const Tooltip: React.FC<TooltipProps> = ({ children, content }) => (
  <span className="relative inline-flex group/tip">
    {children}
    <span className="pointer-events-none absolute left-full top-1/2 z-50 -translate-y-full opacity-0 max-w-[320px] truncate
      group-hover/tip:pointer-events-auto group-hover/tip:opacity-100
      group-focus-within/tip:pointer-events-auto group-focus-within/tip:opacity-100
      rounded-md border border-[#3f3f46] bg-[#27272a] px-3 py-2 text-sm text-[#e4e4e7] shadow-lg">
      {content}
    </span>
  </span>
);

export default Tooltip;