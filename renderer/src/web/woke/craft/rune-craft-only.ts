// Lines that only change what the item can roll: no use on a unique, which
// never rolls modifiers (Guy, 20 Dec: such runes fold away on a unique).
const CRAFT_ONLY = /^\d+ (?:Prefix|Suffix) Modifiers? allowed$|^Can roll \w+ modifiers$|^Can have \d+ additional Crafted Modifiers?$/i

/** True when every line of the rune only matters for crafting. Aldur's
 *  transforms are kept out: whether they touch a unique's lines isn't known. */
export const craftOnly = (r: { lines: string[] }) => r.lines.length > 0 && r.lines.every(l => CRAFT_ONLY.test(l))
