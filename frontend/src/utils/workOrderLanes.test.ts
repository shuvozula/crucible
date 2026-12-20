import { describe, expect, it } from 'vitest';
import { buildWorkOrderLanes, WORK_ORDER_LANES, type WorkOrderRow } from './workOrderLanes';

const wo = (id: number, status: string): WorkOrderRow => ({
  id,
  work_order_number: `WO-${id}`,
  asset_id: 1,
  quantity: 1,
  priority: 'medium',
  status,
});

describe('buildWorkOrderLanes', () => {
  it('creates the six spec-ordered lanes, empty ones included', () => {
    const lanes = buildWorkOrderLanes([]);
    expect(lanes.map((l) => l.key)).toEqual([
      'todo',
      'in_progress',
      'non_conformance',
      'rework',
      'quality_tests',
      'completed',
    ]);
    expect(lanes.every((l) => l.orders.length === 0)).toBe(true);
  });

  it('buckets orders by status, preserving input order within a lane', () => {
    const lanes = buildWorkOrderLanes([
      wo(1, 'rework'),
      wo(2, 'in_progress'),
      wo(3, 'rework'),
      wo(4, 'completed'),
      wo(5, 'todo'),
    ]);
    expect(lanes[0]!.orders.map((o) => o.id)).toEqual([5]);
    expect(lanes[1]!.orders.map((o) => o.id)).toEqual([2]);
    expect(lanes[3]!.orders.map((o) => o.id)).toEqual([1, 3]);
    expect(lanes[5]!.orders.map((o) => o.id)).toEqual([4]);
  });

  it('buckles legacy and unknown statuses into a trailing Other lane', () => {
    const lanes = buildWorkOrderLanes([wo(1, 'pending'), wo(2, 'banana'), wo(3, 'in_progress')]);
    expect(lanes).toHaveLength(7);
    expect(lanes[6]!.key).toBe('other');
    expect(lanes[6]!.orders.map((o) => o.id)).toEqual([1, 2]);
  });

  it('omits the Other lane when every order has a known status', () => {
    const lanes = buildWorkOrderLanes(WORK_ORDER_LANES.map((l, i) => wo(i + 1, l.key)));
    expect(lanes).toHaveLength(6);
    expect(lanes.some((l) => l.key === 'other')).toBe(false);
  });
});