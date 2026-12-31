// The mods each catalyst's quality raises, for the mod files Craft reads
// (build-poe2-mod-tiers.mjs, build-craft-mods.mjs): `types`, a list of
// [type, texts]. A type is worded as the item's copy has it ("Quality (Mana
// Modifiers): +20%"); texts are places in the file's own `texts`.
// PoE 1's Sinistral and Dextral Catalysts go by a mod's side: no list.

/** @type {Record<string, [string, string[]][]>} type, and the mod tags the game counts as it */
export const CATALYST_TYPES = {
  poe2: [
    ['Life', ['life']], ['Mana', ['mana']], ['Attribute', ['attribute']], ['Armour, Evasion and Energy Shield', ['defences']],
    ['Fire', ['fire']], ['Cold', ['cold']], ['Lightning', ['lightning']], ['Chaos', ['chaos']], ['Physical', ['physical']],
    ['Attack', ['attack']], ['Caster', ['caster']], ['Speed', ['speed']], ['Minion', ['minion']]
  ],
  poe1: [
    ['Life and Mana', ['life', 'mana']], ['Attribute', ['attribute']], ['Defence', ['defences']], ['Resistance', ['resistance']],
    ['Elemental Damage', ['elemental_damage']], ['Physical and Chaos Damage', ['physical_damage', 'chaos_damage']],
    ['Attack', ['attack']], ['Caster', ['caster']], ['Critical', ['critical']], ['Speed', ['speed']]
  ]
}

/**
 * Collects each text's mod tags while a file is built. A text two mods share has the tags of both.
 * @param {'poe1' | 'poe2'} game
 */
export function catalystTypes (game) {
  const tags = new Map()
  return {
    add (text, of) { tags.set(text, new Set([...(tags.get(text) ?? []), ...(of ?? [])])) },
    list: () => CATALYST_TYPES[game].map(([type, by]) => [type, [...tags].filter(([, t]) => by.some(x => t.has(x))).map(([text]) => text).sort((a, b) => a - b)])
  }
}

// Tags no player sees on a copy: they group or bait mods, and each comes with a plain one ("fire_resistance" with "fire").
const INNER_TAGS = /_herring$|^(?:resource|life_flask|flat_life_regen|vaal|chaos_warband)$|_mod$|_(?:damage|resistance|speed|critical)$/

/**
 * What each text's mods count as, by the game's own tags: [tag, texts], in the tags' order.
 * @param {string[]} [also] inner tags to keep
 */
export function modTags (also = []) {
  const tags = new Map()
  return {
    add (text, of) { for (const t of of ?? []) if (also.includes(t) || !INNER_TAGS.test(t)) (tags.get(t) ?? tags.set(t, new Set()).get(t)).add(text) },
    list: () => [...tags].map(([t, l]) => [t, [...l].sort((a, b) => a - b)]).sort((a, b) => a[0].localeCompare(b[0]))
  }
}
