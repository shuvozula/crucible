/** Dropdown options for asset category and status selects.
 *  Keys use snake_case to match backend ENUM statusKey values.
 *  Categories mirror the backend's list_categories; the status list is a
 *  deliberate subset (see ASSET_STATUSES) — dropdowns always have options,
 *  even when the API is unavailable.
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
  // Production — the asset lifecycle ends at the handoff: past the queue,
  // production is tracked by work orders (serial-numbered instances), so the
  // backend's legacy post-queue statuses are deliberately not offered here.
  { key: 'queued_for_production', label: 'Queued for Production' },
];

/** Status keys grouped by category key (frontend subset of the backend's
 *  statuses_by_category). A category with no entry (unknown or legacy key)
 *  falls back to all statuses. */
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
  production: ['queued_for_production'],
};

/// Filter statuses by category key (the frontend's statuses_for_category —
/// see ASSET_STATUSES for the trimmed vocabulary).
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
