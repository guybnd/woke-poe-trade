// Builds public/data/poe2/maps.json: every PoE 2 endgame map (and unique map)
// with its boss fights, its special rules and its flavour line, from poe2db's
// Waystones page (https://poe2db.tw/us/Waystones). Ctrl+Space's map cards
// (search/poe2/maps.ts) read it. The area ids are the ones Client.txt logs
// ("MapBurialBog"), so a map joins your runs from Session story.
//
//   node scripts/build-poe2-maps.mjs
//
// The page is cached in .poe2-maps-cache/; delete it to read poe2db again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/maps.json')
const CACHE = join(RENDERER, '.poe2-maps-cache')
const AREAS = join(RENDERER, 'public/data/poe2/areas.json')
const UA = { 'User-Agent': 'Mozilla/5.0 (woke-poe-trade maps)' }

async function page (slug) {
  const file = join(CACHE, `${slug}.html`)
  if (existsSync(file)) return readFileSync(file, 'utf8')
  const res = await fetch(`https://poe2db.tw/us/${slug}`, { headers: UA, signal: AbortSignal.timeout(120_000) })
  if (!res.ok) throw new Error(`${slug}: ${res.status}`)
  const html = await res.text()
  if (!html.length) throw new Error(`${slug}: empty page`)
  mkdirSync(CACHE, { recursive: true })
  writeFileSync(file, html)
  return html
}

export function plain (html) {
  return html
    .replace(/<span class="ndash">[^<]*<\/span>/g, '-')
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&').replace(/&#39;/g, '\'').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/[—–]/g, '-')
    .replace(/\s+/g, ' ')
    .trim()
}

// One map per WorldAreas link: the divs after it up to its flavour line.
export function parseMaps (html) {
  const out = []
  const re = /<a class="WorldAreas" data-hover="\?s=Data%5CWorldAreas%2F([^"]+)" href="[^"]*">([^<]+)<\/a>(.*?)<div class="FlavourText">(.*?)<\/div>/gs
  for (const m of html.matchAll(re)) {
    const id = decodeURIComponent(m[1])
    // The endgame town and the like are on the page too.
    if (!/^Map/.test(id)) continue
    const map = { id, name: plain(m[2]) }
    const bosses = []
    const rules = []
    let rumour
    for (const d of m[3].matchAll(/<div( class="([^"]*)")?>(.*?)<\/div>/gs)) {
      const cls = d[2] ?? ''
      const inner = d[3]
      if (/^Boss Fights:/.test(plain(inner))) {
        for (const a of inner.matchAll(/<a [^>]*>([^<]+)<\/a>/g)) bosses.push(plain(a[1]))
      } else if (/^Island Rumours:/.test(plain(inner))) {
        rumour = plain(inner).replace(/^Island Rumours:\s*/, '')
      } else if (/implicitMod/.test(cls)) {
        // Developer notes ("map block ritual at boss area [1]") are greyed out.
        if (/class="secondary"/.test(inner)) continue
        const line = plain(inner)
        if (line) rules.push(line)
      }
    }
    if (bosses.length) map.bosses = bosses
    if (rules.length) map.rules = rules
    if (rumour) map.rumour = rumour
    const flavour = plain(m[4])
    if (flavour) map.flavour = flavour
    if (/^MapUnique/.test(id)) map.unique = true
    out.push(map)
  }
  return out
}

async function main () {
  const html = await page('Waystones')
  const maps = parseMaps(html)
  const seen = new Set()
  const list = maps.filter(m => !seen.has(m.id) && seen.add(m.id))
  if (list.length < 80) throw new Error(`only ${list.length} maps read: has the page changed?`)
  const areas = JSON.parse(readFileSync(AREAS, 'utf8')).areas
  // Maps in the area table the Waystones page leaves out: each from its own
  // page ("Boss Fights: Akthi, the Final Sting , Anundr, the Sandworm").
  for (const [id, a] of Object.entries(areas)) {
    if (a.kind !== 'map' || seen.has(id)) continue
    const html = await page(a.name.replace(/ /g, '_'))
    const map = { id, name: a.name }
    const links = /Boss Fights:(.*?)<\/(?:div|td|tr)>/s.exec(html)
    const bosses = links ? [...links[1].matchAll(/<a [^>]*>([^<]+)<\/a>/g)].map(x => plain(x[1])) : []
    if (bosses.length) map.bosses = bosses
    const flavour = /<div class="FlavourText">(.*?)<\/div>/s.exec(html)
    if (flavour && plain(flavour[1])) map.flavour = plain(flavour[1])
    seen.add(id)
    list.push(map)
    await new Promise(resolve => setTimeout(resolve, 1500))
  }
  // Mark the Precursor Towers from the area table.
  for (const m of list) if (areas[m.id]?.tower) m.tower = true
  list.sort((a, b) => a.name.localeCompare(b.name))
  const body = list.map(m => JSON.stringify(m)).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "poe2db.tw/us/Waystones",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "maps": [\n    ${body}\n  ]\n}\n`)
  console.log(`${list.length} maps, ${list.filter(m => m.unique).length} unique, ${list.filter(m => m.bosses).length} with a boss -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
