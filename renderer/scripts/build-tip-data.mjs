// Builds the item tooltip data in public/data/tips (English only). Run it once
// a league, or after a patch adds items:
//
//   npm run tip-data -- Allflame              (a new patch: poe.ninja's text replaces the old)
//   npm run tip-data -- Allflame --add-only   (mid-league: only adds uniques the file lacks)
//
// Source: poe.ninja, for unique mods, flavour text and Foulborn variants,
// from the league given, then Standard for uniques it has no listing of.
// Gem, base and currency tooltips come from the game's own files instead:
// scripts/build-gem-tips.mjs and scripts/build-base-tips.mjs. Then run
// `npm run poe1-wiki-uniques`: it fills, from the wiki, the uniques poe.ninja
// leaves with only a name (random-mod jewels, unique maps, unlisted idols).
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/tips')
const LEAGUE = process.argv[2]

const UA = 'woke-poe-trade tip-data'
const UNIQUE_TYPES = ['UniqueArmour', 'UniqueWeapon', 'UniqueAccessory', 'UniqueFlask', 'UniqueJewel', 'UniqueMap', 'UniqueRelic', 'UniqueTincture', 'UniqueIdol']
async function getJson (url) {
  const res = await fetch(url, { headers: { 'User-Agent': UA } })
  if (!res.ok) throw new Error(`${res.status} from ${url}`)
  return res.json()
}

function appItems () {
  return readFileSync(join(RENDERER, 'public/data/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l))
}

async function ninjaUniques (league, byName = new Map()) {
  const seenBefore = new Set(byName.keys())
  for (const type of UNIQUE_TYPES) {
    const { lines } = await getJson(`https://poe.ninja/poe1/api/economy/stash/current/item/overview?league=${encodeURIComponent(league)}&type=${type}`)
    for (const l of lines) {
      if (seenBefore.has(l.name)) continue
      const row = {
        n: l.variant || undefined,
        l: l.levelRequired || undefined,
        i: (l.implicitModifiers ?? []).map(m => m.text),
        e: (l.explicitModifiers ?? []).map(m => m.text),
        m: (l.mutatedModifiers ?? []).map(m => m.text)
      }
      const entry = byName.get(l.name)
      if (!entry) byName.set(l.name, { b: l.baseType, f: l.flavourText || undefined, v: [row] })
      else if (!entry.v.some(r => r.n === row.n)) entry.v.push(row)
    }
    await new Promise(resolve => setTimeout(resolve, 500))
  }
  return byName
}

function compactUnique (entry) {
  const v = entry.v.map(r => ({
    ...(r.n ? { n: r.n } : {}),
    ...(r.l ? { l: r.l } : {}),
    ...(r.i.length ? { i: r.i } : {}),
    ...(r.e.length ? { e: r.e } : {}),
    ...(r.m.length ? { m: r.m } : {})
  }))
  return { b: entry.b, ...(entry.f ? { f: entry.f } : {}), v }
}

// Folds the file being replaced into a fresh poe.ninja build, in place.
// A unique the app knows that poe.ninja lists in neither league keeps its old
// text, so a rebuild never loses a tooltip. With addOnly (`--add-only`, for a
// mid-league top-up) every old entry wins: poe.ninja's ranges come from
// current listings and its mod lists are sometimes short, so a full rebuild is
// for a new patch only. New entries with no mod lines are dropped either way.
const hasMods = (entry) => entry?.v.some(r => r.i?.length || r.e?.length || r.m?.length)
export function mergeUniques (uniques, previous, appUniques, { addOnly = false } = {}) {
  for (const [name, entry] of Object.entries(uniques)) if (!hasMods(entry)) delete uniques[name]
  for (const [name, entry] of Object.entries(previous)) {
    // A top-up still fills an old entry that had no mod lines.
    if (addOnly ? !(uniques[name] && !hasMods(entry)) : !uniques[name] && appUniques.has(name)) uniques[name] = entry
  }
  return uniques
}

async function main () {
  if (!LEAGUE) throw new Error('Usage: npm run tip-data -- <league name> [--add-only], e.g. Allflame')
  const items = appItems()
  // ---- uniques ----
  const ninja = await ninjaUniques(LEAGUE)
  if (LEAGUE !== 'Standard') await ninjaUniques('Standard', ninja)
  const appUniques = new Set(items.filter(i => i.namespace === 'UNIQUE').map(i => i.name))

  const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a < b ? -1 : 1))
  const uniques = {}
  for (const [name, entry] of ninja) uniques[name] = compactUnique(entry)
  const prevFile = join(OUT, 'uniques.json')
  const previous = existsSync(prevFile) ? JSON.parse(readFileSync(prevFile, 'utf8')) : {}
  mergeUniques(uniques, previous, appUniques, { addOnly: process.argv.includes('--add-only') })

  mkdirSync(OUT, { recursive: true })
  const write = (file, data) => {
    const text = JSON.stringify(sorted(data))
    writeFileSync(join(OUT, file), text)
    console.log(`${file}: ${Object.keys(data).length} entries, ${(text.length / 1024).toFixed(0)} KB`)
  }
  write('uniques.json', uniques)
  console.log(`Uniques in the app with no text: ${[...appUniques].filter(n => !uniques[n]).join(', ') || 'none'}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) await main()
