import { describe, expect, it } from 'vitest';
import { isMissingValue, sortRows } from './sort';

const row = (name?: string | number | null) => ({ name });
const names = (rows: Array<{ name?: unknown }>) => rows.map((r) => r.name);

describe('sortRows', () => {
  it('sorts strings case-insensitively', () => {
    const rows = [row('banana'), row('Apple'), row('cherry')];
    expect(names(sortRows(rows, (r) => r.name, 'asc'))).toEqual(['Apple', 'banana', 'cherry']);
  });

  it('sorts numbers numerically, not lexically', () => {
    const rows = [row(10), row(9), row(100)];
    expect(names(sortRows(rows, (r) => r.name, 'asc'))).toEqual([9, 10, 100]);
  });

  it('reverses the order on desc', () => {
    const rows = [row('b'), row('a'), row('c')];
    expect(names(sortRows(rows, (r) => r.name, 'desc'))).toEqual(['c', 'b', 'a']);
  });

  it('sinks missing values to the bottom in both directions', () => {
    const rows = [row(null), row('a'), row(undefined), row('b')];
    expect(names(sortRows(rows, (r) => r.name, 'asc'))).toEqual(['a', 'b', null, undefined]);
    expect(names(sortRows(rows, (r) => r.name, 'desc'))).toEqual(['b', 'a', null, undefined]);
  });

  it('treats an empty string and NaN as missing, but keeps 0', () => {
    expect(isMissingValue('')).toBe(true);
    expect(isMissingValue(Number.NaN)).toBe(true);
    expect(isMissingValue(null)).toBe(true);
    expect(isMissingValue(0)).toBe(false);
    expect(isMissingValue('a')).toBe(false);
  });

  it('does not mutate the input', () => {
    const rows = [row('b'), row('a')];
    sortRows(rows, (r) => r.name, 'asc');
    expect(names(rows)).toEqual(['b', 'a']);
  });

  it('leaves the order alone when no row carries the column', () => {
    // DataPage's rule: a column with no raw value gets no sort affordance, and
    // sorting it anyway must be a no-op rather than a shuffle.
    const rows = [{ id: 3 }, { id: 1 }, { id: 2 }];
    expect(sortRows(rows, (r: any) => r.audit, 'asc')).toEqual(rows);
  });
});
