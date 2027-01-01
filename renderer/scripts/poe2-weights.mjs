// The spawn weights poe2db's pages don't give, worked out. Each is flagged as a
// guess (a row's 9th place). GGG publishes none: all of these go back to players'
// counts with the recombinator, so they are as good as those.
//
//   1. Measured: ladders of Krakenbul's public sheet (Prohibited Library), where
//      poe2db's own come from too. Best tier first.
//   2. A weapon's attributes and added elements go by what it needs: a mod for an
//      attribute weighs 1000 times that one's share of the need, an element's 800
//      and up to half more with its attribute (fire Str, cold Int, lightning Dex).
//      The kinds with weights keep to it within 1% of their pool.
//   3. The rest of a weapon: the middle of what the other weapons have it with.
//   4. New in 1.0, on no list: TYPICAL.
// Jewels, flasks, charms and coins stay unknown (0): nobody has numbers for them.

const TYPICAL = 500
const NONE = /^(?:.*_Flasks|Charms|Coins|(?:Time-Lost_)?(?:Diamond|Emerald|Ruby|Sapphire))$/
const WEAPON = /^(?:Bows|Cannons|Claws|Crossbows|Daggers|Flails|Quarterstaves|Sceptres|Spears|Staves|Talismans|Traps|Wands|(?:One|Two)_Hand_.*)$/
/** Which kinds, which words, the tiers' weights (the last one's for any after it). */
const MEASURED = [
  [/^(?:Wands|Staves|Traps)$/, /^# to Level of all (?:Fire|Cold|Lightning|Chaos|Physical) Spell Skills$/, [100, 250, 500, 750, 1000]],
  [/^Foci$/, /^# to Level of all Spell Skills$/, [250, 500]],
  [/^(?:Wands|Staves|Traps)$/, /^# to Level of all Spell Skills$/, [50, 100, 150, 200]],
  [/^Sceptres$/, /^# to Level of all Minion Skills$/, [100, 250, 500, 750]],
  // As its Melee, Minion, Projectile and Spell ones.
  [/^Amulets$/, /^# to Level of all Trap Skills$/, [100, 250, 500]],
  [/^(?:Rings|Amulets)$/, /^#% increased Cast Speed$/, [800]],
  // As a helmet's.
  [/^Gloves_/, /^#% increased Critical Hit Chance$/, [250, 500, 1000]],
  [/^Body_Armours_int$/, /^#% increased Energy Shield Recharge Rate$/, [1000]],
  [/^Body_Armours_.*int/, /^#% increased Energy Shield Recharge Rate$/, [500]]
]
const ATTRIBUTE = /^# to (Strength|Dexterity|Intelligence)$/
const ELEMENT = /^Adds # to # (Fire|Cold|Lightning) Damage$/
const NEED = { Strength: 0, Dexterity: 1, Intelligence: 2, Fire: 0, Lightning: 1, Cold: 2 }
const middle = list => { const l = [...list].sort((a, b) => a - b); return l.length ? l[(l.length - 1) >> 1] : 0 }

/**
 * Fills in the file's weights of 0, in place, and those a kind only borrows from another.
 * @param {{ texts: string[], words: string[], classes: Record<string, { mods: number[][] }> }} file
 * @param {Record<string, number[]>} needs each kind's share of Str, Dex and Int, together 1
 * @param {(text: string) => string} template a text with # for its numbers
 * @param {(kind: string) => boolean} [borrows] has another kind's weights (a dagger a spear's)
 * @returns {number} how many
 */
export function fillWeights (file, needs, template, borrows = () => false) {
  const words = file.texts.map(template)
  const known = Object.entries(file.classes).filter(([k, c]) => WEAPON.test(k) && !borrows(k) && c.mods.some(m => m[5] > 0 && !m[8]))
    .map(([, c]) => c.mods.filter(m => m[5] > 0 && !m[8]))
  // Added elements at their plainest: the lightest any weapon has at that level.
  const plain = level => Math.min(...known.flat().filter(m => m[2] === level && ELEMENT.test(words[m[3]])).map(m => m[5]))
  const one = (kind, m) => {
    const w = words[m[3]]
    const measured = MEASURED.find(([k, of]) => k.test(kind) && of.test(w))?.[2]
    if (measured) return measured[Math.min(m[6], measured.length) - 1]
    const need = needs[kind]
    const attribute = ATTRIBUTE.exec(w)
    if (attribute && need && WEAPON.test(kind)) return Math.round(100 * need[NEED[attribute[1]]]) * 10
    if (!WEAPON.test(kind)) return TYPICAL
    const element = ELEMENT.exec(w)
    if (element && need && plain(m[2]) < Infinity) return Math.round(plain(m[2]) * (1 + need[NEED[element[1]]] / 2) / 10) * 10
    const same = known.map(l => l.filter(x => x[0] === m[0] && words[x[3]] === w))
    return middle(same.flatMap(l => l.filter(x => x[2] === m[2]).map(x => x[5]))) ||
      middle(same.flatMap(l => l.filter(x => x[6] === m[6]).map(x => x[5]))) || TYPICAL
  }
  let filled = 0
  for (const [kind, c] of Object.entries(file.classes)) {
    if (NONE.test(kind)) continue
    for (const m of c.mods) {
      const w0 = words[m[3]]
      if (m[5] > 0 && !(borrows(kind) && needs[kind] && WEAPON.test(kind) && (ATTRIBUTE.test(w0) || ELEMENT.test(w0)))) continue
      const w = one(kind, m)
      if (!w) continue
      m[5] = w
      if (!m[8]) m[8] = 1
      filled++
    }
  }
  return filled
}
