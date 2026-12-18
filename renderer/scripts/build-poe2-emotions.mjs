// Builds public/data/poe2/emotions.json: what each Liquid Emotion (Delirium's
// Distilled Emotions) does to a rare jewel in PoE 2, from the game's own
// LiquidEmotionOutcomes table. The Craft tool (web/woke/craft/poe2/emotions.ts)
// lists them under a rare jewel's card.
//
//   node scripts/build-poe2-emotions.mjs     (game files from GGG's patch servers)
//
// Each emotion removes a random modifier from a rare jewel and adds one
// crafted modifier, which depends on the jewel: Ruby, Emerald, Sapphire or
// Diamond. Basic emotions go on basic jewels, Ancient ones on Time-Lost jewels
// (their mods grant to passives in radius).
//
// Writes { v, source, built, emotions: [{ name, timeLost, adds: { Ruby: [[gen, name, text]], ... } }] }
//   gen 1 prefix, 2 suffix. An emotion with two entries for a colour adds one
//   or the other (Potent Liquid Contempt: one more prefix or one more suffix).
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { modText, sources } from './build-mod-tiers.mjs'

const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', 'public/data/poe2/emotions.json')
export const COLOURS = ['Ruby', 'Emerald', 'Sapphire', 'Diamond']

/**
 * @param raw poe2Mods(game): mods by id, stat_translations, radiusWording
 * @param rows the LiquidEmotionOutcomes table
 * @param modId Mods row index -> mod id
 * @param baseName BaseItemTypes row index -> item name
 */
export function buildEmotions (raw, rows, modId, baseName) {
  const translations = raw.stat_translations.map(t => ({ ...t, English: t.English.filter(e => !e.gem_quality) }))
  const src = sources({ stat_translations: translations, gems: {} })
  const textOf = m => {
    const text = modText(src, m.stats, [], { lines: true })
    const around = m.radius && raw.radiusWording[m.radius]
    return around && text ? text.split('\n').map(l => around.replace('{0}', l)).join('\n') : text
  }
  const emotions = []
  for (const r of rows) {
    const name = baseName(r.BaseItemType)
    if (!name) continue
    const adds = {}
    for (const c of COLOURS) {
      const list = []
      for (const [gen, col] of [[1, `${c}Prefix`], [2, `${c}Suffix`]]) {
        if (r[col] == null) continue
        const m = raw.mods[modId(r[col])]
        const text = m && textOf(m)
        if (!text) throw new Error(`${name}: no text for its ${col} mod ${modId(r[col])}`)
        list.push([gen, m.name, text, (m.families ?? []).join('+')])
      }
      if (list.length) adds[c] = list
    }
    emotions.push({ name, timeLost: Boolean(r.RadiusJewel), adds })
  }
  return emotions
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Mods } = await import('../../scripts/game-data/poe2-mods.mjs')
  const game = await openGame('poe2')
  const [raw, rows, mods, bases] = await Promise.all([
    poe2Mods(game),
    game.table('LiquidEmotionOutcomes'),
    game.table('Mods', ['Id']),
    game.table('BaseItemTypes', ['Name'])
  ])
  const emotions = buildEmotions(raw, rows, i => mods[i]?.Id, i => bases[i]?.Name)
  if (emotions.length < 20) throw new Error(`only ${emotions.length} emotions: the game data changed shape?`)
  const previous = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  if (previous) console.log(`emotions: ${previous.emotions.length} -> ${emotions.length}`)
  const out = JSON.stringify({ v: 1, source: `game files ${game.version} (scripts/game-data), LiquidEmotionOutcomes`, built: new Date().toISOString().slice(0, 10), emotions })
  writeFileSync(OUT, out)
  console.log(`${emotions.length} emotions, ${out.length} bytes -> ${OUT}`)
}
