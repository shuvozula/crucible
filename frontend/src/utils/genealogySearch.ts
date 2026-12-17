/**
 * Genealogy search & filter DSL — pure logic (no React), consumed by
 * AssetGenealogyTree's page mode. Grammar:
 *
 *   expr := field op value ( "|" value )*
 *   op   := "=" | ">" | ">=" | "<" | "<="
 *
 * Field aliases are case-insensitive with spaces/underscores/camelCase
 * collapsed. `=` on enum fields matches a node's raw key, display label or
 * backend short label; `=` on name/code is a case-insensitive substring;
 * comparisons exist only on qty / onHand and require finite numbers.
 */

import type { AssetGenealogyNode, AssetNode } from './genealogy';
import { ASSET_CATEGORIES, ASSET_STATUSES, PROCUREMENT_TYPES } from '../constants/assetOptions';
import { BOM_LEVEL_LABELS } from '../constants/bomLevels';

export type GenealogyField =
  | 'name'
  | 'code'
  | 'procurement'
  | 'category'
  | 'status'
  | 'bomLevel'
  | 'qty'
  | 'onHand';

export type GenealogyChipOp = '=' | '>' | '>=' | '<' | '<=';

export interface GenealogyChip {
  field: GenealogyField;
  op: GenealogyChipOp;
  /** Values as typed; `|` splits an OR list. */
  values: string[];
}

export interface GenealogySuggestion {
  /** Text spliced into the box when the suggestion is accepted. */
  insert: string;
  /** Range of the current input the insert replaces. */
  replaceStart: number;
  replaceEnd: number;
}

/** Chip display labels — each also round-trips through FIELD_ALIASES. */
export const FIELD_LABELS: Record<GenealogyField, string> = {
  name: 'Name',
  code: 'Code',
  procurement: 'Procurement',
  category: 'Category',
  status: 'Status',
  bomLevel: 'BOM Level',
  qty: 'BOM Qty',
  onHand: 'On Hand',
};

/** Normalized (lowercase, separators dropped) alias → field. */
const FIELD_ALIASES: Record<string, GenealogyField> = {
  name: 'name',
  code: 'code',
  procurement: 'procurement',
  proc: 'procurement',
  category: 'category',
  cat: 'category',
  status: 'status',
  bomlevel: 'bomLevel',
  level: 'bomLevel',
  bom: 'bomLevel',
  qty: 'qty',
  quantity: 'qty',
  bomqty: 'qty',
  onhand: 'onHand',
  stock: 'onHand',
  inventory: 'onHand',
};

const norm = (s: string): string => s.toLowerCase().replace(/[^a-z0-9]+/g, '');

/** Parses `field op value (| value)*`. Anything else — bare text, unknown
 *  field, empty value, comparison on a non-numeric field or value — is null. */
export function parseGenealogyQuery(text: string): GenealogyChip | null {
  const t = text.trim();
  const opIdx = t.search(/[=><]/);
  if (!t || opIdx < 0) return null;
  const ch = t[opIdx];
  const op: GenealogyChipOp =
    ch === '=' ? '=' : t[opIdx + 1] === '=' ? (ch === '>' ? '>=' : '<=') : ch === '>' ? '>' : '<';
  const field = FIELD_ALIASES[norm(t.slice(0, opIdx))];
  if (!field) return null;
  // Comparisons exist only on the two numeric fields.
  if (op !== '=' && field !== 'qty' && field !== 'onHand') return null;
  const rest = t.slice(opIdx + (op.length === 2 ? 2 : 1)).trim();
  if (!rest) return null;
  const values = rest.split('|').map((v) => v.trim());
  if (values.some((v) => !v)) return null;
  if ((field === 'qty' || field === 'onHand') && !values.every((v) => Number.isFinite(Number(v)))) {
    return null;
  }
  return { field, op, values };
}

/** Round-trip for chip click-to-edit: chipToText → parseGenealogyQuery → equal chip. */
export const chipToText = (chip: GenealogyChip): string =>
  `${FIELD_LABELS[chip.field]} ${chip.op} ${chip.values.join(' | ')}`;

/** Bare box text → name chip. `|` splits an OR list (empty parts dropped), so
 *  pipe-bearing terms still round-trip through chipToText → parseGenealogyQuery. */
export function bareTextToChip(text: string): GenealogyChip | null {
  const values = text.split('|').map((v) => v.trim()).filter(Boolean);
  return values.length ? { field: 'name', op: '=', values } : null;
}

/** `&` joins expressions into one commit: each part parses like standalone box
 *  text (a DSL expression or bare name terms). Any unparseable part rejects the
 *  whole list, so a trailing `&` or a bad expression keeps the text and shows
 *  the inline error. `&` is reserved inside values, like `|`. */
export function parseExpressionList(text: string): GenealogyChip[] | null {
  const chips: GenealogyChip[] = [];
  for (const raw of text.split('&')) {
    const part = raw.trim();
    const chip = parseGenealogyQuery(part) ?? (!/[=<>]/.test(part) ? bareTextToChip(part) : null);
    if (!chip) return null;
    chips.push(chip);
  }
  return chips;
}

/** Chips survive page navigation as their chip texts (localStorage). Load
 *  re-parses through the same round-trip as click-to-edit, so stale or
 *  malformed entries drop silently instead of breaking the page. */
export const storeChips = (chips: GenealogyChip[]): string =>
  JSON.stringify(chips.map(chipToText));

export function readChips(raw: string | null): GenealogyChip[] {
  try {
    const parsed = JSON.parse(raw ?? '[]');
    if (!Array.isArray(parsed)) return [];
    return parsed.flatMap((t) => {
      const chip = typeof t === 'string' ? parseGenealogyQuery(t) : null;
      return chip ? [chip] : [];
    });
  } catch {
    return [];
  }
}

/** Typed value → canonical option (key + label) for enum fields; null otherwise. */
export function resolveEnumValue(
  field: GenealogyField,
  value: string,
): { key: string; label: string } | null {
  const v = norm(value);
  if (field === 'procurement') {
    return PROCUREMENT_TYPES.find((t) => norm(t.key) === v || norm(t.label) === v) ?? null;
  }
  if (field === 'category') {
    return ASSET_CATEGORIES.find((c) => norm(c.key) === v || norm(c.label) === v) ?? null;
  }
  if (field === 'status') {
    return ASSET_STATUSES.find((s) => norm(s.key) === v || norm(s.label) === v) ?? null;
  }
  if (field === 'bomLevel') {
    for (const [key, label] of Object.entries(BOM_LEVEL_LABELS)) {
      if (norm(key) === v || norm(label) === v) return { key, label };
    }
  }
  return null;
}

/** Enumerable values per enum field — the names `field =` completion offers. */
function enumOptions(field: GenealogyField): Array<{ key: string; label: string }> {
  switch (field) {
    case 'procurement':
      return PROCUREMENT_TYPES;
    case 'category':
      return ASSET_CATEGORIES;
    case 'status':
      return ASSET_STATUSES;
    case 'bomLevel':
      return Object.entries(BOM_LEVEL_LABELS).map(([key, label]) => ({ key, label }));
    default:
      return [];
  }
}

/** Autocomplete for the search box: field keys while a field token is typed,
 *  canonical enum values once `field =` is under way. Operates on the last
 *  `&`-separated segment — earlier expressions are finished; inserts stay bare
 *  (the DSL has no quoting) and offsets stay absolute for splicing. An exact
 *  alias wins outright, so `bom` never also offers the qty field; at most 10
 *  suggestions come back. */
export function suggestGenealogyQuery(text: string): GenealogySuggestion[] {
  const amp = text.lastIndexOf('&');
  let base = amp < 0 ? 0 : amp + 1;
  while (base < text.length && /\s/.test(text.charAt(base))) base++;
  const seg = text.slice(base);
  if (!seg.trim()) return [];
  const opIdx = seg.search(/[=><]/);
  if (opIdx < 0) {
    const prefix = norm(seg);
    if (!prefix) return [];
    const fields: GenealogyField[] = [];
    const exact = FIELD_ALIASES[prefix];
    if (exact) {
      fields.push(exact);
    } else {
      for (const [alias, field] of Object.entries(FIELD_ALIASES)) {
        if (alias.startsWith(prefix) && !fields.includes(field)) fields.push(field);
      }
    }
    return fields.slice(0, 10).map((field) => ({
      insert: FIELD_LABELS[field],
      replaceStart: base,
      replaceEnd: text.length,
    }));
  }
  // Values only complete after `=`: comparisons steer nowhere (enum fields
  // reject them, qty / onHand have no enumerable values).
  if (seg[opIdx] !== '=') return [];
  const field = FIELD_ALIASES[norm(seg.slice(0, opIdx))];
  if (!field) return [];
  const options = enumOptions(field);
  if (!options.length) return [];
  const afterEq = seg.slice(opIdx + 1);
  const pipe = afterEq.lastIndexOf('|');
  let start = opIdx + 1 + (pipe < 0 ? 0 : pipe + 1);
  while (start < seg.length && /\s/.test(seg.charAt(start))) start++;
  const typed = norm(seg.slice(start));
  return options
    .filter(
      (o) =>
        (!typed || norm(o.label).startsWith(typed) || norm(o.key).startsWith(typed)) &&
        norm(o.label) !== typed, // an already-canonical value closes the dropdown
    )
    .slice(0, 10)
    .map((o) => ({ insert: o.label, replaceStart: base + start, replaceEnd: text.length }));
}

/** Everything a typed value may legitimately name for this node: its raw key,
 *  display label and backend short, plus the canonical option label. */
function enumAliases(node: AssetNode, field: GenealogyField): string[] {
  switch (field) {
    case 'procurement': {
      const k = node.procurementType;
      if (!k) return [];
      return [k, PROCUREMENT_TYPES.find((t) => t.key === k)?.label ?? k];
    }
    case 'category': {
      const k = node.category;
      if (!k) return [];
      return [k, node.categoryShort ?? '', ASSET_CATEGORIES.find((c) => c.key === k)?.label ?? ''];
    }
    case 'status': {
      const k = node.status;
      if (!k) return [];
      return [
        k,
        node.statusLabel ?? '',
        node.statusShort ?? '',
        ASSET_STATUSES.find((s) => s.key === k)?.label ?? '',
      ];
    }
    case 'bomLevel': {
      const k = node.bomLevel;
      if (!k) return [];
      return [k, BOM_LEVEL_LABELS[k] ?? k];
    }
    default:
      return [];
  }
}

const compare = (actual: number, op: GenealogyChipOp, want: number): boolean =>
  op === '>'
    ? actual > want
    : op === '>='
      ? actual >= want
      : op === '<'
        ? actual < want
        : op === '<='
          ? actual <= want
          : actual === want;

function chipMatches(chip: GenealogyChip, node: AssetNode, stock: Map<number, number>): boolean {
  switch (chip.field) {
    case 'name':
      return chip.values.some((v) => node.name.toLowerCase().includes(v.toLowerCase()));
    case 'code':
      return chip.values.some((v) => node.code.toLowerCase().includes(v.toLowerCase()));
    case 'qty':
      // Roots carry no edge quantity — a qty comparison can never match them.
      return (
        node.quantity != null &&
        chip.values.some((v) => compare(node.quantity as number, chip.op, Number(v)))
      );
    case 'onHand':
      // No inventory row reads as 0 — same convention as the On Hand column.
      return chip.values.some((v) => compare(stock.get(node.id) ?? 0, chip.op, Number(v)));
    default: {
      const aliases = enumAliases(node, chip.field).map(norm).filter(Boolean);
      return chip.values.some((v) => aliases.includes(norm(v)));
    }
  }
}

/** Builds the combined predicate: every committed chip ANDed with the live
 *  box — DSL text (with `&` joins) parses into more chips, bare text is a
 *  name substring. */
export function buildFilterPredicate(
  chips: GenealogyChip[],
  liveQuery: string,
  stock: Map<number, number>,
): (node: AssetNode) => boolean {
  const live = parseExpressionList(liveQuery);
  const all = live ? [...chips, ...live] : chips;
  const bare = live || !liveQuery.trim() ? '' : liveQuery.trim().toLowerCase();
  return (node) =>
    all.every((c) => chipMatches(c, node, stock)) &&
    (bare === '' || node.name.toLowerCase().includes(bare));
}

const countNodes = (n: AssetGenealogyNode): number =>
  1 + n.children.reduce((sum, c) => sum + countNodes(c), 0);

const cloudNode = (uid: string, count: number): AssetGenealogyNode => ({
  kind: 'cloud',
  uid,
  count,
  children: [],
});

/**
 * Context-preserving filter: a node survives when it matches or has a matching
 * descendant. Survivors keep their matching child chains; every match-free
 * child branch collapses to one cloud counting the hidden nodes. Roots always
 * render — a root with no match anywhere becomes root + one whole-subtree cloud.
 */
export function filterGenealogy(
  forest: AssetGenealogyNode[],
  pred: (node: AssetNode) => boolean,
): AssetGenealogyNode[] {
  const walk = (node: AssetGenealogyNode): AssetGenealogyNode | null => {
    let kept = node.kind === 'asset' && pred(node);
    const children: AssetGenealogyNode[] = [];
    for (const child of node.children) {
      const keptChild = walk(child);
      if (keptChild) {
        children.push(keptChild);
        kept = true;
      } else {
        children.push(cloudNode(`${child.uid}#hidden`, countNodes(child)));
      }
    }
    return kept ? { ...node, children } : null;
  };
  return forest.map((root) => {
    const kept = walk(root);
    if (kept) return kept;
    // Roots always render; a whole-subtree cloud counts hidden descendants
    // only (the root row itself stays visible). An isolated root hides nothing.
    const hidden = countNodes(root) - 1;
    return { ...root, children: hidden > 0 ? [cloudNode(`${root.uid}#hidden`, hidden)] : [] };
  });
}