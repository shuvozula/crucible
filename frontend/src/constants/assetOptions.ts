/** Dropdown options for asset category and status selects.
 *  Keys use snake_case to match backend ENUM statusKey values.
 *  Mirrors the backend's list_categories and list_statuses to ensure
 *  the dropdowns always have options, even when the API is unavailable.
 */

export const ASSET_CATEGORIES: Array<{ key: string; label: string }> = [
  { key: 'part_design', label: 'Part Design' },
  { key: 'order_serialization', label: 'Order and Serialization' },
  { key: 'production', label: 'Production' },
];

export const ASSET_STATUSES: Array<{ key: string; label: string }> = [
  // Part Design
  { key: 'design_draft', label: 'Design Draft' },
  { key: 'design_under_review', label: 'Design Under Review' },
  { key: 'released_as_prototype', label: 'Released as Prototype' },
  { key: 'released_to_production', label: 'Released to Production' },
  { key: 'obsolete_design', label: 'Obsolete Design' },
  // Order and Serialization
  { key: 'planned_scheduled', label: 'Planned Scheduled' },
  { key: 'kitted_allocated', label: 'Kitted and Allocated' },
  { key: 'serialized_for_pre_production', label: 'Serialized for Pre-production' },
  // Production
  { key: 'queued_for_production', label: 'Queued for Production' },
  { key: 'work_in_progress', label: 'Work in Progress' },
  { key: 'non_conformance', label: 'Non-conformance' },
  { key: 'rework', label: 'Rework' },
  { key: 'quality_tests', label: 'Quality Tests' },
  { key: 'completed', label: 'Completed' },
];

/** Status keys grouped by category key (mirrors backend's statuses_by_category).
 *  A category with no entry (unknown or legacy key) falls back to all statuses. */
export const CATEGORY_STATUS_KEYS: Record<string, string[]> = {
  part_design: [
    'design_draft',
    'design_under_review',
    'released_as_prototype',
    'released_to_production',
    'obsolete_design',
  ],
  order_serialization: [
    'planned_scheduled',
    'kitted_allocated',
    'serialized_for_pre_production',
  ],
  production: [
    'queued_for_production',
    'work_in_progress',
    'non_conformance',
    'rework',
    'quality_tests',
    'completed',
  ],
};

/// Filter statuses by category key (mirrors backend's statuses_for_category).
export function statusesForCategory(categoryKey: string): Array<{ key: string; label: string }> {
  if (!categoryKey) return ASSET_STATUSES;

  const keys = CATEGORY_STATUS_KEYS[categoryKey];
  if (!keys) return ASSET_STATUSES;

  return ASSET_STATUSES.filter(s => keys.includes(s.key));
}

export const PROCUREMENT_TYPES: Array<{ key: string; label: string }> = [
  { key: 'buy', label: 'Buy (Off-the-shelf)' },
  { key: 'make', label: 'Make (In-house)' },
  { key: 'outsource', label: 'Outsource (Contract Manufacturer)' },
];

/** Bubble accents per procurement key — hues distinct from each other and
 *  from the status (blue/amber/green) and category palettes. */
export const PROCUREMENT_COLORS: Record<string, { text: string; bg: string }> = {
  buy: { text: '#f472b6', bg: 'rgba(244,114,182,0.15)' },
  make: { text: '#22d3ee', bg: 'rgba(34,211,238,0.15)' },
  outsource: { text: '#a78bfa', bg: 'rgba(167,139,250,0.15)' },
};
