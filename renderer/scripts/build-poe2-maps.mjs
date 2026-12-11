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

// "[DNT-UNUSED] Dog Trader": the game's placeholders, never met.
const realBoss = (name) => !/^\[/.test(name)

// The area ids a map name goes with, for a page that doesn't give the id
// (poe2db's links since December 2026). A name with several areas (the
// Precursor Towers) gives them one by one, in the last built file's order.
export function idsByName (areas, prevMaps = []) {
  const left = new Map()
  const add = (name, id) => {
    const ids = left.get(name) ?? []
    if (!ids.includes(id)) left.set(name, [...ids, id])
  }
  for (const m of prevMaps) for (const id of [m.id, ...m.alt ?? []]) if (areas[id]?.name === m.name) add(m.name, id)
  // Hideouts you can claim are on the page too: no map card.
  for (const [id, a] of Object.entries(areas)) if (/^Map/.test(id) && a.kind !== 'hideout') add(a.name, id)
  return name => {
    const [id, ...rest] = left.get(name) ?? []
    if (id) left.set(name, rest)
    return id
  }
}

// One map per WorldAreas link: the divs after it up to its flavour line.
export function parseMaps (html, idOf = () => undefined) {
  const out = []
  // Each map's block runs to the next map's link: a map with no flavour line
  // mustn't take its neighbour's.
  const re = /<a class="WorldAreas" data-hover="\?s=([^"]+)" href="[^"]*">([^<]+)<\/a>(.*?)(?=<a class="WorldAreas"|$)/gs
  for (const m of html.matchAll(re)) {
    // The id, where the link has it ("Data\\WorldAreas/MapAugury"); else by name.
    const id = /^Data%5CWorldAreas%2F(.+)$/.test(m[1]) ? decodeURIComponent(m[1]).replace(/^.*\//, '') : idOf(plain(m[2]))
    // The endgame town and the like are on the page too.
    if (!id || !/^Map/.test(id)) continue
    const map = { id, name: plain(m[2]) }
    const bosses = []
    const rules = []
    let rumour
    for (const d of m[3].matchAll(/<div( class="([^"]*)")?>(.*?)<\/div>/gs)) {
      const cls = d[2] ?? ''
      const inner = d[3]
      if (/^Boss Fights:/.test(plain(inner))) {
        for (const a of inner.matchAll(/<a [^>]*>([^<]+)<\/a>/g)) if (realBoss(plain(a[1]))) bosses.push(plain(a[1]))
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
    const fl = /<div class="FlavourText">(.*?)<\/div>/s.exec(m[3])
    const flavour = fl ? plain(fl[1]) : ''
    if (flavour) map.flavour = flavour
    if (/^MapUnique/.test(id)) map.unique = true
    out.push(map)
  }
  return out
}

export function mergeByName (list) {
  const byName = new Map()
  for (const m of list) {
    const had = byName.get(m.name)
    if (!had) { byName.set(m.name, { ...m }); continue }
    had.alt = [...had.alt ?? [], m.id]
    for (const k of ['bosses', 'rules']) {
      const all = [...new Set([...had[k] ?? [], ...m[k] ?? []])]
      if (all.length) had[k] = all
    }
    for (const k of ['rumour', 'flavour', 'tower']) if (had[k] == null && m[k] != null) had[k] = m[k]
  }
  return [...byName.values()]
}

async function main () {
  const html = await page('Waystones')
  const areas = JSON.parse(readFileSync(AREAS, 'utf8')).areas
  const prev = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')).maps : []
  const maps = parseMaps(html, idsByName(areas, prev))
  const seen = new Set()
  const list = maps.filter(m => !seen.has(m.id) && seen.add(m.id))
  if (list.length < 80) throw new Error(`only ${list.length} maps read: has the page changed?`)
  // Maps in the area table the Waystones page leaves out: each from its own
  // page ("Boss Fights: Akthi, the Final Sting , Anundr, the Sandworm").
  for (const [id, a] of Object.entries(areas)) {
    if (a.kind !== 'map' || seen.has(id)) continue
    const map = { id, name: a.name }
    let html
    try { html = await page(a.name.replace(/ /g, '_')) } catch (e) {
      // A map new in a patch has no poe2db page for a day or so: keep it, without bosses.
      if (!/: 404$/.test(e.message)) throw e
      const had = prev.find(p => p.id === id)?.bosses
      console.warn(`${a.name}: no poe2db page yet; listed ${had ? 'with its last bosses' : 'without bosses'}`)
      if (had) map.bosses = had
      seen.add(id)
      list.push(map)
      continue
    }
    const links = /Boss Fights:(.*?)<\/(?:div|td|tr)>/s.exec(html)
    const bosses = links ? [...links[1].matchAll(/<a [^>]*>([^<]+)<\/a>/g)].map(x => plain(x[1])).filter(realBoss) : []
    if (bosses.length) map.bosses = bosses
    const flavour = /<div class="FlavourText">(.*?)<\/div>/s.exec(html)
    if (flavour && plain(flavour[1])) map.flavour = plain(flavour[1])
    seen.add(id)
    list.push(map)
    await new Promise(resolve => setTimeout(resolve, 1500))
  }
  // Mark the Precursor Towers from the area table.
  for (const m of list) if (areas[m.id]?.tower) m.tower = true
  // One map per name: the biome copies of a map (5 Precursor Towers) are one
  // card, its area ids kept for your runs.
  const merged = mergeByName(list)
  list.length = 0
  list.push(...merged)
  list.sort((a, b) => a.name.localeCompare(b.name))
  const body = list.map(m => JSON.stringify(m)).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "poe2db.tw/us/Waystones",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "maps": [\n    ${body}\n  ]\n}\n`)
  console.log(`${list.length} maps, ${list.filter(m => m.unique).length} unique, ${list.filter(m => m.bosses).length} with a boss -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
