/**
 * Work-Orders production lanes — the board under the Make-asset cloud.
 *
 * Mirrors `swimlanes.ts`: the six spec-ordered production lanes are always
 * present (empty ones included — the JIRA look), plus a trailing "Other"
 * bucket for legacy pre-production statuses (pending/approved/cancelled) and
 * anything the wire doesn't recognize, present only when non-empty.
 */

/** One work order as the API's snake_case Model JSON delivers it. */
export interface WorkOrderRow {
  id: number;
  work_order_number: string;
  asset_id: number | null;
  quantity: number | string;
  priority: string;
  status: string;
  notes?: string | null;
  /** Naive-UTC wire strings — the work-order drawer's audit row; the lanes ignore them. */
  created_at?: string;
  updated_at?: string;
}

export interface WorkOrderLane {
  key: string;
  label: string;
  orders: WorkOrderRow[];
}

/** Spec order (2026-12-19): ToDo first, completed last. */
export const WORK_ORDER_LANES: { key: string; label: string }[] = [
  { key: 'todo', label: 'ToDo' },
  { key: 'in_progress', label: 'Work in Progress' },
  { key: 'non_conformance', label: 'Non-Conformance' },
  { key: 'rework', label: 'Rework' },
  { key: 'quality_tests', label: 'Quality Tests' },
  { key: 'completed', label: 'Completed' },
];

export function buildWorkOrderLanes(orders: WorkOrderRow[]): WorkOrderLane[] {
  const lanes: WorkOrderLane[] = WORK_ORDER_LANES.map((l) => ({ ...l, orders: [] }));
  const byKey = new Map(lanes.map((l) => [l.key, l]));
  const other: WorkOrderLane = { key: 'other', label: 'Other', orders: [] };

  for (const order of orders) {
    const lane = byKey.get(order.status) ?? other;
    lane.orders.push(order);
  }

  if (other.orders.length > 0) lanes.push(other);
  return lanes;
}