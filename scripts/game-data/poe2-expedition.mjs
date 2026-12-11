// PoE 2's Expedition remnant mods and Logbook island mods from the game's own
// tables, in the shape of public/data/poe2/expedition-mods.json
// (renderer/scripts/build-poe2-expedition-mods.mjs writes it; Map mods'
// Expedition tab rates the remnant mods, map-mods/poe2/expedition.ts).
//
//   remnant: [{ lines: ['20% increased Pack size'], kind: 'S', id: 'ExpeditionRelicUpsidePackSize' }]
//   island: [{ lines: ['(25-50)% increased number of Expedition Explosives'] },
//            { lines: ['Area contains Medved, Feller of Heroes'], boss: 'Medved', level: 68 }]
//
// Where the game keeps them:
// - Remnant mods: Mods domain 29, worded by expedition_relic_stat_descriptions.
//   A prefix is the remnant's downside (monsters get stronger), a suffix its
//   upside. Each has one fixed value, so the lines keep their numbers.
// - Island mods: Mods domain 6 (area), generation type 23, worded by
//   map_stat_descriptions. The ones a Logbook rolls have spawn weight; the
//   rest of that kind are fixed parts of the biomes. The four boss lines have
//   none either: a Saga picks the boss, and its area level is the mod's level.
import { unmark, PREFIX, SUFFIX, domainOf } from './poe2-mods.mjs'
import { statText } from './stat-text.mjs'

const AREA = 6
const ISLAND = 23
const BOSS = /^ExpeditionLogbookMapExpeditionSagaContainsBoss/

// A line as the game shows it: markup off, including the relic files'
// "<enchanted>{{10%}}" emphasis.
const clean = l => unmark(l).replace(/<[^>]*>\{+([^}]*)\}+/g, '$1')

/** @param game openGame('poe2') */
export async function poe2Expedition (game) {
  if (game.game !== 'poe2') throw new Error('poe2Expedition: PoE 2 only')
  const [mods, stats, relicText, mapText] = await Promise.all([
    game.table('Mods', ['Id', 'Domain', 'Level', 'GenerationType', 'SpawnWeight_Values', ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(k => [`Stat${k}`, `Stat${k}Value`])]),
    game.table('Stats', ['Id']),
    statText(game, 'expedition_relic_stat_descriptions'),
    statText(game, 'map_stat_descriptions')
  ])
  function word (m, text) {
    const values = {}
    for (let k = 1; k <= 8; k++) if (m[`Stat${k}`] != null) values[stats[m[`Stat${k}`]].Id] = m[`Stat${k}Value`]
    return text.lines(values, { fileOrder: true }).flatMap(l => clean(l).split('\n')).map(l => l.trim()).filter(Boolean)
  }

  // Expedition relic (remnant) mods' domain: 29 up to 0.5, 31 from 1.0.
  const REMNANT = domainOf(mods, 'ExpeditionRelicDownsideAvoidDamage', 29)
  const remnant = []
  const seen = new Set()
  for (const m of mods) {
    if (m.Domain !== REMNANT || (m.GenerationType !== PREFIX && m.GenerationType !== SUFFIX)) continue
    const lines = word(m, relicText)
    const key = lines.join('\n')
    if (!lines.length || seen.has(key)) continue
    seen.add(key)
    remnant.push({ lines, kind: m.GenerationType === SUFFIX ? 'S' : 'P', id: m.Id })
  }

  const island = []
  const seenIsland = new Set()
  for (const m of mods) {
    if (m.Domain !== AREA || m.GenerationType !== ISLAND) continue
    const boss = BOSS.test(m.Id)
    if (!boss && !(m.SpawnWeight_Values ?? []).some(w => w > 0)) continue
    const lines = word(m, mapText)
    const key = lines.join('\n')
    if (!lines.length || seenIsland.has(key)) continue
    seenIsland.add(key)
    const name = boss && /^Area contains ([^,]+),/.exec(lines[0])?.[1]
    island.push({ lines, ...(name ? { boss: name, level: m.Level } : {}) })
  }
  // Upsides first, as the Expedition tab has always listed them.
  remnant.sort((a, b) => (a.kind === 'S' ? 0 : 1) - (b.kind === 'S' ? 0 : 1))
  return { remnant, island }
}
