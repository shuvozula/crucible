/** Color-coded category labels for the Assets table. */
export const CATEGORY_MAP: Record<string, { text: string; bg: string; label: string }> = {
  part_design: { text: '#60a5fa', bg: 'rgba(59,130,246,0.15)', label: 'Part Design' },
  order_serialization: { text: '#fbbf24', bg: 'rgba(245,158,11,0.15)', label: 'Order and Serialization' },
  production: { text: '#34d399', bg: 'rgba(16,185,129,0.15)', label: 'Production' },
};

/** Equipment is a tag, not a category (fix 2026-12-18): shop equipment rides a
 *  lifecycle category plus this teal bubble wherever category bubbles render. */
export const EQUIPMENT_TAG = { text: '#2dd4bf', bg: 'rgba(45,212,191,0.15)', label: 'Equipment' };
