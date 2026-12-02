// Builds public/data/map-bonuses.json: what each map mod adds to a map (Atlas
// Drops, rarity, pack size, and on T17 mods a "more Currency / Maps / Threads"
// bonus), from the game's own files. Map mods shows them on each row. Run once
// a patch; the app also downloads a newer copy from the repo
// (main/src/woke/live-data.ts), so a fix reaches players without a release.
//
//   npm run map-bonuses              (patch from GGG's CDN)
//   npm run map-bonuses -- --steam <PoE folder>
//
// Each map mod (Mods, domain area, prefix or suffix) carries its bonuses as
// stats the game doesn't word on the map (map_drop_scaling_+% is the Atlas
// Drops bonus). Which tiers it rolls on comes from its spawn weights: the
// first of its spawn tags a map has decides, and a T1-5 map has low_tier_map,
// T6-10 mid_tier_map, T11-16 top_tier_map, T17 uber_tier_map, then default.
// The rest of its stats are worded by the game's map_stat_descriptions file,
// and refs are the trade site's stat for each line (public/data/en/stats.ndjson).
// @ts-check
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/map-bonuses.json')
const STATS = join(RENDERER, 'public/data/en/stats.ndjson')

const AREA = 5
export const TIERS = /** @type {const} */ ({ low: 'low_tier_map', mid: 'mid_tier_map', top: 'top_tier_map', t17: 'uber_tier_map' })
const BONUS = { 'map_drop_scaling_+%': 'd', 'map_item_drop_rarity_+%': 'r', 'map_pack_size_+%': 'p' }
// T17 mods' "35% more Threads found in Area" (map_<x>_drop_chance_+%_final_from_uber_mod),
// keyed by what its wording names: 3.30's "scarab" stat reads Threads.
const MORE = /^map_\w+_drop_chance_\+%_final_from_uber_mod$/
const MORE_LINE = /^\d+% more (Currency|Maps|Threads|Divination Cards|Scarabs) found in Area$/
const MORE_KEY = { 'Currency': 'currency', 'Maps': 'maps', 'Threads': 'threads', 'Divination Cards': 'divCards', 'Scarabs': 'scarabs' }

export const unlink = (/** @type {string} */ s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

/**
 * The trade site's stat for a line, by its exact text or with numbers as #.
 * @param {string} ndjson public/data/en/stats.ndjson
 */
export function statRefs (ndjson) {
  const exact = new Map()
  const templ = new Map()
  const toTemplate = (/** @type {string} */ s) => s.replace(/\+?\(-?\d+(?:\.\d+)?-(-?\d+(?:\.\d+)?)\)/g, '#').replace(/[+-]?\d+(?:\.\d+)?/g, '#')
  for (const line of ndjson.split('\n')) {
    if (!line.trim()) continue
    const stat = JSON.parse(line)
    if (!stat.fromAreaMods || stat.fromAreaMods === 'heist_exclusive') continue
    for (const m of stat.matchers) {
      if (!exact.has(m.string)) exact.set(m.string, stat.ref)
      const t = toTemplate(m.string)
      if (!templ.has(t)) templ.set(t, stat.ref)
    }
  }
  return (/** @type {string} */ line) => {
    if (exact.has(line)) return exact.get(line)
    const t = toTemplate(line)
    if (templ.has(t)) return templ.get(t)
    // "2 Grasping Vines" against the stat data's "# Grasping Vine".
    const singular = t.replace(/(\w)s\b/g, '$1')
    for (const [k, ref] of templ) if (k.replace(/(\w)s\b/g, '$1') === singular) return ref
    return null
  }
}

/**
 * @typedef {{ n: string, g: number, t: string[], lines: string[], refs: string[], d: number, r: number, p: number, m?: Record<string, number> }} MapMod
 */

/**
 * @param {{ mods: any[], tags: any[], stats: any[] }} t game tables
 * @param {{ lines: (values: Record<string, any>, opts?: { fileOrder?: boolean }) => string[] }} text map_stat_descriptions wordings
 * @param {(mod: any, statId: (k: number) => string) => Record<string, [number, number]>} modValues
 * @param {(line: string) => string | null} refOf
 * @returns {{ mods: MapMod[], unmatched: string[] }}
 */
export function mapBonuses (t, text, modValues, refOf) {
  const statId = (/** @type {number} */ k) => t.stats[k].Id
  /** @type {Map<string, MapMod>} */
  const rows = new Map()
  const unmatched = new Set()
  for (const mod of t.mods) {
    if (mod.Domain !== AREA || (mod.GenerationType !== 1 && mod.GenerationType !== 2)) continue
    const weights = (mod.SpawnWeight_TagsKeys ?? []).map((/** @type {number} */ k, /** @type {number} */ i) => [t.tags[k]?.Id, mod.SpawnWeight_Values[i]])
    const tiers = Object.entries(TIERS).filter(([, tag]) => {
      const w = weights.find((/** @type {[string, number]} */ [id]) => id === tag || id === 'default')
      return w != null && w[1] > 0
    }).map(([tier]) => tier)
    if (!tiers.length) continue
    /** @type {Record<string, [number, number]>} */
    const shown = {}
    /** @type {MapMod} */
    const row = { n: mod.Name, g: mod.GenerationType, t: tiers, lines: [], refs: [], d: 0, r: 0, p: 0 }
    for (const [id, [lo, hi]] of Object.entries(modValues(mod, statId))) {
      const bonus = BONUS[/** @type {keyof typeof BONUS} */ (id)]
      // Bonuses are fixed amounts; a ranged one would need the app to show a range.
      if ((bonus || MORE.test(id)) && lo !== hi) throw new Error(`map bonus ${id} on ${mod.Id} rolls ${lo}-${hi}: bonuses are kept as one number`)
      if (bonus) { row[/** @type {'d' | 'r' | 'p'} */ (bonus)] = hi; continue }
      if (MORE.test(id)) {
        if (!hi) continue
        const line = text.lines({ [id]: hi }).map(unlink)[0] ?? ''
        const thing = MORE_LINE.exec(line)?.[1]
        if (!thing) throw new Error(`map bonus ${id} on ${mod.Id}: unknown wording "${line}"`)
        row.m = { ...row.m, [MORE_KEY[/** @type {keyof typeof MORE_KEY} */ (thing)]]: hi }
        continue
      }
      shown[id] = [lo, hi]
    }
    row.lines = text.lines(shown, { fileOrder: true }).flatMap(l => unlink(l).split('\n'))
    if (!row.lines.length) continue
    for (const line of row.lines) {
      const ref = refOf(line)
      if (ref) { if (!row.refs.includes(ref)) row.refs.push(ref) } else unmatched.add(line)
    }
    // One row per distinct mod: the same mod for several tiers (a T1-16 and a
    // T17 copy) lists each tier.
    const key = JSON.stringify([row.n, row.lines, row.d, row.r, row.p, row.m])
    const have = rows.get(key)
    if (have) { for (const tier of tiers) if (!have.t.includes(tier)) have.t.push(tier) } else rows.set(key, row)
  }
  const order = Object.keys(TIERS)
  return {
    mods: [...rows.values()].map(r => ({ ...r, t: [...r.t].sort((a, b) => order.indexOf(a) - order.indexOf(b)) })),
    unmatched: [...unmatched]
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const { modValues } = await import('../../scripts/game-data/mod-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [mods, tags, stats] = await Promise.all([game.table('Mods'), game.table('Tags', ['Id']), game.table('Stats', ['Id'])])
  const text = await statText(game, 'map_stat_descriptions')
  const { mods: out, unmatched } = mapBonuses({ mods, tags, stats }, text, modValues, statRefs(readFileSync(STATS, 'utf8')))
  if (out.length < 100) throw new Error(`only ${out.length} map mods: the tables changed?`)
  const built = new Date().toISOString().slice(0, 10)
  writeFileSync(OUT, JSON.stringify({ v: 1, source: `game files ${game.version}`, built, mods: out }) + '\n')
  console.log(`${out.length} mods, patch ${game.version} -> ${OUT}`)
  if (unmatched.length) console.log(`No trade stat for ${unmatched.length} lines:\n  ${unmatched.join('\n  ')}`)
}
