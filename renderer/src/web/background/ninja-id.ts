// poe.ninja's id for a row of its dense overview: the last part of the item's
// page link, and the id its details API takes (price-insight/last-league.ts).
// woke: a "/" is a word break in poe.ninja's ids ("4/23c" -> "4-23c",
// "Redeemer/Warlord" -> "redeemer-warlord"), not a mark to drop.
// woke: PoE 2's patch 1.0.1 (2026-12-17) renamed the Upgrading Forgemarks;
// poe.ninja kept the old names and ids ("crimson-leather"). Its rows are priced
// under the game's name (poe2/ninja.ts), and the page and details API still go
// by the old id. No PoE 1 item has these names.
export const NINJA_OLD_NAME: Readonly<Record<string, string>> = {
  'Sanguar Resin': 'Crimson Copper',
  'Sanguar Thread': 'Crimson Leather',
  'Sanguar Oil': 'Crimson Silver'
}

export function denseInfoToDetailsId (info: { name: string, variant?: string }): string {
  const name = NINJA_OLD_NAME[info.name] ?? info.name
  return ((info.variant) ? `${name}, ${info.variant}` : name)
    .normalize('NFKD')
    .replace(/\//g, ' ')
    .replace(/[^a-zA-Z0-9:\- ]/g, '')
    .toLowerCase()
    .replace(/ /g, '-')
}
