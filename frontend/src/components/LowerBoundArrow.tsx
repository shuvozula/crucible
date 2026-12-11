import React from 'react';

/**
 * Lower-bound marker for costs: the Emoji One "green circle, arrow up" icon
 * (Emoji One contributors, CC BY-SA 4.0, via Wikimedia Commons) — unpriced
 * items sit below the figure, so the real cost can only grow. The source SVG
 * cuts the arrow as a transparent hole; it is filled white here so the marker
 * reads the same on dark panels as on the icon's light-background rendering.
 * Inlined (no hotlink) so the bundle has no runtime dependency on Commons.
 * `small` drops the circle for text-xs cells, where the filled disc turns to
 * mush — the arrow renders bare, in the icon's green, on a transparent ground.
 */
const LowerBoundArrow: React.FC<{ small?: boolean }> = ({ small }) => (
  <svg
    viewBox={small ? '14 13 36 38' : '0 0 64 64'}
    className="inline-block w-[1em] h-[1em] align-middle mr-0.5"
    role="img"
    aria-label="Lower bound — unpriced items below; the cost can only grow"
  >
    <title>Lower bound — unpriced items below; the cost can only grow</title>
    {!small && <path d="M32,2C15.432,2,2,15.432,2,32s13.432,30,30,30s30-13.432,30-30S48.568,2,32,2z" fill="#43a047" />}
    <path d="M37.143,30.305V49H26.857V30.305H16L32,15l16,15.305H37.143z" fill={small ? '#43a047' : '#fff'} />
  </svg>
);

export default LowerBoundArrow;