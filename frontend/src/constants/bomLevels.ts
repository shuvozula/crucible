import type { BubbleColor } from '../components/LabelBubble';

// BOM-level metadata keyed by the serde variant name the API wire carries —
// serde serialises BOMLevel's unit variants by variant name, not by the
// snake_case `string_value` the database uses.

/** Display labels — dropdowns, bubbles, read-only rows. */
export const BOM_LEVEL_LABELS: Record<string, string> = {
  FinalProduct: 'Final Product',
  SubAssembly: 'Sub-Assembly',
  Part: 'Part',
};

// The write path parses bom_level with FromStr, which expects the DB spelling.
// A miss is swallowed and falls back to the column default, so posting the
// variant name would store 'part' whatever the user picked.
export const BOM_LEVEL_DB: Record<string, string> = {
  FinalProduct: 'final_product',
  SubAssembly: 'sub_assembly',
  Part: 'part',
};

// Bubble accents per BOM level — hues distinct from each other and from the
// status/category palettes; the top level carries the app's violet accent.
export const BOM_LEVEL_COLORS: Record<string, BubbleColor> = {
  FinalProduct: { text: '#a78bfa', bg: 'rgba(167,139,250,0.15)' },
  SubAssembly: { text: '#38bdf8', bg: 'rgba(56,189,248,0.15)' },
  Part: { text: '#94a3b8', bg: 'rgba(148,163,184,0.15)' },
};