import React from 'react';

/** Color pair (text + translucent bg), same shape as STATUS_COLORS / CATEGORY_MAP entries. */
export interface BubbleColor {
  text: string;
  bg: string;
}

const FALLBACK_COLOR: BubbleColor = { text: '#60a5fa', bg: 'rgba(59,130,246,0.15)' };

/**
 * Compact bubble showing a short label (backend-owned via `short`, or the
 * first word of `label`); the full text lives in the tooltip. Shared by the
 * genealogy tree-table and the Assets table Status/Category/Procurement
 * cells. `tip` overrides the tooltip (the genealogy Procurement cell shows
 * the vendor name).
 */
const LabelBubble: React.FC<{ label: string; short?: string; color?: BubbleColor; tip?: string }> = ({ label, short, color, tip }) => {
  const c = color ?? FALLBACK_COLOR;
  return (
    <span
      title={tip ?? label}
      className="inline-block max-w-full truncate rounded-full px-1.5 py-0.5 text-[11px] font-semibold"
      style={{ color: c.text, backgroundColor: c.bg }}
    >
      {short ?? label.split(' ')[0]}
    </span>
  );
};

export default LabelBubble;