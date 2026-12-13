// Builds testing/fixtures/unique-mod-lines/<game>.json: the lines of every
// unique mod in the game's own files (Mods rows of the unique generation type,
// worded by stat_descriptions), for test/woke/unique-mod-sweep.test.ts. That
// test reads each line the way a price check does and fails on any the trade
// site has a stat for that we don't read, so a new league's unique lines are
// checked all at once instead of one "Not recognized modifier" at a time.
//
// Also saves the trade site's explicit stat texts beside them (trade-<game>.json):
// the test needs the list the lines were checked against.
//
//   node scripts/build-unique-mod-lines.mjs poe2|poe1|all
//
// Reads the game's files through scripts/game-data (`npm ci --prefix scripts/game-data`
// once; GAME_DATA_SOURCE=steam to read the Steam install).
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { openGame } from '../../scripts/game-data/game-data.mjs'
import { statText } from '../../scripts/game-data/stat-text.mjs'
import { unmark } from '../../scripts/game-data/poe2-mods.mjs'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../..')
const OUT = path.join(ROOT, 'testing/fixtures/unique-mod-lines')
const UA = 'woke-poe-trade data check (github.com/guybnd/woke-poe-trade)'
const UNIQUE = 3 // Mods.GenerationType

// Mods that sit on gear, flasks/charms and jewels, by a mod known to be in
// each domain (the numbers move between patches). Unique maps, waystones and
// area mods are another kind of line, read by Map mods.
const DOMAIN_OF = {
  poe1: ['StrengthUniqueRing2', 'FlaskIncreasedRecoverySpeedUniqueFlask3', 'DexterityUniqueJewel8'],
  poe2: ['UniqueNearbyAlliesAddedPhysicalDamage1', 'UniqueFlaskChargesAddedPercent1', 'UniqueJewelRadiusMana']
}
// Unique mod ids the game marks as not in use.
const UNUSED = /UNUSED|DNT/i

async function build (gameId) {
  const game = await openGame(gameId)
  const poe2 = gameId === 'poe2'
  const statCols = [1, 2, 3, 4, 5, 6, 7, 8].flatMap(k => poe2 ? [`Stat${k}`, `Stat${k}Value`] : [`StatsKey${k}`, `Stat${k}Min`, `Stat${k}Max`])
  const [mods, stats, text] = await Promise.all([
    game.table('Mods', ['Id', 'Domain', 'GenerationType', ...statCols]),
    game.table('Stats', ['Id']),
    statText(game, 'stat_descriptions')
  ])
  const poe1Ids = poe2 ? new Set((await (await openGame('poe1')).table('Mods', ['Id'])).map(m => m.Id)) : null
  const domains = new Set()
  for (const id of DOMAIN_OF[gameId]) {
    const m = mods.find(m => m.Id === id)
    if (!m) throw new Error(`${gameId}: no mod ${id} to find its domain by`)
    domains.add(m.Domain)
  }
  const seen = new Set()
  const out = []
  let unworded = 0
  for (const m of mods) {
    if (m.GenerationType !== UNIQUE || !domains.has(m.Domain) || UNUSED.test(m.Id)) continue
    // PoE 1 has Unique anywhere in the name, and its other unique-type rows are
    // monster and league mods. PoE 2 names its unique mods Unique..., with a few
    // new ones ...Unique (Greentusk's GreentuskUnique); its ...Unique rows that
    // PoE 1 also has are leftovers no 1.0 unique carries.
    if (poe2 ? !(m.Id.startsWith('Unique') || (/Unique\d*$/.test(m.Id) && !poe1Ids.has(m.Id))) : !m.Id.includes('Unique')) continue
    const values = {}
    for (let k = 1; k <= 8; k++) {
      const key = poe2 ? m[`Stat${k}`] : m[`StatsKey${k}`]
      if (key == null) continue
      const [a, b] = poe2 ? m[`Stat${k}Value`] : [m[`Stat${k}Min`], m[`Stat${k}Max`]]
      values[stats[key].Id] = [Math.min(a, b), Math.max(a, b)]
    }
    let lines
    // A wording that names a thing by its number (a Conqueror's jewel's
    // Affinity, Headhunter's monster mod) has no handler: the game shows a name.
    // A wording with a break in it ("...Off-hand\n Hits do not...") shows as
    // separate lines in the copy.
    try { lines = text.lines(values, { fileOrder: true }).map(unmark).flatMap(l => l.split('\n').map(p => p.trim())) } catch { unworded++; continue }
    // A line that is only a number is an option stat's value with no words.
    lines = lines.filter(l => !/^[\d.()+-]+$/.test(l))
    if (!lines.length) continue
    const key = lines.join('\n')
    if (seen.has(key)) continue
    seen.add(key)
    out.push({ id: m.Id, lines })
  }
  fs.mkdirSync(OUT, { recursive: true })
  fs.writeFileSync(path.join(OUT, `${gameId}.json`), '[\n' + out.map(o => JSON.stringify(o)).join(',\n') + '\n]\n')

  const res = await fetch(`https://www.pathofexile.com/api/${poe2 ? 'trade2' : 'trade'}/data/stats`, { headers: { 'User-Agent': UA }, signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`trade stats: ${res.status}`)
  const groups = (await res.json()).result
  const explicit = groups.find(g => g.id === 'explicit').entries.map(e => [e.id, e.text])
  fs.writeFileSync(path.join(OUT, `trade-${gameId}.json`), '[\n' + explicit.map(e => JSON.stringify(e)).join(',\n') + '\n]\n')
  console.log(`${gameId}: ${out.length} unique mods (${unworded} named by number left out), ${explicit.length} trade explicit stats`)
}

const which = process.argv[2]
if (!['poe1', 'poe2', 'all'].includes(which)) throw new Error('Usage: node scripts/build-unique-mod-lines.mjs poe1|poe2|all')
for (const g of which === 'all' ? ['poe1', 'poe2'] : [which]) await build(g)
