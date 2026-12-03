// poe.ninja's id for a row of its dense overview: the last part of the item's
// page link, and the id its details API takes (price-insight/last-league.ts).
// woke: a "/" is a word break in poe.ninja's ids ("4/23c" -> "4-23c",
// "Redeemer/Warlord" -> "redeemer-warlord"), not a mark to drop.
export function denseInfoToDetailsId (info: { name: string, variant?: string }): string {
  return ((info.variant) ? `${info.name}, ${info.variant}` : info.name)
    .normalize('NFKD')
    .replace(/\//g, ' ')
    .replace(/[^a-zA-Z0-9:\- ]/g, '')
    .toLowerCase()
    .replace(/ /g, '-')
}
