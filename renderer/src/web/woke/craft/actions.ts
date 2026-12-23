// What each currency and omen does to an item, as data: one row per item, read
// by engine.ts. A new currency is a new row here, not new code, as long as it
// does one of the things `op` names.
//
// Minimum modifier levels of PoE 2's Greater and Perfect orbs are the game's
// (poe2db's item pages, 1.0, December 2026).
import type { CraftGame, EssenceMod, Gen } from './pool'
import type { Rarity } from './item'

export type Op =
  // Adds `count` random mods (Augmentation, Exalted, Regal, Transmutation in PoE 2).
  | 'add'
  // Removes every mod but fractured ones and rolls new ones (Alteration, Chaos in PoE 1, Alchemy).
  | 'reroll'
  // Removes one random mod, then adds one (Chaos in PoE 2).
  | 'swap'
  // Removes `count` random mods (Annulment).
  | 'remove'
  // Removes every mod but fractured ones (Scouring).
  | 'clear'
  // Rerolls the numbers of the mods (Divine).
  | 'values'
  // Corrupts the item (Vaal).
  | 'corrupt'
  // Fractures one random mod (Fracturing Orb).
  | 'fracture'
  // Architect's Orb: a corrupted item gets a second enchantment or is destroyed (PoE 2).
  | 'architect'
  // Vaal Cultivation Orb: a corrupted Vaal unique's mods from its own pool (PoE 2).
  | 'cultivate'
  // Orb of Sacrifice: a corrupted rare's enchantment upgraded, a mod removed (PoE 2).
  | 'sacrifice'
  // An essence: its guaranteed mod (engine.ts essenceOutcome).
  | 'essence'
  // An abyssal bone: adds an unrevealed desecrated mod (PoE 2).
  | 'desecrate'
  // A Forgemark on the mod you click (PoE 2, Conquerors of Wraeclast): the
  // Reforging Bench turns every mark into a fractured mod.
  | 'forgemark'

export interface CraftAction {
  id: string
  // The item's name, for its icon, price and tooltip.
  name: string
  game: CraftGame
  group: 'basic' | 'other' | 'bone' | 'forge'
  takes: Rarity[]
  op: Op
  becomes?: Rarity
  // Mods added (add, swap) or removed (remove); reroll: [min, max] rolled.
  count?: number
  rolls?: [number, number]
  // The best tier it can't go below: a mod's level must be at least this.
  minLevel?: number
  // Needs this many mods on the item (Fracturing Orb: 4).
  minMods?: number
  // The highest item level it takes (Gnawed bones: 64).
  maxItemLevel?: number
  // Desecrate: the item classes it takes (by the copy's "Item Class:").
  classes?: RegExp
  // Forgemark: what the mark becomes (forge: a new mod; upgrade: a tier up; blood: a Bloodforged suffix of this vial).
  mark?: 'forge' | 'upgrade' | 'blood'
  vial?: string
  // Its own words for it, shown under its name.
  text: string
}

export interface CraftOmen {
  name: string
  // The actions it changes (CraftAction.id, without the Greater/Perfect part).
  on: string[]
  // Adds or removes only mods of this side.
  side?: Gen
  // Adds (exalt) or removes (annul) this many instead.
  count?: number
  // Chaos: removes the lowest level mod.
  lowest?: true
  // Annulment: removes only desecrated mods.
  desecratedOnly?: true
  // Alchemy: the side that gets the most mods.
  most?: Gen
  // A bone: only this Abyss lord's modifiers at the Well of Souls.
  lord?: string
  // The Well of Souls shows a second set of three, once.
  echo?: true
  text: string
}

const basic2 = (id: string, name: string, takes: Rarity[], op: Op, text: string, extra: Partial<CraftAction> = {}): CraftAction =>
  ({ id, name, game: 'poe2', group: 'basic', takes, op, text, ...extra })

// Greater and Perfect versions of a PoE 2 orb: same action, a minimum modifier level.
const tiered = (a: CraftAction, greater: number, perfect: number): CraftAction[] => [
  a,
  { ...a, id: `${a.id}:greater`, name: `Greater ${a.name}`, minLevel: greater },
  { ...a, id: `${a.id}:perfect`, name: `Perfect ${a.name}`, minLevel: perfect }
]

/** The Orbs of Sacrifice and the item classes each takes. */
const SACRIFICE_CLASSES: Record<string, RegExp> = {
  "Kamasa's Orb of Sacrifice": /^(?:Amulets|Rings|Belts)$/,
  "Kopec's Orb of Sacrifice": /^(?:Body Armours|Helmets|Gloves|Boots|Shields|Bucklers|Foci)$/,
  "Yaomac's Orb of Sacrifice": /^(?:Quivers|Bows|Crossbows|Wands|Staves|Sceptres|Quarterstaves|Flails|Daggers|Spears|Claws|Talismans|Traps|.*(?:Mace|Sword|Axe).*)$/,
  "Yugul's Orb of Sacrifice": /^Jewels$/
}

// Forgemark item classes (see forgemarks() below).
const WEAPONS = 'Bows|Crossbows|Wands|Staves|Sceptres|Quarterstaves|Flails|Daggers|Spears|Claws|Talismans|Traps|.*(?:Mace|Sword|Axe).*'
const ARMOUR = 'Body Armours|Helmets|Gloves|Boots|Shields|Bucklers|Foci'
const on = (classes: string) => new RegExp(`^(?:${classes})$`)

export const POE2_ACTIONS: CraftAction[] = [
  ...tiered(basic2('transmute', 'Orb of Transmutation', ['normal'], 'add', 'Upgrades a Normal item to a Magic item with 1 modifier', { becomes: 'magic', count: 1 }), 44, 70),
  ...tiered(basic2('aug', 'Orb of Augmentation', ['magic'], 'add', 'Augments a Magic item with a new random modifier', { count: 1 }), 44, 70),
  ...tiered(basic2('regal', 'Regal Orb', ['magic'], 'add', 'Upgrades a Magic item to a Rare item, adding 1 modifier', { becomes: 'rare', count: 1 }), 35, 50),
  basic2('alch', 'Orb of Alchemy', ['normal', 'magic'], 'reroll', 'Upgrades a Normal or Magic item to a Rare item with 4 random modifiers', { becomes: 'rare', rolls: [4, 4] }),
  ...tiered(basic2('exalt', 'Exalted Orb', ['rare'], 'add', 'Augments a Rare item with a new random modifier', { count: 1 }), 35, 50),
  ...tiered(basic2('chaos', 'Chaos Orb', ['rare'], 'swap', 'Removes a random modifier and augments a Rare item with a new random modifier', { count: 1 }), 35, 50),
  { id: 'annul', name: 'Orb of Annulment', game: 'poe2', group: 'other', takes: ['magic', 'rare'], op: 'remove', count: 1, text: 'Removes a random modifier from an item' },
  { id: 'divine', name: 'Divine Orb', game: 'poe2', group: 'other', takes: ['magic', 'rare', 'unique'], op: 'values', text: 'Randomises the numeric values of the random modifiers on an item' },
  { id: 'fracture', name: 'Fracturing Orb', game: 'poe2', group: 'other', takes: ['rare'], op: 'fracture', minMods: 4, text: 'Fractures a random modifier on a Rare item with at least 4 modifiers, locking it in place' },
  { id: 'vaal', name: 'Vaal Orb', game: 'poe2', group: 'other', takes: ['normal', 'magic', 'rare', 'unique'], op: 'corrupt', text: 'Corrupts an item, modifying it unpredictably' },
  { id: 'architect', name: "Architect's Orb", game: 'poe2', group: 'other', takes: ['normal', 'magic', 'rare', 'unique'], op: 'architect', text: 'Modifies a Corrupted Equipment or Jewel item unpredictably or destroys it' },
  { id: 'cultivate', name: 'Vaal Cultivation Orb', game: 'poe2', group: 'other', takes: ['unique'], op: 'cultivate', text: 'Replaces up to 2 modifiers on a Corrupted Vaal Unique; replaces other Uniques with a Corrupted Unique of the same Item Class' },
  ...Object.entries(SACRIFICE_CLASSES).map(([name, classes]): CraftAction => ({
    id: `sacrifice-${name.split("'")[0].toLowerCase()}`, name, game: 'poe2', group: 'other', takes: ['rare'], op: 'sacrifice', classes, text: 'Upgrades a Corruption Enchantment and removes a random Modifier'
  })),
  // Abyssal bones: a bone per kind of gear, Ancient ones roll level 40+ mods.
  ...bones(),
  ...forgemarks()
]

// Conquerors of Wraeclast's metals, hides and gold (poe2db, 1.0), and the Bloodvials (their gear: the game's ConquerorsCurrencyTypes).
// Greater marks reveal mods of level 35 or more, Perfect 50; the Sanguar ones
// (Upgrading) take items up to item level 35; a Bloodvial marks a suffix, one per item.
function forgemarks (): CraftAction[] {
  const kinds: Array<[string, string, string, [string, string, string], string]> = [
    ['iron', `${WEAPONS}|Quivers`, 'a Weapon or Quiver', ['Crimson Iron', 'Sanguine Iron', 'Sovereign Iron'], 'Sanguar Resin'],
    ['hide', `${ARMOUR}|Belts`, 'an Armour or Belt', ['Scarlet Hide', 'Incurable Hide', 'Undying Hide'], 'Sanguar Thread'],
    ['gold', 'Amulets|Rings', 'an Amulet or Ring', ['Vermilion Gold', 'Auric Gold', 'Eternal Gold'], 'Sanguar Oil']
  ]
  const out: CraftAction[] = []
  const mark = (id: string, name: string, classes: string, extra: Partial<CraftAction>, text: string): CraftAction =>
    ({ id, name, game: 'poe2', group: 'forge', takes: ['rare'], op: 'forgemark', classes: on(classes), mark: 'forge', ...extra, text })
  for (const [id, classes, what, [low, greater, perfect], upgrade] of kinds) {
    out.push(mark(`forge-${id}`, low, classes, {}, `Applies a Forgemark in place of a modifier of your choice on ${what}`))
    out.push(mark(`forge-${id}:greater`, greater, classes, { minLevel: 35 }, `Applies a Greater Forgemark in place of a modifier of your choice on ${what}`))
    out.push(mark(`forge-${id}:perfect`, perfect, classes, { minLevel: 50 }, `Applies a Perfect Forgemark in place of a modifier of your choice on ${what}`))
    out.push(mark(`upgrade-${id}`, upgrade, classes, { mark: 'upgrade', maxItemLevel: 35 }, `Applies an Upgrading Forgemark to a modifier of your choice on ${what}: the Reforging Bench raises its tier by one`))
  }
  out.push(mark('forge-bloodstone', 'Raw Bloodstone', 'Jewels', {}, 'Applies a Forgemark in place of a modifier of your choice on a rare Jewel'))
  for (const [vial, classes, what] of [['Komaki', WEAPONS, 'a Weapon'], ['Eldra', 'Body Armours|Helmets|Gloves|Boots', 'an Armour item'], ['Rithva', 'Amulets|Rings', 'an Amulet or Ring'], ['Sevira', 'Amulets|Belts', 'an Amulet or Belt']]) {
    out.push(mark(`blood-${vial.toLowerCase()}`, `Bloodvial of ${vial}`, classes, { mark: 'blood', vial, minLevel: 65 }, `Applies a Bloodmark in place of a suffix of your choice on ${what}: it becomes an exclusive Bloodforged suffix`))
  }
  return out
}

function bones (): CraftAction[] {
  const kinds: Array<[string, RegExp, string]> = [
    ['Jawbone', /Bows|Crossbows|Quivers|Sword|Axe|Mace|Spear|Flail|Dagger|Claw|Quarterstaves|Talismans|Wands|Staves|Sceptres|Traps/i, 'Weapon or Quiver'],
    ['Rib', /Helmets|Body Armours|Gloves|Boots|Shields|Bucklers|Foci/i, 'Armour'],
    ['Collarbone', /Amulets|Rings|Belts/i, 'Amulet, Ring or Belt']
  ]
  const out: CraftAction[] = []
  for (const [bone, classes, what] of kinds) {
    // poe2db: Gnawed "Maximum Item Level: 64"; Ancient "Minimum Modifier Level: 40".
    for (const [age, minLevel, maxItemLevel] of [['Gnawed', undefined, 64], ['Preserved', undefined, undefined], ['Ancient', 40, undefined]] as const) {
      out.push({
        id: `bone:${age.toLowerCase()}-${bone.toLowerCase()}`,
        name: `${age} ${bone}`,
        game: 'poe2',
        group: 'bone',
        takes: ['rare'],
        op: 'desecrate',
        count: 1,
        classes,
        ...(minLevel ? { minLevel } : {}),
        ...(maxItemLevel ? { maxItemLevel } : {}),
        text: `Desecrates a Rare ${what}: adds an unrevealed modifier you pick at the Well of Souls`
      })
    }
  }
  return out
}

export const POE2_OMENS: CraftOmen[] = [
  { name: 'Omen of Sinistral Exaltation', on: ['exalt'], side: 'prefix', text: 'Exalted Orb adds only prefixes' },
  { name: 'Omen of Dextral Exaltation', on: ['exalt'], side: 'suffix', text: 'Exalted Orb adds only suffixes' },
  { name: 'Omen of Greater Exaltation', on: ['exalt'], count: 2, text: 'Exalted Orb adds two modifiers' },
  { name: 'Omen of Homogenising Exaltation', on: ['exalt'], text: 'Exalted Orb adds a modifier of the same type as one on the item (not counted in the chances)' },
  { name: 'Omen of Sinistral Coronation', on: ['regal'], side: 'prefix', text: 'Regal Orb adds only a prefix' },
  { name: 'Omen of Dextral Coronation', on: ['regal'], side: 'suffix', text: 'Regal Orb adds only a suffix' },
  { name: 'Omen of Homogenising Coronation', on: ['regal'], text: 'Regal Orb adds a modifier of the same type as one on the item (not counted in the chances)' },
  { name: 'Omen of Sinistral Alchemy', on: ['alch'], most: 'prefix', text: 'Orb of Alchemy rolls the most prefixes it can' },
  { name: 'Omen of Dextral Alchemy', on: ['alch'], most: 'suffix', text: 'Orb of Alchemy rolls the most suffixes it can' },
  { name: 'Omen of Sinistral Annulment', on: ['annul'], side: 'prefix', text: 'Orb of Annulment removes only a prefix' },
  { name: 'Omen of Dextral Annulment', on: ['annul'], side: 'suffix', text: 'Orb of Annulment removes only a suffix' },
  { name: 'Omen of Greater Annulment', on: ['annul'], count: 2, text: 'Orb of Annulment removes two modifiers' },
  { name: 'Omen of Light', on: ['annul'], desecratedOnly: true, text: 'Orb of Annulment removes only desecrated modifiers' },
  { name: 'Omen of Sinistral Erasure', on: ['chaos'], side: 'prefix', text: 'Chaos Orb removes only a prefix' },
  { name: 'Omen of Dextral Erasure', on: ['chaos'], side: 'suffix', text: 'Chaos Orb removes only a suffix' },
  { name: 'Omen of Whittling', on: ['chaos'], lowest: true, text: 'Chaos Orb removes the lowest level modifier' },
  { name: 'Omen of Sinistral Crystallisation', on: ['essence'], side: 'prefix', text: 'A Perfect or corrupted essence removes only a prefix' },
  { name: 'Omen of Dextral Crystallisation', on: ['essence'], side: 'suffix', text: 'A Perfect or corrupted essence removes only a suffix' },
  { name: 'Omen of Sinistral Necromancy', on: ['bone'], side: 'prefix', text: 'An abyssal bone adds only a prefix' },
  { name: 'Omen of Dextral Necromancy', on: ['bone'], side: 'suffix', text: 'An abyssal bone adds only a suffix' },
  // Which lord each guarantees: the omens' own text (poe2db, 1.0).
  { name: 'Omen of the Sovereign', on: ['bone'], lord: 'Ulaman', text: 'A bone on a weapon or jewellery reveals only Ulaman modifiers' },
  { name: 'Omen of the Liege', on: ['bone'], lord: 'Amanamu', text: 'A bone on a weapon or jewellery reveals only Amanamu modifiers' },
  { name: 'Omen of the Blackblooded', on: ['bone'], lord: 'Kurgal', text: 'A bone on a weapon or jewellery reveals only Kurgal modifiers' }
]

export const POE1_ACTIONS: CraftAction[] = [
  { id: 'transmute', name: 'Orb of Transmutation', game: 'poe1', group: 'basic', takes: ['normal'], op: 'reroll', becomes: 'magic', rolls: [1, 2], text: 'Upgrades a normal item to a magic item' },
  { id: 'alt', name: 'Orb of Alteration', game: 'poe1', group: 'basic', takes: ['magic'], op: 'reroll', rolls: [1, 2], text: 'Reforges a magic item with new random modifiers' },
  { id: 'aug', name: 'Orb of Augmentation', game: 'poe1', group: 'basic', takes: ['magic'], op: 'add', count: 1, text: 'Enchants a magic item with a new random modifier' },
  { id: 'regal', name: 'Regal Orb', game: 'poe1', group: 'basic', takes: ['magic'], op: 'add', becomes: 'rare', count: 1, text: 'Upgrades a magic item to a rare item' },
  { id: 'alch', name: 'Orb of Alchemy', game: 'poe1', group: 'basic', takes: ['normal'], op: 'reroll', becomes: 'rare', rolls: [4, 6], text: 'Upgrades a normal item to a rare item' },
  { id: 'chaos', name: 'Chaos Orb', game: 'poe1', group: 'basic', takes: ['rare'], op: 'reroll', rolls: [4, 6], text: 'Reforges a rare item with new random modifiers' },
  { id: 'exalt', name: 'Exalted Orb', game: 'poe1', group: 'basic', takes: ['rare'], op: 'add', count: 1, text: 'Enchants a rare item with a new random modifier' },
  { id: 'annul', name: 'Orb of Annulment', game: 'poe1', group: 'other', takes: ['magic', 'rare'], op: 'remove', count: 1, text: 'Removes a random modifier from an item' },
  { id: 'scour', name: 'Orb of Scouring', game: 'poe1', group: 'other', takes: ['magic', 'rare'], op: 'clear', becomes: 'normal', text: 'Removes all modifiers from an item' },
  { id: 'divine', name: 'Divine Orb', game: 'poe1', group: 'other', takes: ['magic', 'rare', 'unique'], op: 'values', text: 'Randomises the numeric values of the random modifiers on an item' },
  { id: 'vaal', name: 'Vaal Orb', game: 'poe1', group: 'other', takes: ['normal', 'magic', 'rare', 'unique'], op: 'corrupt', text: 'Corrupts an item, modifying it unpredictably' }
]

export const actionsFor = (game: CraftGame) => game === 'poe2' ? POE2_ACTIONS : POE1_ACTIONS
export const omensFor = (game: CraftGame) => game === 'poe2' ? POE2_OMENS : []

/** What holding an essence, alloy or Liquid Emotion does, as an action. */
export const essenceActionFor = (e: EssenceMod, game: CraftGame): CraftAction => e.emotion
  ? { id: 'emotion', name: e.essence, game, group: 'other', takes: ['rare'], op: 'essence', text: 'Removes a random modifier from a rare jewel and adds its own, crafted' }
  : e.alloy
    ? { id: 'essence', name: e.essence, game, group: 'other', takes: ['rare'], op: 'essence', text: 'Removes a random modifier from a rare item and adds this one' }
    : { id: 'essence', name: e.essence, game, group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: game === 'poe1' ? 'Rerolls the item as a rare with this mod' : 'Adds this mod: a magic item turns rare; Perfect ones swap a mod on a rare' }

/** "exalt:greater" -> "exalt", "bone:ancient-rib" -> "bone": what omens key on. */
export const actionFamily = (a: CraftAction) => a.op === 'desecrate' ? 'bone' : a.id.split(':')[0]

/** The omens that change this action. A lord's omen is for the "next Weapon or
 *  Jewellery Desecration attempt" (its own text): not a Rib's, which takes armour. */
export const omensOf = (a: CraftAction, omens: readonly CraftOmen[]) => omens.filter(o => o.on.includes(actionFamily(a)) && !(o.lord && a.id.endsWith('-rib')))
