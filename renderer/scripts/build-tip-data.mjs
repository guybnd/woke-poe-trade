// Builds the item tooltip data in public/data/tips (English only). Run it once
// a league, or after a patch adds items:
//
//   npm run tip-data -- Allflame
//
// Sources:
//   poe.ninja       unique mods, flavour text and Foulborn variants, from the
//                   league given, then Standard for uniques it has no listing of
//   RePoE           currency, card, scarab and essence text; base item
//                   stats (repoe-fork.github.io)
//   Path of Building  tattoo effects, which RePoE leaves blank
// Gem tooltips (gems.json) come from the game's own files instead:
// scripts/build-gem-tips.mjs.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/tips')
const LEAGUE = process.argv[2]
if (!LEAGUE) throw new Error('Usage: npm run tip-data -- <league name>, e.g. Allflame')

const UA = 'woke-poe-trade tip-data'
const TATTOOS = 'https://raw.githubusercontent.com/PathOfBuildingCommunity/PathOfBuilding/dev/src/Data/TattooPassives.lua'
const UNIQUE_TYPES = ['UniqueArmour', 'UniqueWeapon', 'UniqueAccessory', 'UniqueFlask', 'UniqueJewel', 'UniqueMap', 'UniqueRelic', 'UniqueTincture']
async function getJson (url) {
  const res = await fetch(url, { headers: { 'User-Agent': UA } })
  if (!res.ok) throw new Error(`${res.status} from ${url}`)
  return res.json()
}

// RePoE's "[Keyword|Shown text]" and "[Keyword]" links.
const unlink = (s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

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

// Path of Building's generated tattoo table: effect lines by tattoo name.
async function tattooEffects () {
  const res = await fetch(TATTOOS, { headers: { 'User-Agent': UA } })
  if (!res.ok) throw new Error(`${res.status} from ${TATTOOS}`)
  const lua = await res.text()
  const effects = new Map()
  for (const m of lua.matchAll(/\["dn"\] = "([^"]+)",[\s\S]*?\["sd"\] = \{([\s\S]*?)\n\t+\}/g)) {
    const lines = [...m[2].matchAll(/\] = "((?:[^"\\]|\\.)*)"/g)].map(l => l[1].replace(/\\(.)/g, '$1'))
    if (lines.length) effects.set(m[1], lines.join('\n'))
  }
  return effects
}

async function main () {
  const items = appItems()
  const repoeBases = await getJson('https://repoe-fork.github.io/base_items.min.json')
  const byBaseName = new Map()
  for (const b of Object.values(repoeBases)) {
    if (b.name && b.release_state !== 'unreleased' && !byBaseName.has(b.name)) byBaseName.set(b.name, b)
  }

  // ---- currency, cards and everything else that stacks ----
  const stackables = {}
  const bases = {}
  const effects = await tattooEffects()
  for (const i of items.filter(i => i.namespace === 'ITEM' || i.namespace === 'DIVINATION_CARD')) {
    const b = byBaseName.get(i.name)
    if (!b) continue
    const p = b.properties ?? {}
    if (p.description !== undefined || p.directions !== undefined || p.stack_size) {
      stackables[i.name] = {
        ...(p.description || effects.has(i.name) ? { d: unlink(p.description || effects.get(i.name)) } : {}),
        ...(p.directions ? { u: unlink(p.directions) } : {}),
        ...(p.stack_size ? { n: p.stack_size } : {})
      }
    } else {
      const { armour, evasion, energy_shield: es, ward } = p
      const req = b.requirements ?? {}
      bases[i.name] = {
        ...(armour ? { ar: [armour.min, armour.max] } : {}),
        ...(evasion ? { ev: [evasion.min, evasion.max] } : {}),
        ...(es ? { es: [es.min, es.max] } : {}),
        ...(ward ? { wd: [ward.min, ward.max] } : {}),
        ...(p.physical_damage_max ? { ph: [p.physical_damage_min, p.physical_damage_max] } : {}),
        ...(p.attack_time ? { at: p.attack_time } : {}),
        ...(p.critical_strike_chance ? { cr: p.critical_strike_chance } : {}),
        ...(req.level ? { l: req.level } : {}),
        ...(req.strength ? { s: req.strength } : {}),
        ...(req.dexterity ? { d: req.dexterity } : {}),
        ...(req.intelligence ? { i: req.intelligence } : {})
      }
    }
  }

  // Currency RePoE has no text for yet, from poedb by hand (tip-items-extra.json).
  const extra = JSON.parse(readFileSync(join(RENDERER, 'scripts/tip-items-extra.json'), 'utf8'))
  for (const [name, text] of Object.entries(extra)) stackables[name] ??= text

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
  write('items.json', stackables)
  write('bases.json', bases)
  console.log(`Uniques in the app with no text: ${[...appUniques].filter(n => !uniques[n]).join(', ') || 'none'}`)
  console.log(`Currency in the app with no text: ${items.filter(i => i.namespace === 'ITEM' && !i.craftable && i.name !== 'Viscera' && !stackables[i.name] && !bases[i.name]).map(i => i.name).join(', ') || 'none'}`)
}

await main()
