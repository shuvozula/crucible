import { ASSET_CATEGORIES, CATEGORY_STATUS_KEYS, statusesForCategory } from '../constants/assetOptions';
import type { AssetRow } from './genealogy';

/** A card on the swimlane board — one asset, display fields already resolved. */
export interface SwimLaneCard {
  id: number;
  code: string;
  name: string;
  cost: number | string | null;
  /** Shop-equipment tag (fix 2026-12-18): rides a lifecycle category like any asset. */
  isEquipment?: boolean;
  /** Bridge-lane card mirrored from the next category: it belongs there, so it is not draggable in this tab. */
  crossCategory?: boolean;
}

export interface SwimLane {
  key: string;
  label: string;
  cards: SwimLaneCard[];
  /** Set when this lane bridges into the next category (its first status) — the board tints it with that category's colors. */
  bridgeOf?: string;
}

/** Loose board row: the list endpoint's shape plus the by-id camel/snake extras. */
export type BoardRow = AssetRow & { asset_code?: string; unitCost?: number | string | null };

/** 'Part Design' / 'part-design' / 'part design' → 'part_design' (same normalization as the list's Category cell). */
export const categoryKeyOf = (raw: unknown): string =>
  String(raw ?? '')
    .toLowerCase()
    .replace(/[\s_-]+/g, '_');

/** Search semantics mirror the list's server-side search: asset code or name, case-insensitive substring. */
export const rowMatches = (row: BoardRow, query: string): boolean => {
  const q = query.trim().toLowerCase();
  if (!q) return true;
  return (
    (row.assetCode ?? row.asset_code ?? '').toLowerCase().includes(q) ||
    (row.name ?? '').toLowerCase().includes(q)
  );
};

/** Drag auto-scroll direction (amendment 5): -1 in the left 20%, +1 in the right 20% of a strip spanning [left, left + width), 0 between them. */
export const edgeScrollDir = (x: number, left: number, width: number): -1 | 0 | 1 => {
  if (x <= left + width * 0.2) return -1;
  if (x >= left + width * 0.8) return 1;
  return 0;
};

/**
 * Group assets into one lane per status of `categoryKey`, in status order —
 * empty lanes included (the JIRA look). After the own lanes, one bridge lane:
 * the next category's first status (tagged `bridgeOf`), so in-flight work
 * shows where it goes next. The bridge lane also mirrors the next category's
 * rows already sitting at that first status, so a handed-off card stays at the
 * end of this tab until it moves on there. Rows whose `statusKey` is missing
 * or outside the category's set buckle into a trailing "Other" lane, present
 * only when non-empty.
 */
export function buildSwimlanes(assets: BoardRow[], categoryKey: string): SwimLane[] {
  const lanes: SwimLane[] = statusesForCategory(categoryKey).map((s) => ({
    key: s.key,
    label: s.label,
    cards: [],
  }));
  // Bridge into the next category that defines statuses (the last one, or an
  // unknown key with no entry — e.g. a legacy equipment-category row — gets none).
  const idx = ASSET_CATEGORIES.findIndex((c) => c.key === categoryKey);
  const next = idx >= 0 ? ASSET_CATEGORIES.slice(idx + 1).find((c) => CATEGORY_STATUS_KEYS[c.key]) : undefined;
  let bridge: SwimLane | undefined;
  if (next) {
    const nextFirst = statusesForCategory(next.key)[0];
    if (nextFirst && !lanes.some((l) => l.key === nextFirst.key)) {
      bridge = { key: nextFirst.key, label: nextFirst.label, cards: [], bridgeOf: next.key };
      lanes.push(bridge);
    }
  }
  const byKey = new Map(lanes.map((l) => [l.key, l]));
  const other: SwimLane = { key: 'other', label: 'Other', cards: [] };

  const toCard = (asset: BoardRow): SwimLaneCard => ({
    id: asset.id,
    code: asset.assetCode ?? asset.asset_code ?? `#${asset.id}`,
    name: asset.name ?? '',
    cost: asset.rolledUpCost ?? asset.unitCost ?? null,
    isEquipment: asset.isEquipment === true,
  });

  for (const asset of assets) {
    const cat = categoryKeyOf(asset.category);
    if (cat === categoryKey) {
      const lane = byKey.get(asset.statusKey ?? '') ?? other;
      lane.cards.push(toCard(asset));
    } else if (bridge && cat === bridge.bridgeOf && asset.statusKey === bridge.key) {
      // Mirror of the next category's first lane: the card keeps its new
      // category, so this is what keeps it visible at the end of this tab.
      bridge.cards.push({ ...toCard(asset), crossCategory: true });
    }
  }

  if (other.cards.length > 0) lanes.push(other);
  return lanes;
}