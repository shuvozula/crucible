/** Per-status color shades within each category's family. Keys use snake_case to match backend ENUM statusKey values. */
export const STATUS_COLORS: Record<string, { text: string; bg: string }> = {
  // Part Design → blue family
  design_draft:             { text: '#93c5fd', bg: 'rgba(147,197,253,0.15)'  },
  design_under_review:      { text: '#60a5fa', bg: 'rgba(96,165,250,0.15)'  },
  released_as_prototype:    { text: '#4e98f4', bg: 'rgba(78,152,244,0.15)' },
  released_to_production:   { text: '#3b82f6', bg: 'rgba(59,130,246,0.15)' },
  obsolete_design:         { text: '#94a3b8', bg: 'rgba(148,163,184,0.15)'  },

  // Order and Serialization → amber family
  planned_scheduled:          { text: '#fde68a', bg: 'rgba(253,230,138,0.15)' },
  kitted_allocated:          { text: '#fbbf24', bg: 'rgba(251,191,36,0.15)' },
  serialized_for_pre_production: { text: '#d97706', bg: 'rgba(217,119,6,0.15)' },

  // Production → green family (with red/orange for exceptions)
  todo:                  { text: '#16a34a', bg: 'rgba(22,163,74,0.15)' },
  queued_for_production: { text: '#86efac', bg: 'rgba(134,239,172,0.15)' },
  work_in_progress:      { text: '#4ade80', bg: 'rgba(74,222,128,0.15)' },
  in_progress:           { text: '#4ade80', bg: 'rgba(74,222,128,0.15)' },
  non_conformance:      { text: '#f87171', bg: 'rgba(248,113,113,0.15)' },
  rework:              { text: '#fb923c', bg: 'rgba(251,146,60,0.15)' },
  quality_tests:        { text: '#a3e635', bg: 'rgba(163,230,53,0.15)' },
  completed:           { text: '#34d399', bg: 'rgba(52,211,153,0.15)' },
};
