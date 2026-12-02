// Builds the Pantheon table the Ctrl+Space search shows
// (public/data/pantheon-data.json, fetched when the palette opens, so it adds
// nothing to the JS bundle), from the game's own files. Run it once a league:
//   npm run pantheon-data              (patch from GGG's CDN)
//   npm run pantheon-data -- --steam <PoE folder>
// PantheonPanelLayout has each god, its souls' names and their powers (stats,
// worded by the game's stat_descriptions file); PantheonSouls has the map
// each upgrade soul is captured in, in the god's soul order.
// @ts-check
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const OUT = join(dirname(fileURLToPath(import.meta.url)), '../public/data/pantheon-data.json')

export const unlink = (/** @type {string} */ s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

/**
 * @typedef {{ name: string, lines: string[], map?: string }} Soul
 * @typedef {{ id: string, name: string, major: boolean, souls: Soul[] }} God
 */

/**
 * @param {{ layout: any[], souls: any[], areas: any[], stats: any[] }} t game tables
 * @param {{ lines: (values: Record<string, any>, opts?: { fileOrder?: boolean }) => string[] }} text stat_descriptions wordings
 * @returns {God[]}
 */
export function pantheons (t, text) {
  /** @type {God[]} */
  const gods = []
  t.layout.forEach((l, key) => {
    // Disabled rows are empty slots ("Minor God 1").
    if (l.IsDisabled) return
    // Upgrade souls' maps, in the god's soul order.
    const maps = t.souls.filter(s => s.PanelLayout === key).map(s => t.areas[s.WorldArea]?.Name)
    /** @type {Soul[]} */
    const souls = []
    for (let i = 1; i <= 4; i++) {
      const name = l[`GodName${i}`]
      if (!name) continue
      const keys = l[`Effect${i}_StatsKeys`] ?? []
      const values = Object.fromEntries(keys.map((/** @type {number} */ k, /** @type {number} */ j) => [t.stats[k].Id, l[`Effect${i}_Values`]?.[j] ?? 0]))
      // In the power's own stat order. The game breaks a long power over two
      // lines with a newline; it is one power. "[Blind|Blinded]" is a game
      // link: its shown text is "Blinded".
      const lines = text.lines(values).map(s => unlink(s).replace(/\s*\n\s*/g, ' '))
      const map = i > 1 ? maps[i - 2] : undefined
      souls.push({ name, lines, ...(map ? { map } : {}) })
    }
    if (!souls.length) return
    // "Soul of the Brine King" -> "The Brine King".
    const god = souls[0].name.replace(/^Soul of /, '')
    gods.push({ id: l.Id, name: god[0].toUpperCase() + god.slice(1), major: !!l.IsMajorGod, souls })
  })
  return gods
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [layout, souls, areas, stats] = await Promise.all([
    game.table('PantheonPanelLayout'), game.table('PantheonSouls'), game.table('WorldAreas', ['Id', 'Name']), game.table('Stats', ['Id'])
  ])
  const gods = pantheons({ layout, souls, areas, stats }, await statText(game, 'stat_descriptions'))
  if (gods.length < 10) throw new Error(`too few gods: ${gods.length}`)
  const empty = gods.flatMap(g => g.souls.filter(s => !s.lines.length).map(s => s.name))
  if (empty.length) throw new Error(`souls with no power text: ${empty.join('; ')}`)
  writeFileSync(OUT, JSON.stringify({ gods }) + '\n')
  console.log(`${gods.length} gods, ${gods.reduce((n, g) => n + g.souls.length - 1, 0)} upgrade souls, patch ${game.version} -> ${OUT}`)
  const noMap = gods.flatMap(g => g.souls.slice(1).filter(s => !s.map).map(s => s.name))
  if (noMap.length) console.log(`No map for: ${noMap.join('; ')}`)
}
