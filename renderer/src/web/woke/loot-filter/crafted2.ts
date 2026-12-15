// PoE 2 items nobody finds on the ground (Guy 2026-12-15, WOKEPOET-1005): a
// Legacy rune is made at Expedition from a Runeforged unique, and a
// Runeforged or Runemastered base is a unique someone upgraded with
// Verisium. Uniques always drop on their plain base. On the Loot tab they get
// sections of their own (folded like every section), and their price moves
// never wait for you on the Prices tab (step-hold.ts): what they show at
// changes nothing in game. Its own file: own-lists2.ts loads late.
export const CRAFTED2 = /^Legacy of |^Rune(forged|mastered) /
export const craftedOnly2 = (name: string): boolean => CRAFTED2.test(name)
// Their sections (own-lists2.ts category2, currency-weights.ts currencyItems).
export const CRAFTED_CATS: ReadonlySet<string> = new Set(['legacy2', 'uniqcraft2'])
// Never on the ground, so never in a drops preview (the Loot tab's pile, the
// Preview tab's).
export const droppable = (it: { cat: string }): boolean => !CRAFTED_CATS.has(it.cat)
