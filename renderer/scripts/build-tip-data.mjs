// Builds the item tooltip data in public/data/tips (English only). Run it once
// a league, or after a patch adds items:
//
//   npm run tip-data -- Allflame
//
// Source: poe.ninja, for unique mods, flavour text and Foulborn variants,
// from the league given, then Standard for uniques it has no listing of.
// Gem, base and currency tooltips come from the game's own files instead:
// scripts/build-gem-tips.mjs and scripts/build-base-tips.mjs.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/tips')
const LEAGUE = process.argv[2]
if (!LEAGUE) throw new Error('Usage: npm run tip-data -- <league name>, e.g. Allflame')

const UA = 'woke-poe-trade tip-data'
const UNIQUE_TYPES = ['UniqueArmour', 'UniqueWeapon', 'UniqueAccessory', 'UniqueFlask', 'UniqueJewel', 'UniqueMap', 'UniqueRelic', 'UniqueTincture']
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

async function main () {
  const items = appItems()
  // ---- uniques ----
  const ninja = await ninjaUniques(LEAGUE)
  if (LEAGUE !== 'Standard') await ninjaUniques('Standard', ninja)
  const appUniques = new Set(items.filter(i => i.namespace === 'UNIQUE').map(i => i.name))

  const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a < b ? -1 : 1))
  const uniques = {}
  for (const [name, entry] of ninja) uniques[name] = compactUnique(entry)

  mkdirSync(OUT, { recursive: true })
  const write = (file, data) => {
    const text = JSON.stringify(sorted(data))
    writeFileSync(join(OUT, file), text)
    console.log(`${file}: ${Object.keys(data).length} entries, ${(text.length / 1024).toFixed(0)} KB`)
  }
  write('uniques.json', uniques)
  console.log(`Uniques in the app with no text: ${[...appUniques].filter(n => !uniques[n]).join(', ') || 'none'}`)
}

await main()
