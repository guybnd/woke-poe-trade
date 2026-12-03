// Builds public/data/poe2/expedition-mods.json: PoE 2's Expedition remnant mods
// and the modifiers a Logbook can give the islands it reveals. In 0.5 a Logbook
// is plain stackable currency ("Reveals an Ocean Biome on the Atlas"): it has
// no mods of its own, so Map mods rates the remnant mods you meet in the run,
// and the price check shows the ones you marked.
//
//   node scripts/build-poe2-expedition-mods.mjs            from the game's own tables
//                                                          (scripts/game-data/poe2-expedition.mjs)
//   node scripts/build-poe2-expedition-mods.mjs --poe2db   from poe2db.tw, as before:
//                                                          a fallback for launch day
//
// The build lists remnant mods whose lines left the file: a rating saved
// under one moves only if RENAMED_REMNANT_KEYS (map-mods/poe2/expedition.ts)
// names its new lines. poe2db pages are cached in .poe2-expedition-cache/.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/expedition-mods.json')
const CACHE = join(RENDERER, '.poe2-expedition-cache')
const UA = { 'User-Agent': 'Mozilla/5.0 (woke-poe-trade expedition-mods)' }

async function page (slug) {
  const file = join(CACHE, `${slug}.html`)
  if (existsSync(file)) return readFileSync(file, 'utf8')
  const res = await fetch(`https://poe2db.tw/us/${slug}`, { headers: UA, signal: AbortSignal.timeout(120_000) })
  if (!res.ok) throw new Error(`${slug}: ${res.status}`)
  const html = await res.text()
  if (!html.length) throw new Error(`${slug}: empty page`)
  mkdirSync(CACHE, { recursive: true })
  writeFileSync(file, html)
  await new Promise(resolve => setTimeout(resolve, 1500))
  return html
}

function plain (html) {
  return html
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<span class="ndash">[^<]*<\/span>/g, '-')
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&').replace(/&#39;/g, '\'').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/[—–]/g, '-')
    .split('\n').map(l => l.replace(/\s+/g, ' ').trim()).filter(Boolean)
}

function table (html, id) {
  const at = html.indexOf(`id="${id}"`)
  if (at < 0) throw new Error(`no ${id} table`)
  const seg = html.slice(at, html.indexOf('</table>', at))
  return [...seg.matchAll(/<tr[^>]*>(.*?)<\/tr>/gs)]
    .map(tr => [...tr[1].matchAll(/<td[^>]*>(.*?)<\/td>/gs)].map(m => m[1]))
    .filter(cells => cells.length >= 3)
}

// Remnant mods: Level | Prefix/Suffix | lines. A prefix is the remnant's
// downside (monsters get stronger), a suffix its upside. Each has one fixed
// value, so the lines keep their numbers, as the remnant shows them.
async function fromPoe2db () {
  const remnant = []
  const seen = new Set()
  for (const cells of table(await page('Expedition'), 'RemnantMod')) {
    const lines = plain(cells[2])
    if (!lines.length) continue
    const key = lines.join('\n')
    if (seen.has(key)) continue
    seen.add(key)
    const id = /Data%5CMods%2F(\w+)/.exec(cells[2])?.[1] ?? null
    remnant.push({ lines, kind: cells[1].includes('Suffix') ? 'S' : 'P', ...(id ? { id } : {}) })
  }

  // Logbook (island) mods: Level | Description | Weight. The four boss lines have
  // weight 0: the biome or a Saga picks the boss, they never roll.
  const island = []
  for (const cells of table(await page('Expedition_Logbook'), 'ExpeditionLogbookMod')) {
    const lines = plain(cells[1])
    if (!lines.length) continue
    const level = Number(plain(cells[0])[0]) || 1
    const boss = /^Area contains (Medved|Vorana|Uhtred|Olroth),/.exec(lines[0])?.[1]
    island.push({ lines, ...(boss ? { boss, level } : {}) })
  }

  return { remnant, island }
}

async function main () {
  let out
  if (process.argv.includes('--poe2db')) out = { v: 1, source: 'poe2db.tw', built: new Date().toISOString().slice(0, 10), ...await fromPoe2db() }
  else {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    const { poe2Expedition } = await import('../../scripts/game-data/poe2-expedition.mjs')
    const game = await openGame('poe2')
    out = { v: 1, source: `the game's tables (${game.version})`, built: new Date().toISOString().slice(0, 10), ...await poe2Expedition(game) }
  }
  if (out.remnant.length < 40 || out.island.length < 15) throw new Error(`too few mods: ${out.remnant.length} remnant, ${out.island.length} island: has the game data changed?`)
  const old = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  writeFileSync(OUT, JSON.stringify(out) + '\n')
  console.log(`${out.remnant.length} remnant mods, ${out.island.length} island mods -> ${OUT}`)
  // A remnant mod's rating is saved under its lines (remnantKey).
  const now = new Set(out.remnant.map(r => r.lines.join('\n')))
  const gone = (old?.remnant ?? []).map(r => r.lines.join('\n')).filter(k => !now.has(k))
  if (gone.length) console.log(`remnant mods no longer in the file (check RENAMED_REMNANT_KEYS in map-mods/poe2/expedition.ts) (${gone.length}):\n  ${gone.join('\n  ')}`)
}

main().catch(e => { console.error(e); process.exit(1) })
