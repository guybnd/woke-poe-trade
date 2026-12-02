// What a base item gives before any mods, for the item tooltip: its implicit
// (an Amethyst Ring's chaos resistance), a flask's recovery, charges and
// effect, a tincture's mana burn and cooldown. From the game's own files.
//
//   npm run base-extras              (patch from GGG's CDN)
//   npm run base-extras -- --steam <PoE folder>
//
// BaseItemTypes names each base's implicit mods (and a 3.30 talisman's fixed
// enchant); Mods gives their stats and roll ranges, worded by the game's
// stat description files (scripts/game-data/stat-text.mjs). Flasks,
// ComponentCharges, BuffDefinitions and Tinctures give the rest.
//
// Writes public/data/tips/base-extras.json:
//   { "<base>": { im?: string[], iv?: string[][], en?: string[], fl?: { l?, m?, d, u, x, b? }, tc?: { mb, cd } } }
// iv: the implicits of a name several bases share (Two-Stone Ring), one list each.
// en: a base's own enchant (3.30 talismans).
// Then run src/assets/bump-data-version.mjs.
// @ts-check
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/tips/base-extras.json')

// The item classes a base tooltip covers: gear, flasks, jewels and tinctures.
export const CLASSES = new Set([
  'Amulet', 'Ring', 'Belt', 'Body Armour', 'Boots', 'Gloves', 'Helmet', 'Shield', 'Quiver',
  'Bow', 'Claw', 'Dagger', 'Rune Dagger', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Thrusting One Hand Sword',
  'Sceptre', 'Staff', 'Warstaff', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Wand',
  'LifeFlask', 'ManaFlask', 'HybridFlask', 'UtilityFlask', 'Jewel', 'AbyssJewel', 'Tincture'
])

// A reworked base's row: the 3.x quivers (QuiverNew4) and the 3.30 talismans,
// named after their beast (TalismanBlackMaw) where the old ones were numbered
// (Talisman1_1).
const REWORKED = /\/QuiverNew\d+$|\/Talismans\/Talisman[A-Z]/

/**
 * Bases the game keeps for another mode or from before a rework, under a
 * current base's name: Battle Royale copies (a Diamond Ring with 30-40%
 * crit), and the old quiver or talisman where a reworked one took the name
 * (an old Black Maw Talisman's socket implicit is the new one's enchant).
 * Old bases whose name is their own (Cured Quiver, Avian Twins Talisman)
 * stay: Standard has them.
 * @param {any[]} bases BaseItemTypes
 */
export function legacyTest (bases) {
  const reworked = new Set(bases.filter(b => REWORKED.test(b.Id)).map(b => b.Name))
  return (/** @type {any} */ b) => /Royale/.test(b.Id) || (reworked.has(b.Name) && !REWORKED.test(b.Id))
}

export const unlink = (/** @type {string} */ s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

/** @typedef {{ lines: (values: Record<string, any>, opts?: { fileOrder?: boolean }) => string[] }} Text */
/** @typedef {{ im?: string[], iv?: string[][], en?: string[], fl?: Record<string, unknown>, tc?: Record<string, number> }} Extra */

/**
 * @param {{ bases: any[], classes: any[], mods: any[], stats: any[], flasks: any[], charges: any[], buffs: any[], tinctures: any[], templates: any[] }} t game tables
 * @param {Text} text stat_descriptions wordings
 * @param {Text} tinctureText tincture_stat_descriptions wordings (tincture implicits)
 * @param {(mod: any, statId: (k: number) => string, templates?: any[]) => Record<string, [number, number]>} modValues
 * @returns {Record<string, Extra>}
 */
export function baseExtras (t, text, tinctureText, modValues) {
  const statId = (/** @type {number} */ k) => t.stats[k].Id
  // In the game's own line order: the description files' order.
  const words = (/** @type {Record<string, any>} */ values, using = text) =>
    using.lines(values, { fileOrder: true }).flatMap(l => unlink(l).split('\n'))
  const modLines = (/** @type {number[]} */ keys, using = text) =>
    (keys ?? []).flatMap(k => words(modValues(t.mods[k], statId, t.templates), using))
  const flaskOf = new Map(t.flasks.map(f => [f.BaseItemTypesKey, f]))
  const chargesOf = new Map(t.charges.map(c => [c.BaseItemTypesKey, c]))
  const tinctureOf = new Map(t.tinctures.map(c => [c.BaseItem, c]))
  const legacy = legacyTest(t.bases)

  /** @type {Map<string, Extra>} */
  const out = new Map()
  /** @type {Map<string, string[][]>} */
  const variants = new Map()
  t.bases.forEach((b, key) => {
    const cls = t.classes[b.ItemClassesKey]?.Id
    if (!b.Name || !CLASSES.has(cls) || legacy(b)) return
    /** @type {Extra} */
    const entry = {}
    const im = modLines(b.Implicit_ModsKeys, cls === 'Tincture' ? tinctureText : text)
    if (im.length) entry.im = im
    const en = modLines(b.TalismanEnchants)
    if (en.length) entry.en = en
    const flask = flaskOf.get(key)
    const charges = chargesOf.get(b.Id)
    if (flask && charges) {
      const buff = flask.BuffDefinitionsKey == null ? undefined : t.buffs[flask.BuffDefinitionsKey]
      /** @type {Record<string, number>} */
      const values = {}
      buff?.StatsKeys?.forEach((/** @type {number} */ k, /** @type {number} */ i) => { values[statId(k)] = flask.BuffStatValues?.[i] ?? 0 })
      // A buff that only grants a state (a Silver Flask's Onslaught) names it by a flag.
      for (const k of buff?.GrantedFlags ?? []) values[statId(k)] ??= 1
      const lines = buff ? words(values) : []
      entry.fl = {
        ...(flask.LifePerUse ? { l: flask.LifePerUse } : {}),
        ...(flask.ManaPerUse ? { m: flask.ManaPerUse } : {}),
        d: flask.RecoveryTime / 10,
        u: charges.PerCharge,
        x: charges.MaxCharges,
        ...(lines.length ? { b: lines } : {})
      }
    }
    const tincture = tinctureOf.get(key)
    if (tincture) entry.tc = { mb: tincture.DebuffInterval / 1000, cd: tincture.Cooldown / 1000 }
    // A row with nothing (an unused copy of a base, like the first Ashbark Tincture) adds nothing.
    if (!Object.keys(entry).length) return
    const list = variants.get(b.Name) ?? []
    if (entry.im && !list.some(v => String(v) === String(entry.im))) list.push(entry.im)
    variants.set(b.Name, list)
    const had = out.get(b.Name)
    out.set(b.Name, had ? { ...entry, ...had } : entry)
  })
  // One name, several bases (Two-Stone Ring, Avian Twins Talisman): their
  // implicits differ, so the name alone can't say which; the tooltip lists each.
  return Object.fromEntries([...out]
    .map(([name, { im, ...rest }]) => {
      const vs = variants.get(name) ?? []
      return /** @type {const} */ ([name, vs.length > 1 ? { iv: vs, ...rest } : { ...(vs.length ? { im: vs[0] } : {}), ...rest }])
    })
    .sort(([a], [b]) => a < b ? -1 : 1))
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const { modValues } = await import('../../scripts/game-data/mod-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [bases, classes, mods, stats, flasks, charges, buffs, tinctures, templates] = await Promise.all([
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClassesKey', 'Implicit_ModsKeys', 'TalismanEnchants']),
    game.table('ItemClasses', ['Id']), game.table('Mods'), game.table('Stats', ['Id']),
    game.table('Flasks'), game.table('ComponentCharges'), game.table('BuffDefinitions'), game.table('Tinctures'),
    game.table('BuffTemplates')
  ])
  const text = await statText(game, 'stat_descriptions')
  const tinctureText = await statText(game, 'tincture_stat_descriptions')
  const out = baseExtras({ bases, classes, mods, stats, flasks, charges, buffs, tinctures, templates }, text, tinctureText, modValues)
  fs.writeFileSync(OUT, JSON.stringify(out))
  console.log(`base-extras.json: ${Object.keys(out).length} bases, patch ${game.version}`)
}
