/** Per-status color shades within each category's family. Keys use PascalCase to match backend ENUM statusKey values. */
export const STATUS_COLORS: Record<string, { text: string; bg: string }> = {
  // Part Design → blue family
  DesignDraft:             { text: '#93c5fd', bg: 'rgba(147,197,253,0.15)'  },
  DesignUnderReview:      { text: '#60a5fa', bg: 'rgba(96,165,250,0.15)'  },
  ReleasedAsPrototype:    { text: '#4e98f4', bg: 'rgba(78,152,244,0.15)' },
  ReleasedToProduction:   { text: '#3b82f6', bg: 'rgba(59,130,246,0.15)' },
  ObsoleteDesign:         { text: '#94a3b8', bg: 'rgba(148,163,184,0.15)'  },

  // Order and Serialization → amber family
  PlannedScheduled:          { text: '#fde68a', bg: 'rgba(253,230,138,0.15)' },
  KittedAllocated:          { text: '#fbbf24', bg: 'rgba(251,191,36,0.15)' },
  SerializedForPreProduction: { text: '#d97706', bg: 'rgba(217,119,6,0.15)' },

  // Production → green family (with red/orange for exceptions)
  QueuedForProduction: { text: '#86efac', bg: 'rgba(134,239,172,0.15)' },
  WorkInProgress:      { text: '#4ade80', bg: 'rgba(74,222,128,0.15)' },
  NonConformance:      { text: '#f87171', bg: 'rgba(248,113,113,0.15)' },
  Rework:              { text: '#fb923c', bg: 'rgba(251,146,60,0.15)' },
  QualityTests:        { text: '#a3e635', bg: 'rgba(163,230,53,0.15)' },
  Completed:           { text: '#34d399', bg: 'rgba(52,211,153,0.15)' },
};
