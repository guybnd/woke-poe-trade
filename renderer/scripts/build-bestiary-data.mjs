// Builds the Blood Altar recipe table the Ctrl+Space search shows
// (public/data/bestiary-data.json, fetched when the palette opens, so it adds
// nothing to the JS bundle), from the game's own files. Run it once a league:
//   npm run bestiary-data              (patch from GGG's CDN)
//   npm run bestiary-data -- --steam <PoE folder>
//
// BestiaryRecipes has each recipe's group (BestiaryRecipeCategories), result,
// notes and beasts (BestiaryRecipeComponent: a named beast, or a slot any red
// beast fills); a flask recipe's mod is worded by stat_descriptions. 3.30 took
// yellow beasts out of every recipe, and the files have no such slots left.
// Ruthless's own recipes (GameMode 2) are left out.
// The spirit bosses' den drops are the uniques named after them (Words).
// @ts-check
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = join(dirname(fileURLToPath(import.meta.url)), '../public/data/bestiary-data.json')
const RUTHLESS = 2
const UNIQUE_NAMES = 6
// BestiaryFamilies row "AnyCreature": a recipe slot any red beast fills.
const ANY_CREATURE = 4

export const unlink = (/** @type {string} */ s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

/** @typedef {{ g: string, r: string, n?: string[], b: string[], red?: number }} Recipe */

/**
 * @param {{ recipes: any[], components: any[], categories: any[], capturable: any[], varieties: any[], mods: any[], stats: any[] }} t game tables
 * @param {{ lines: (values: Record<string, any>, opts?: { fileOrder?: boolean }) => string[] }} text stat_descriptions wordings
 * @param {(mod: any, statId: (k: number) => string) => Record<string, [number, number]>} modValues
 * @returns {Recipe[]}
 */
export function recipes (t, text, modValues) {
  const statId = (/** @type {number} */ k) => t.stats[k].Id
  /** @type {Recipe[]} */
  const out = []
  for (const r of t.recipes) {
    if (r.GameMode === RUTHLESS) continue
    const parts = (r.BestiaryRecipeComponentKeys ?? []).map((/** @type {number} */ k) => t.components[k])
    const b = parts.filter((/** @type {any} */ c) => c.BestiaryCapturableMonstersKey != null)
      .map((/** @type {any} */ c) => t.varieties[t.capturable[c.BestiaryCapturableMonstersKey].MonsterVarietiesKey].Name)
    // The only unnamed slot left is "any red beast" (family Any Creature, on
    // flask recipes); any other kind would need its own wording.
    const unnamed = parts.filter((/** @type {any} */ c) => c.BestiaryCapturableMonstersKey == null)
    for (const c of unnamed) {
      if (c.BestiaryFamiliesKey !== ANY_CREATURE || c.BestiaryGenusKey != null || c.BestiaryGroupsKey != null || c.ModsKey != null) {
        throw new Error(`bestiary recipe ${r.Id}: a slot that is neither a named beast nor any red beast (${JSON.stringify(c)})`)
      }
    }
    const red = unnamed.length
    if (!parts.length) continue
    const mod = r.FlaskMod == null ? [] : text.lines(modValues(t.mods[r.FlaskMod], statId), { fileOrder: true }).flatMap(l => l.split('\n'))
    const n = [...String(r.Notes ?? '').split(/\r?\n/), ...mod].map(s => unlink(s).trim()).filter(Boolean)
    out.push({ g: unlink(t.categories[r.Category]?.Text ?? ''), r: unlink(r.Description), ...(n.length ? { n } : {}), b, ...(red ? { red } : {}) })
  }
  return out
}

/**
 * Each spirit boss's uniques ("Farrul" -> Farrul's Bite, ...), the bosses read
 * off the den portal recipes ("to Farrul's Den").
 * @param {Recipe[]} list
 * @param {any[]} words the Words table
 * @returns {Record<string, string[]>}
 */
export function denDrops (list, words) {
  const bosses = list.map(r => /^to (\w+)'/.exec(r.r)?.[1]).filter(b => b != null)
  /** @type {Record<string, string[]>} */
  const out = {}
  for (const boss of [...new Set(bosses)].sort()) {
    out[boss] = words.filter(w => w.Wordlist === UNIQUE_NAMES && w.Text.startsWith(`${boss}'`)).map(w => w.Text).sort()
  }
  return out
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const { modValues } = await import('../../scripts/game-data/mod-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [rows, components, categories, capturable, varieties, mods, stats, words] = await Promise.all([
    game.table('BestiaryRecipes'), game.table('BestiaryRecipeComponent'), game.table('BestiaryRecipeCategories'),
    game.table('BestiaryCapturableMonsters'), game.table('MonsterVarieties', ['Id', 'Name']), game.table('Mods'),
    game.table('Stats', ['Id']), game.table('Words')
  ])
  const list = recipes({ recipes: rows, components, categories, capturable, varieties, mods, stats }, await statText(game, 'stat_descriptions'), modValues)
  const dens = denDrops(list, words)
  if (list.length < 60) throw new Error(`too few recipes: ${list.length}`)
  if (Object.keys(dens).length < 4 || Object.values(dens).some(d => !d.length)) throw new Error(`dens: ${JSON.stringify(dens)}`)
  writeFileSync(OUT, JSON.stringify({ recipes: list, dens }) + '\n')
  console.log(`${list.length} recipes, dens ${Object.keys(dens).join(', ')}, patch ${game.version} -> ${OUT}`)
}
