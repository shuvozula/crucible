import { describe, expect, it } from 'vitest';
import {
  centersForWorkOrder,
  deliverTo,
  groupStepsByCenter,
  nestChildSteps,
  resolveStepTools,
  stepLabel,
  toolDestination,
  workOrdersQueuedAtCenter,
  workOrdersQueuedAtStation,
  UNASSIGNED_CENTER,
  type RoutingStep,
} from './workInstructionRouting';

const step = (id: number, over: Partial<RoutingStep> = {}): RoutingStep => ({
  id,
  work_instruction_id: 9103,
  step_number: id,
  sub_number: 0,
  description: `Step ${id}`,
  work_center_id: 1,
  work_center_name: 'Machining',
  ...over,
});

const MACH = { work_center_id: 1, work_center_name: 'Machining' };
const TEST = { work_center_id: 5, work_center_name: 'Test & QA' };
const UNROUTED = { work_center_id: null, work_center_name: null };
const order = (id: number, status: string) => ({ id, status });

describe('stepLabel', () => {
  it('labels a parent by its step number and a child by step.sub', () => {
    expect(stepLabel(step(1))).toBe('1');
    expect(stepLabel(step(2, { step_number: 1, sub_number: 2 }))).toBe('1.2');
  });
});

describe('resolveStepTools', () => {
  const registry = [
    { id: 11, asset_name: 'Torque Wrench', work_center_id: 1 },
    { id: 12, asset_name: 'Torque Wrench', work_center_id: 5 },
    { id: 13, asset_name: 'Caliper', work_center_id: null },
  ];
  it('bubbles the instance that sits in the step\'s center', () => {
    expect(resolveStepTools('Torque Wrench', 1, registry)).toEqual([
      { id: 11, name: 'Torque Wrench', destination: '/work-centers/1?tool=11' },
    ]);
  });
  it('shows no entry when no instance of the phrase sits in the step\'s center', () => {
    expect(resolveStepTools('Caliper', 1, registry)).toEqual([]);
    expect(resolveStepTools('Marking Pen', 1, registry)).toEqual([]);
  });
  it('resolves nothing for an unrouted step or empty text', () => {
    expect(resolveStepTools('Torque Wrench', null, registry)).toEqual([]);
    expect(resolveStepTools('', 1, registry)).toEqual([]);
    expect(resolveStepTools(undefined, 1, registry)).toEqual([]);
  });
  it('dedupes repeated phrases and trims whitespace', () => {
    expect(resolveStepTools(' Torque Wrench, Torque Wrench , Caliper', 1, registry).map((b) => b.id)).toEqual([11]);
  });
});

describe('nestChildSteps', () => {
  it('attaches children under their parent, keeping run order', () => {
    const roots = nestChildSteps([
      step(1, { step_number: 1 }),
      step(2, { step_number: 1, sub_number: 1, parent_step_id: 1 }),
      step(3, { step_number: 1, sub_number: 2, parent_step_id: 1 }),
      step(4, { step_number: 2 }),
    ]);
    expect(roots.map((r) => r.id)).toEqual([1, 4]);
    expect(roots[0]!.children.map((c) => c.id)).toEqual([2, 3]);
  });

  it('nests a child listed before its parent', () => {
    const roots = nestChildSteps([
      step(2, { step_number: 1, sub_number: 1, parent_step_id: 1 }),
      step(1, { step_number: 1 }),
    ]);
    expect(roots.map((r) => r.id)).toEqual([1]);
    expect(roots[0]!.children.map((c) => c.id)).toEqual([2]);
  });

  it('keeps an orphan top-level instead of dropping it', () => {
    const roots = nestChildSteps([step(1, { parent_step_id: 99 }), step(2, { parent_step_id: 2 })]);
    expect(roots.map((r) => r.id)).toEqual([1, 2]);
  });
});

describe('groupStepsByCenter', () => {
  it('groups in first-appearance order with unassigned last', () => {
    const groups = groupStepsByCenter(
      nestChildSteps([
        step(1, MACH),
        step(2, UNROUTED),
        step(3, TEST),
        step(4, MACH),
      ]),
    );
    expect(groups.map((g) => g.centerName)).toEqual(['Machining', 'Test & QA', UNASSIGNED_CENTER]);
    expect(groups[0]!.steps.map((s) => s.id)).toEqual([1, 4]);
    expect(groups[2]!.steps.map((s) => s.id)).toEqual([2]);
  });

  it('returns nothing for an instruction with no steps', () => {
    expect(groupStepsByCenter(nestChildSteps([]))).toEqual([]);
  });
});

describe('deliverTo', () => {
  const steps = [step(1, MACH), step(2, TEST), step(3, TEST)];

  it('hands off to the next top-level step in another center', () => {
    expect(deliverTo(steps, 1)?.id).toBe(2);
  });

  it('is null when no later step sits in another center', () => {
    expect(deliverTo(steps, 2)).toBeNull();
    expect(deliverTo(steps, 3)).toBeNull();
  });

  it('skips child steps when looking for the handoff', () => {
    // The only other-center step is a child of step 1, so there is no handoff.
    const withChild = [step(1, MACH), step(2, { sub_number: 1, parent_step_id: 1, ...TEST }), step(3, MACH)];
    expect(deliverTo(withChild, 1)).toBeNull();
  });

  it('is null for an unrouted step', () => {
    expect(deliverTo([step(1, UNROUTED), step(2, TEST)], 1)).toBeNull();
  });

  it('is null for an unknown step id', () => {
    expect(deliverTo(steps, 99)).toBeNull();
  });
});

describe('centersForWorkOrder', () => {
  it('lists distinct centers in first-appearance order', () => {
    expect(
      centersForWorkOrder([step(1, TEST), step(2, MACH), step(3, TEST), step(4, UNROUTED)]),
    ).toEqual([
      { id: 5, name: 'Test & QA' },
      { id: 1, name: 'Machining' },
    ]);
  });

  it('is empty when nothing is routed', () => {
    expect(centersForWorkOrder([step(1, UNROUTED)])).toEqual([]);
  });
});

describe('workOrdersQueuedAtCenter', () => {
  it('lists distinct work orders once each, in route order', () => {
    const steps = [
      step(1, { ...MACH, work_order_id: 20, work_order_number: 'WO-002' }),
      step(2, { ...TEST, work_order_id: 10, work_order_number: 'WO-001', instruction_title: 'Engine build' }),
      step(3, { ...MACH, work_order_id: 10 }),
      step(4, { ...MACH, work_order_id: 20 }),
    ];
    const queued = workOrdersQueuedAtCenter(steps, [order(10, 'todo'), order(20, 'approved')], 1);
    // WO-002's first Machining step (1) precedes WO-001's (3); WO-001's Test
    // step (2) is center 5, so it never queues here.
    expect(queued.map((q) => q.id)).toEqual([20, 10]);
    expect(queued[0]).toEqual({ id: 20, work_order_number: 'WO-002', instruction_title: null });
    expect(queued[1]!.work_order_number).toBeNull();
  });

  it('drops completed and cancelled orders, even mid-route', () => {
    const steps = [
      step(1, { ...MACH, work_order_id: 20 }),
      step(2, { ...MACH, work_order_id: 10 }),
      step(3, { ...MACH, work_order_id: 30 }),
    ];
    const orders = [order(10, 'completed'), order(20, 'in_progress'), order(30, 'cancelled')];
    expect(workOrdersQueuedAtCenter(steps, orders, 1).map((q) => q.id)).toEqual([20]);
  });

  it('is empty for a center nothing routes through', () => {
    expect(workOrdersQueuedAtCenter([step(1, TEST)], [order(10, 'todo')], 1)).toEqual([]);
  });

  it('ignores steps without a work order', () => {
    expect(workOrdersQueuedAtCenter([step(1, MACH)], [order(10, 'todo')], 1)).toEqual([]);
  });
});

describe('workOrdersQueuedAtStation', () => {
  const pin = { work_station_id: 7, work_center_id: 1, work_center_name: 'Machining' };

  it('matches only steps pinned to that bench', () => {
    const steps = [
      step(1, { ...pin, work_order_id: 20, work_order_number: 'WO-002' }),
      step(2, { ...MACH, work_order_id: 10 }),
      step(3, { ...pin, work_station_id: 8, work_order_id: 30 }),
    ];
    const queued = workOrdersQueuedAtStation(steps, [order(10, 'todo'), order(20, 'todo'), order(30, 'todo')], 7);
    expect(queued.map((q) => q.id)).toEqual([20]);
  });

  it('orders the bucket by the earliest pinned step at the station', () => {
    const steps = [
      step(1, { ...pin, step_number: 3, work_order_id: 20 }),
      step(2, { ...pin, step_number: 1, work_order_id: 10 }),
      step(3, { ...pin, step_number: 2, sub_number: 1, work_order_id: 30 }),
    ];
    // Shuffled input rows; the queue still reads 10 (step 1), 30 (2.1), 20 (3).
    const queued = workOrdersQueuedAtStation(steps, [order(10, 'todo'), order(20, 'todo'), order(30, 'todo')], 7);
    expect(queued.map((q) => q.id)).toEqual([10, 30, 20]);
  });

  it('is empty when the station has no pinned steps', () => {
    expect(workOrdersQueuedAtStation([step(1, MACH)], [order(10, 'todo')], 7)).toEqual([]);
  });
});

describe('toolDestination', () => {
  it('lands a placed tool on its center cabinet with the tool selected', () => {
    expect(toolDestination({ id: 42, work_center_id: 5 })).toBe('/work-centers/5?tool=42');
  });

  it('falls back to the registry record when unassigned', () => {
    expect(toolDestination({ id: 42, work_center_id: null })).toBe('/tools/42');
    expect(toolDestination({ id: 7 })).toBe('/tools/7');
  });
});