// PoE 2's corruption currencies past the Vaal Orb, from poe2db
// (data/poe2/corruption-special.json, built from its Vaal Cultivation Orb,
// Orb of Sacrifice and Headhunter pages):
// - Vaal Cultivation Orb: on a corrupted Vaal unique, up to 2 modifiers are
//   replaced from that unique's own pool. Other uniques become another
//   corrupted unique of their class (which one: not in the data).
// - Orbs of Sacrifice: on a corrupted rare with a corruption enchantment, the
//   enchantment is upgraded and a random modifier is removed.
// - Headhunter and Strugglescream have their own Vaal Orb outcomes (1.0).
import type { ItemMod } from './item'
import type { SimItem, PressResult, Random } from './sim'
import { rollKeep } from './sim'

export interface SpecialData {
  // A Vaal unique's name → the modifiers a Vaal Cultivation Orb can give it.
  cultivation: Record<string, string[]>
  // Upgraded corruption enchantments, with the item tags that allow each.
  upgrades: Array<{ text: string, on: string[] }>
  // Headhunter's special corruption enchantments.
  headhunter: string[]
}

// 1.0: the Vaal Cultivation Orb can no longer remove this one.
const KEPT = /lose all Power Charges on reaching maximum/i

const one = <T>(list: readonly T[], rnd: Random) => list[Math.floor(rnd() * list.length)]

// "(10-15)% increased Cast Speed" and "(16-20)% increased Cast Speed" are one stat;
// "an additional Arrow" and "2 additional Arrows" too.
const skeleton = (t: string) => t
  .replace(/\(-?[\d.]+--?[\d.]+\)|-?\d+(?:\.\d+)?|\ban?\b/g, '#')
  .replace(/(\w)s\b/g, '$1')
  .toLowerCase()

// The tags of an item class, for an upgrade's "on" list. The enchantment's
// own words say which defence a piece has ("increased Armour and Evasion"), so
// armour counts as every kind.
const ARMOUR = ['armour', 'str_armour', 'dex_armour', 'int_armour', 'str_dex_armour', 'str_int_armour', 'dex_int_armour']
const CLASS_TAGS: Array<[RegExp, string[]]> = [
  [/^Rings$/, ['ring']], [/^Amulets$/, ['amulet']], [/^Belts$/, ['belt']], [/^Quivers$/, ['quiver']],
  [/^Body Armours$/, ['body_armour', ...ARMOUR]], [/^Helmets$/, ['helmet', ...ARMOUR]], [/^Gloves$/, ['gloves', ...ARMOUR]], [/^Boots$/, ['boots', ...ARMOUR]],
  [/^(?:Shields|Bucklers)$/, ['shield', ...ARMOUR]], [/^Foci$/, ['focus', ...ARMOUR]],
  [/^Wands$/, ['wand', 'weapon', 'one_hand_weapon']], [/^Staves$/, ['staff', 'weapon', 'two_hand_weapon']], [/^Sceptres$/, ['sceptre', 'weapon', 'one_hand_weapon']],
  [/^Bows$/, ['bow', 'weapon', 'two_hand_weapon']], [/^Crossbows$/, ['crossbow', 'weapon', 'two_hand_weapon']],
  [/^Quarterstaves$/, ['warstaff', 'weapon', 'two_hand_weapon']],
  [/^One Hand Maces$/, ['mace', 'weapon', 'one_hand_weapon']], [/^One Hand Swords$/, ['sword', 'weapon', 'one_hand_weapon']], [/^One Hand Axes$/, ['axe', 'weapon', 'one_hand_weapon']],
  [/^Two Hand Maces$/, ['mace', 'weapon', 'two_hand_weapon']], [/^Two Hand Swords$/, ['sword', 'weapon', 'two_hand_weapon']], [/^Two Hand Axes$/, ['axe', 'weapon', 'two_hand_weapon']],
  [/^(?:Talismans|Traps)$/, ['weapon', 'two_hand_weapon']],
  [/^Flails$/, ['flail', 'weapon', 'one_hand_weapon']], [/^Daggers$/, ['dagger', 'weapon', 'one_hand_weapon']], [/^Spears$/, ['spear', 'weapon', 'one_hand_weapon']],
  [/^Claws$/, ['claw', 'weapon', 'one_hand_weapon']], [/^Jewels$/, ['jewel']]
]
const tagsOf = (itemClass: string) => CLASS_TAGS.find(([re]) => re.test(itemClass))?.[1] ?? []

/** An enchantment's upgraded version for this item class, or null when the data has none. */
export function upgradeOf (data: SpecialData, enchant: string, itemClass: string): string | null {
  const tags = tagsOf(itemClass)
  const key = skeleton(enchant.replace(/\d+(?:\.\d+)?\(([-\d.]+-[-\d.]+)\)/g, '($1)'))
  const found = data.upgrades.filter(u => skeleton(u.text) === key)
  return (found.find(u => u.on.some(t => tags.includes(t))) ?? found.find(u => !u.on.length))?.text ?? null
}

const uniqueMod = (lines: string[]): ItemMod => ({ gen: 'prefix', name: '', lines, tags: [], fractured: false, crafted: false, desecrated: false, unrevealed: false, unique: true })

/** Vaal Cultivation Orb on a corrupted unique. */
export function cultivate (item: SimItem, data: SpecialData | null, rnd: Random): PressResult {
  const own = data?.cultivation[item.name]
  if (!own) {
    return { item: { ...item, destroyed: 'Replaced' }, note: 'Vaal Cultivation Orb: replaced by another corrupted unique of its class (which one: not in our data)', odds: 'Not a Vaal unique: it is always replaced' }
  }
  const has = new Set(item.mods.flatMap(m => m.lines.map(l => skeleton(l))))
  const fresh = own.filter(t => !t.split('\n').some(l => has.has(skeleton(l))))
  const can = item.mods.filter(m => !m.unrevealed && !m.lines.some(l => KEPT.test(l)))
  const k = Math.min(1 + Math.floor(rnd() * 2), can.length, fresh.length)
  const out = can.slice()
  const gone: ItemMod[] = []
  for (let i = 0; i < k; i++) gone.push(out.splice(Math.floor(rnd() * out.length), 1)[0])
  const pool = fresh.slice()
  const added = gone.map(() => uniqueMod(pool.splice(Math.floor(rnd() * pool.length), 1)[0].split('\n').map(l => rollKeep(l, rnd))))
  const mods = item.mods.flatMap(m => gone.includes(m) ? [added[gone.indexOf(m)]] : [m])
  return {
    item: { ...item, mods },
    note: `Vaal Cultivation Orb: ${k} modifier${k === 1 ? '' : 's'} replaced`,
    odds: `1 or 2 replaced, each from ${own.length} in this unique's pool (equal odds taken)`
  }
}

/** An Orb of Sacrifice: the corruption enchantment upgraded, a random modifier removed. */
export function sacrifice (item: SimItem, data: SpecialData | null, rnd: Random): PressResult | null {
  const which = item.enchant2 && rnd() < 0.5 ? 'enchant2' : 'enchant'
  const now = item[which]
  if (!now) return null
  const up = data ? upgradeOf(data, now, item.itemClass) : null
  const can = item.mods.filter(m => !m.fractured && !m.unrevealed)
  const gone = can.length ? one(can, rnd) : null
  const next: SimItem = { ...item, [which]: up ? rollKeep(up, rnd) : now, mods: item.mods.filter(m => m !== gone) }
  return {
    item: next,
    note: up ? `Orb of Sacrifice: ${now.replace(/\(.*?\)/g, '')} upgraded, a modifier removed` : 'Orb of Sacrifice: a modifier removed (the upgraded enchantment is not in our data)',
    odds: can.length ? `Which modifier: 1 in ${can.length}` : ''
  }
}
