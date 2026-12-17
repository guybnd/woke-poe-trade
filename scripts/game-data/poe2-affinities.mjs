// Writes renderer/public/data/poe2/affinities.json: every Affinity that
// Pale Sovereign's Demand (PoE 2's unique Diamond) can grant, from the game's
// own tables (Affinities, AffinityTiers, AffinityTypes) and its stat
// descriptions, worded as the game words them.
//
//   node scripts/game-data/poe2-affinities.mjs        (from the repo root)
//
// A jewel rolls 1 Lesser, 1 Moderate and 0 or 1 Greater. Each Affinity has one
// tag; its bonus lines unlock with the number of equipped items that carry
// that tag (AffinityTypes.ItemCountStat), Lesser 3 lines, Moderate 5, Greater 7.
import fs from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { openGame } from './game-data.mjs'
import { statText } from './stat-text.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
const OUT = path.join(REPO, 'renderer/public/data/poe2/affinities.json')

// The game's tier ids; the item text says Moderate for Medium.
const TIER = { Lesser: 'Lesser', Medium: 'Moderate', Greater: 'Greater' }
// Tag ids as the tool shows them.
const TAG = { energy_shield: 'Energy Shield' }
const tagName = id => TAG[id] ?? id[0].toUpperCase() + id.slice(1)
// Stats the stat description files don't word (1.0.0.5): written as the
// game's tooltip words them.
const UNWORDED = { 'attack_speed_+%_while_totem_active': v => `${v}% increased Attack Speed while you have a Totem` }
// "[Resistances|Fire Resistance]" -> "Fire Resistance", "[Fire]" -> "Fire".
const plain = s => s.replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2').replace(/\[([^\]]+)\]/g, '$1')

const game = await openGame('poe2')
const [aff, tiers, types, stats, tags] = await Promise.all([
  game.table('Affinities', ['AffinityTier', 'Key', 'Id', 'AffinityType', ...[1, 2, 3, 4, 5, 6, 7].flatMap(k => [`Stat${k}`, `Value${k}`])]),
  game.table('AffinityTiers', ['Id', 'BonusCount']),
  game.table('AffinityTypes', ['Tag']),
  game.table('Stats', ['Id']),
  game.table('Tags', ['Id'])
])
const text = await statText(game, 'stat_descriptions')

const missing = []
const list = aff.map(a => {
  const tier = TIER[tiers[a.AffinityTier]?.Id]
  const name = a.Id.replace(/^(Lesser|Moderate|Medium|Greater) /, '').replace(/ Affinity$/, '')
  const lines = []
  for (let k = 1; k <= 7; k++) {
    const stat = a[`Stat${k}`] == null ? null : stats[a[`Stat${k}`]]?.Id
    if (!stat) continue
    const v = a[`Value${k}`]
    const worded = text.lines({ [stat]: v })
    if (worded.length) lines.push(...worded.map(plain))
    else if (UNWORDED[stat]) lines.push(UNWORDED[stat](v))
    else missing.push(`${a.Id}: ${stat}`)
  }
  return { tier, name, tag: tagName(tags[types[a.AffinityType]?.Tag]?.Id ?? '?'), lines }
})
if (missing.length) throw new Error(`No wording for:\n${missing.join('\n')}`)
const bad = list.filter(a => !a.tier || a.tag === '?')
if (bad.length) throw new Error(`Unknown tier or tag: ${bad.map(a => a.name).join(', ')}`)

const file = {
  built: `PoE 2 ${game.version}, scripts/game-data/poe2-affinities.mjs`,
  tiers: tiers.map(t => ({ tier: TIER[t.Id], lines: t.BonusCount })),
  list
}
await fs.writeFile(OUT, JSON.stringify(file, null, 1) + '\n')
console.log(`${list.length} Affinities (${file.tiers.map(t => `${list.filter(a => a.tier === t.tier).length} ${t.tier}`).join(', ')}) -> ${path.relative(REPO, OUT)}`)
