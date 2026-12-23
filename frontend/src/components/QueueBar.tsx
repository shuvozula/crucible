import React from 'react';

/** Queue-occupancy bar — fill = queue/capacity %, exact numbers on hover.
 *  Shared: the WorkCenters list's Queue column and the map's room label. The
 *  room-label wrapper is pointer-events-none, so the bar opts back in for its
 *  tooltip. */
const QueueBar: React.FC<{ queue: number; capacity?: number | null }> = ({ queue, capacity }) => {
  const pct = capacity && capacity > 0 ? Math.min(100, Math.round((queue / capacity) * 100)) : 0;
  return (
    <span
      className="pointer-events-auto inline-block h-1.5 w-16 shrink-0 overflow-hidden rounded-full bg-[#3f3f46] align-middle"
      title={`${queue} of ${capacity ?? '—'}${capacity ? ` (${pct}%)` : ''}`}
    >
      <span className="block h-full rounded-full bg-violet-500" style={{ width: `${pct}%` }} />
    </span>
  );
};

export default QueueBar;