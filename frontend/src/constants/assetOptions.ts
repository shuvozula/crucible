/** Dropdown options for asset category and status selects.
 *  Keys use PascalCase to match backend ENUM statusKey values.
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
  { key: 'DesignDraft', label: 'Design Draft' },
  { key: 'DesignUnderReview', label: 'Design Under Review' },
  { key: 'ReleasedAsPrototype', label: 'Released as Prototype' },
  { key: 'ReleasedToProduction', label: 'Released to Production' },
  { key: 'ObsoleteDesign', label: 'Obsolete Design' },
  // Order and Serialization
  { key: 'PlannedScheduled', label: 'Planned Scheduled' },
  { key: 'KittedAllocated', label: 'Kitted and Allocated' },
  { key: 'SerializedForPreProduction', label: 'Serialized for Pre-production' },
  // Production
  { key: 'QueuedForProduction', label: 'Queued for Production' },
  { key: 'WorkInProgress', label: 'Work in Progress' },
  { key: 'NonConformance', label: 'Non-conformance' },
  { key: 'Rework', label: 'Rework' },
  { key: 'QualityTests', label: 'Quality Tests' },
  { key: 'Completed', label: 'Completed' },
];

/// Filter statuses by category key (mirrors backend's statuses_for_category).
export function statusesForCategory(categoryKey: string): Array<{ key: string; label: string }> {
  if (!categoryKey) return ASSET_STATUSES;

  const categoryStatuses: Record<string, string[]> = {
    part_design: [
      'DesignDraft',
      'DesignUnderReview',
      'ReleasedAsPrototype',
      'ReleasedToProduction',
      'ObsoleteDesign',
    ],
    order_serialization: [
      'PlannedScheduled',
      'KittedAllocated',
      'SerializedForPreProduction',
    ],
    production: [
      'QueuedForProduction',
      'WorkInProgress',
      'NonConformance',
      'Rework',
      'QualityTests',
      'Completed',
    ],
  };

  const keys = categoryStatuses[categoryKey];
  if (!keys) return ASSET_STATUSES;

  return ASSET_STATUSES.filter(s => keys.includes(s.key));
}
