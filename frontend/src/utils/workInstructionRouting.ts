/**
 * Step-routing derivations — spec
 * `docs/specs/2026-12-20-work-instruction-step-routing-design.md`.
 *
 * Pure functions over the rows from `GET /api/work-instruction-steps`. The
 * backend already enriches each row with its work center, instruction and work
 * order, so nothing here needs a second fetch to resolve a name.
 */

/** One routing row: a `work_instruction_steps` row plus its enriched labels. */
export interface RoutingStep {
  id: number;
  work_instruction_id: number;
  instruction_title?: string | null;
  work_order_id?: number | null;
  work_order_number?: string | null;
  step_number: number;
  /** 0 for the step itself, 1+ for its children. */
  sub_number: number;
  parent_step_id?: number | null;
  description?: string | null;
  required_tools?: string | null;
  safety_precautions?: string | null;
  quality_checkpoints?: string | null;
  /** decimal(20,10) — arrives as a JSON number or string. */
  estimated_time?: number | string | null;
  work_center_id?: number | null;
  work_center_code?: string | null;
  work_center_name?: string | null;
  work_station_id?: number | null;
  work_station_code?: string | null;
  work_station_name?: string | null;
}

/** A top-level step with its children attached. */
export interface StepNode extends RoutingStep {
  children: StepNode[];
}

/** The steps of one work center, in run order. */
export interface CenterGroup {
  centerId: number | null;
  centerName: string;
  steps: StepNode[];
}

export const UNASSIGNED_CENTER = 'Unassigned';

/** `1` for a parent step, `1.1` for its first child. */
export function stepLabel(step: { step_number: number; sub_number: number }): string {
  return step.sub_number > 0 ? `${step.step_number}.${step.sub_number}` : `${step.step_number}`;
}

/**
 * Attaches child steps to their parents. Rows arrive flat in run order; the
 * parent map is built first, so a child listed before its parent still nests.
 * An orphan (parent id missing, or pointing at itself) stays top-level rather
 * than disappearing.
 */
export function nestChildSteps(steps: RoutingStep[]): StepNode[] {
  const nodes = new Map<number, StepNode>();
  for (const s of steps) nodes.set(s.id, { ...s, children: [] });

  const roots: StepNode[] = [];
  for (const s of steps) {
    const node = nodes.get(s.id)!;
    const parent = s.parent_step_id != null ? nodes.get(s.parent_step_id) : undefined;
    if (parent && parent !== node) parent.children.push(node);
    else roots.push(node);
  }
  return roots;
}

/**
 * Groups top-level steps by work center, in first-appearance order, with
 * unassigned steps last. Nesting happens first, so children always travel
 * with their parent even if they were tagged to a different center.
 */
export function groupStepsByCenter(nodes: StepNode[]): CenterGroup[] {
  const groups: CenterGroup[] = [];
  const byId = new Map<number | null, CenterGroup>();

  for (const node of nodes) {
    const id = node.work_center_id ?? null;
    let group = byId.get(id);
    if (!group) {
      group = { centerId: id, centerName: node.work_center_name ?? UNASSIGNED_CENTER, steps: [] };
      byId.set(id, group);
      groups.push(group);
    }
    group.steps.push(node);
  }

  const routed = groups.filter((g) => g.centerId !== null);
  return [...routed, ...groups.filter((g) => g.centerId === null)];
}

/**
 * The step this one hands off to: the next **top-level** step in a different
 * work center. Derived from order and tags, never stored, so reordering a step
 * can't leave a stale pointer.
 *
 * `null` when the step is unrouted, the next step shares its center, or no
 * step follows in another center.
 */
export function deliverTo(steps: RoutingStep[], fromStepId: number): RoutingStep | null {
  const index = steps.findIndex((s) => s.id === fromStepId);
  if (index < 0) return null;
  const from = steps[index]!;
  if (from.work_center_id == null) return null;

  return (
    steps
      .slice(index + 1)
      .find(
        (s) =>
          s.parent_step_id == null &&
          s.work_center_id != null &&
          s.work_center_id !== from.work_center_id,
      ) ?? null
  );
}

/**
 * Distinct work centers a set of steps touches, in first-appearance order.
 * Used for the work-order cards: `work_orders.work_center_id` stays the
 * *owning* center, these are derived and additive.
 */
export function centersForWorkOrder(steps: RoutingStep[]): { id: number; name: string }[] {
  const seen = new Map<number, string>();
  for (const s of steps) {
    if (s.work_center_id != null && s.work_center_name) {
      seen.set(s.work_center_id, s.work_center_name);
    }
  }
  return [...seen].map(([id, name]) => ({ id, name }));
}

/** The slice of a work-order row the queue derivation reads: id + lifecycle. */
export interface QueueOrder {
  id: number;
  status?: string | null;
}

/** One queued work order — the bucket bubble's label and tooltip source. */
export interface QueuedWorkOrder {
  id: number;
  work_order_number?: string | null;
  instruction_title?: string | null;
}

/** Done and dusted: never queued. */
const CLOSED_STATUSES = new Set(['completed', 'cancelled']);

/** Route order: (step_number, sub_number, id). Rows arrive in this order from
 *  the API, but the queues re-sort so shuffled inputs can't scramble them. */
function stepOrder(a: RoutingStep, b: RoutingStep): number {
  return a.step_number - b.step_number || a.sub_number - b.sub_number || a.id - b.id;
}

/**
 * The distinct work orders queued at whatever the steps match: each order
 * appears once, at its earliest step at the key, in route order. Derived,
 * never stored — `work_orders` has no queue column, and nothing moves a WO
 * through a queue until step completion exists (spec 2026-12-20 station-
 * queues). Consequence: every *unfinished* WO whose route touches the key
 * shows here — route order, not progress position.
 */
function queuedWorkOrders(
  steps: RoutingStep[],
  orders: QueueOrder[],
  matches: (s: RoutingStep) => boolean,
): QueuedWorkOrder[] {
  const statusById = new Map(orders.map((o) => [o.id, o.status ?? null]));
  const earliest = new Map<number, RoutingStep>();
  for (const s of steps) {
    if (s.work_order_id == null || !matches(s)) continue;
    if (CLOSED_STATUSES.has(statusById.get(s.work_order_id) ?? '')) continue;
    const cur = earliest.get(s.work_order_id);
    if (!cur || stepOrder(s, cur) < 0) earliest.set(s.work_order_id, s);
  }
  return [...earliest.entries()]
    .sort(([, a], [, b]) => stepOrder(a, b))
    .map(([id, s]) => ({
      id,
      work_order_number: s.work_order_number ?? null,
      instruction_title: s.instruction_title ?? null,
    }));
}

/** Work orders queued at a center: its route touches the center. */
export function workOrdersQueuedAtCenter(
  steps: RoutingStep[],
  orders: QueueOrder[],
  centerId: number,
): QueuedWorkOrder[] {
  return queuedWorkOrders(steps, orders, (s) => s.work_center_id === centerId);
}

/** Work orders queued at a station: a step pinned to that bench. */
export function workOrdersQueuedAtStation(
  steps: RoutingStep[],
  orders: QueueOrder[],
  stationId: number,
): QueuedWorkOrder[] {
  return queuedWorkOrders(steps, orders, (s) => s.work_station_id === stationId);
}

/**
 * Where a tool bubble lands: a placed tool opens its work center with the
 * cabinet panel already showing that tool (`?tool=` deep link); an unassigned
 * one opens its registry record.
 */
export function toolDestination(tool: { id: number; work_center_id?: number | null }): string {
  return tool.work_center_id != null
    ? `/work-centers/${tool.work_center_id}?tool=${tool.id}`
    : `/tools/${tool.id}`;
}

/** One tool bubble resolved for a step: the instance, its type name, where it links. */
export interface ToolBubble {
  id: number;
  name: string;
  destination: string;
}

/**
 * Resolves a step's required-tool phrases against the registry: a phrase
 * becomes a bubble only when an instance's tool type (asset) name matches it
 * exactly AND the instance sits in the step's work center. No match → **no
 * entry** — a tool absent from the step's center must be assigned explicitly,
 * never defaulted (spec 2026-12-20 round 3c). An unrouted step has no center,
 * so it resolves to nothing.
 */
export function resolveStepTools(
  requiredTools: string | null | undefined,
  centerId: number | null | undefined,
  tools: { id: number; asset_name: string; work_center_id?: number | null }[],
): ToolBubble[] {
  if (centerId == null || !requiredTools) return [];
  const bubbles: ToolBubble[] = [];
  const seen = new Set<string>();
  for (const phrase of requiredTools.split(',').map((p) => p.trim()).filter(Boolean)) {
    if (seen.has(phrase)) continue;
    seen.add(phrase);
    const hit = tools.find((t) => t.asset_name === phrase && t.work_center_id === centerId);
    if (hit) bubbles.push({ id: hit.id, name: hit.asset_name, destination: toolDestination(hit) });
  }
  return bubbles;
}