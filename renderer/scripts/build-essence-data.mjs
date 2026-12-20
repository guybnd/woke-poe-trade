// What each essence forces on each item slot, for the essence's tooltip
// (Guy's pick I6 in the tooltip audit, 2026-11-25), from the game's own files.
//
//   npm run essence-data              (patch from GGG's CDN)
//   npm run essence-data -- --steam <PoE folder>
//
// The game's Essences table names each essence's mod per slot; the mod's
// stats and roll ranges come from Mods, worded by the game's
// stat_descriptions file (scripts/game-data/stat-text.mjs).
//
// Writes public/data/tips/essences.json:
//   { "<essence>": [[slots[], lines[], "P" | "S"?], ...] }, slots with the same
//   lines together; the third is the mod's prefix or suffix (Mods GenerationType).
// Then run src/assets/bump-data-version.mjs.
// @ts-check
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/tips/essences.json')

// Each slot and the Essences column with its mod. Quivers have only the
// column the game shows (Display_Quiver).
export const SLOTS = /** @type {const} */ ([
  ['Amulet', 'Amulet_ModsKey'], ['Belt', 'Belt_ModsKey'], ['Body Armour', 'BodyArmour_ModsKey'], ['Boots', 'Boots_ModsKey'],
  ['Bow', 'Bow_ModsKey'], ['Claw', 'Claw_ModsKey'], ['Dagger', 'Dagger_ModsKey'], ['Gloves', 'Gloves_ModsKey'], ['Helmet', 'Helmet_ModsKey'],
  ['One Handed Axe', 'OneHandAxe_ModsKey'], ['One Handed Mace', 'OneHandMace_ModsKey'], ['One Handed Sword', 'OneHandSword_ModsKey'],
  ['Quiver', 'Display_Quiver_ModsKey'], ['Ring', 'Ring_ModsKey'], ['Sceptre', 'Sceptre_ModsKey'], ['Shield', 'Shield_ModsKey'], ['Staff', 'Staff_ModsKey'],
  ['Thrusting One Handed Sword', 'OneHandThrustingSword_ModsKey'], ['Two Handed Axe', 'TwoHandAxe_ModsKey'],
  ['Two Handed Mace', 'TwoHandMace_ModsKey'], ['Two Handed Sword', 'TwoHandSword_ModsKey'], ['Wand', 'Wand_ModsKey']
])

/**
 * Slots with the same lines (and affix), together, in the order first seen.
 * @param {Record<string, string>} mods slot → mod id
 * @param {Record<string, string[]>} lines mod id → its lines
 * @param {Record<string, 'P' | 'S' | undefined>} [affix] mod id → prefix or suffix
 * @returns {Array<[string[], string[]] | [string[], string[], 'P' | 'S']>}
 */
export function grouped (mods, lines, affix = {}) {
  /** @type {Map<string, [string[], string[]] | [string[], string[], 'P' | 'S']>} */
  const groups = new Map()
  for (const [slot, id] of Object.entries(mods)) {
    const text = lines[id]
    if (!text?.length) continue
    const a = affix[id]
    const key = text.join('\n') + '|' + (a ?? '')
    const g = groups.get(key)
    if (g) g[0].push(slot)
    else groups.set(key, a ? [[slot], text, a] : [[slot], text])
  }
  return [...groups.values()]
}

/** A Mods row's GenerationType as P (prefix, 1) or S (suffix, 2). */
export const affixOf = (/** @type {any} */ mod) => mod?.GenerationType === 1 ? 'P' : mod?.GenerationType === 2 ? 'S' : undefined

/**
 * @param {{ essences: any[], bases: any[], mods: any[], stats: any[] }} t game tables
 * @param {{ lines: (values: Record<string, any>) => string[] }} text stat_descriptions wordings
 * @param {(mod: any, statId: (k: number) => string) => Record<string, [number, number]>} modValues
 * @returns {Record<string, Array<[string[], string[]] | [string[], string[], 'P' | 'S']>>}
 */
export function essenceTips (t, text, modValues) {
  const statId = (/** @type {number} */ k) => t.stats[k].Id
  const unlink = (/** @type {string} */ s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')
  /** @type {Record<string, string[]>} */
  const lines = {}
  /** @type {Record<string, 'P' | 'S' | undefined>} */
  const affix = {}
  /** @type {Record<string, Array<[string[], string[]] | [string[], string[], 'P' | 'S']>>} */
  const out = {}
  for (const e of t.essences) {
    const name = t.bases[e.BaseItemTypesKey]?.Name
    if (!name || out[name]) continue
    /** @type {Record<string, string>} */
    const mods = {}
    for (const [slot, column] of SLOTS) {
      const k = e[column]
      if (k == null) continue
      const mod = t.mods[k]
      lines[mod.Id] ??= text.lines(modValues(mod, statId)).flatMap(l => unlink(l).split('\n'))
      affix[mod.Id] = affixOf(mod)
      mods[slot] = mod.Id
    }
    const g = grouped(mods, lines, affix)
    if (g.length) out[name] = g
  }
  return out
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const { modValues } = await import('../../scripts/game-data/mod-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [essences, bases, mods, stats] = await Promise.all([
    game.table('Essences'), game.table('BaseItemTypes', ['Name']), game.table('Mods'), game.table('Stats', ['Id'])
  ])
  const text = await statText(game, 'stat_descriptions')
  const out = essenceTips({ essences, bases, mods, stats }, text, modValues)
  fs.writeFileSync(OUT, JSON.stringify(Object.fromEntries(Object.entries(out).sort(([a], [b]) => a < b ? -1 : 1))))
  console.log(`essences.json: ${Object.keys(out).length} essences, patch ${game.version}`)
}
