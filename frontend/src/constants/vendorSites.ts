/**
 * COTS vendors surfaced in the Add-Asset wizard's Buy flow
 * (spec: docs/add-asset-wizard.md §3.b — "lets put into that list
 * Amazon, NewEgg and McMasterCarr").
 *
 * Each entry carries the storefront URL (for "jump into the vendor site")
 * and a search-URL builder so the user can land directly on results for
 * whatever they typed in the wizard's vendor search box.
 */

export interface CotsVendor {
  /** Stable key used for matching against `vendors` table rows. */
  key: string;
  /** Display name. */
  name: string;
  /** One-liner shown on the vendor card. */
  blurb: string;
  /** Storefront home page. */
  siteUrl: string;
  /** Builds a storefront search URL for the given query. */
  searchUrl: (query: string) => string;
}

export const COTS_VENDORS: CotsVendor[] = [
  {
    key: 'amazon',
    name: 'Amazon',
    blurb: 'General marketplace — electronics, tools, hardware',
    siteUrl: 'https://www.amazon.com',
    searchUrl: (q) => `https://www.amazon.com/s?k=${encodeURIComponent(q)}`,
  },
  {
    key: 'newegg',
    name: 'NewEgg',
    blurb: 'Computer & electronics components',
    siteUrl: 'https://www.newegg.com',
    searchUrl: (q) => `https://www.newegg.com/p/pl?d=${encodeURIComponent(q)}`,
  },
  {
    key: 'mcmaster',
    name: 'McMaster-Carr',
    blurb: 'Industrial & mechanical supplies',
    siteUrl: 'https://www.mcmaster.com',
    searchUrl: (q) => `https://www.mcmaster.com/?q=${encodeURIComponent(q)}`,
  },
];

/**
 * Lowercase alphanumeric form of a vendor name, used to fuzzy-match the
 * wizard's COTS list against rows in the `vendors` table
 * (e.g. "McMaster-Carr" and "McMaster Carr" both -> "mcmastercarr").
 */
export function normalizeVendorName(name: string): string {
  return name.toLowerCase().replace(/[^a-z0-9]/g, '');
}
