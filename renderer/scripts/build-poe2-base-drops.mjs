// Builds public/data/poe2/base-drops.json: the item level each PoE 2 gear base
// starts dropping at, from the game's BaseItemTypes.DropLevel
// (scripts/game-data/poe2-sources.mjs), or with --repoe from RePoE's PoE 2
// export of it (https://repoe-fork.github.io/poe2/base_items.min.json, drop_level).
// Ctrl+Space's base cards (search/poe2/cards.ts) show it, as PoE 1's base
// tooltips do. Also what a base needs (reqs: [level, str, dex, int]) and its
// implicit lines (implicits, from the game files only: RePoE's export has no
// mod text), for the base tooltip (ui/tooltip/poe2/tip.ts).
//
//   node scripts/build-poe2-base-drops.mjs [--repoe]
//
// RePoE's export is cached in .poe2-repoe-cache/; delete it to read it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { openPoe2Sources } from '../../scripts/game-data/poe2-sources.mjs'
import { plain } from '../../scripts/game-data/poe2-item-text.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/base-drops.json')
const CACHE = join(RENDERER, '.poe2-repoe-cache')
const URL = 'https://repoe-fork.github.io/poe2/base_items.min.json'
// Not gear a player looks up.
const SKIP = new Set(['HiddenItem', 'FishingRod'])
// The app's own PoE 2 item data: only bases it knows (the game files carry
// bases that aren't in the game yet).
const ITEMS = join(RENDERER, 'public/data/poe2/en/items.ndjson')

async function bases () {
  const file = join(CACHE, 'base_items.min.json')
  if (!existsSync(file)) {
    const res = await fetch(URL, { signal: AbortSignal.timeout(180_000) })
    if (!res.ok) throw new Error(`base items: ${res.status}`)
    mkdirSync(CACHE, { recursive: true })
    writeFileSync(file, await res.text())
  }
  return JSON.parse(readFileSync(file, 'utf8'))
}

const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a.localeCompare(b)))

// mods: the game's mods by id with their text (poe2-sources.mjs); without
// them no implicits are read.
export function readBases (all, known, mods) {
  const drops = {}
  const reqs = {}
  const implicits = {}
  const weapons = {}
  for (const b of Object.values(all)) {
    // "[DNT] Aged Axe": placeholders the game never drops. Flasks and charms
    // are their own domain (the levelling flask sizes read their levels).
    if ((b.domain !== 'item' && b.domain !== 'flask') || b.release_state !== 'released' || !b.drop_level || !b.name || /^\[/.test(b.name) || SKIP.has(b.item_class) || !known.has(b.name)) continue
    // A name on two bases: the lower level, and that base's needs and implicits.
    if (drops[b.name] != null && b.drop_level >= drops[b.name]) continue
    drops[b.name] = b.drop_level
    const r = b.requirements
    if (r && (r.level > 1 || r.strength || r.dexterity || r.intelligence)) reqs[b.name] = [r.level ?? 0, r.strength ?? 0, r.dexterity ?? 0, r.intelligence ?? 0]
    else delete reqs[b.name]
    // Lines a mod with no words (a hidden one) leaves out.
    const lines = mods ? (b.implicits ?? []).flatMap(id => mods[id]?.text ? mods[id].text.split('\n').map(plain).filter(Boolean) : []) : []
    if (lines.length) implicits[b.name] = lines
    else delete implicits[b.name]
    // A weapon's base numbers: [physical min, max, attack time (ms), crit (hundredths
    // of a %)], then { fire: [min, max], ... } when a hidden implicit makes part of
    // its base damage elemental or chaos (Molten Hammer: half is fire) or adds some.
    const p = b.properties ?? {}
    if (p.attack_time) {
      const [lo, hi] = [p.physical_damage_min ?? 0, p.physical_damage_max ?? 0]
      const ele = mods ? splitOf((b.implicits ?? []).flatMap(id => mods[id]?.stats ?? []), lo, hi) : {}
      const phys = Object.values(ele).reduce(([a, z], e) => [a - (e.of?.[0] ?? 0), z - (e.of?.[1] ?? 0)], [lo, hi])
      const out = Object.fromEntries(Object.entries(ele).map(([k, e]) => [k, [e.min, e.max]]))
      weapons[b.name] = [Math.max(0, phys[0]), Math.max(0, phys[1]), p.attack_time, p.critical_strike_chance ?? 0, ...(Object.keys(out).length ? [out] : [])]
    } else Reflect.deleteProperty(weapons, b.name)
  }
  return { drops: sorted(drops), reqs: sorted(reqs), implicits: sorted(implicits), weapons: sorted(weapons) }
}

// The hidden implicits that turn part of a weapon's base damage into another
// type (local_weapon_implicit_hidden_%_base_damage_is_fire) or add some
// (..._hidden_added_minimum_lightning_damage). of: the physical it takes.
export function splitOf (stats, lo, hi) {
  const out = {}
  for (const st of stats) {
    let m = /^local_weapon_implicit_hidden_%_base_damage_is_(\w+)$/.exec(st.id)
    if (m) {
      const e = [Math.round(lo * st.max / 100), Math.round(hi * st.max / 100)]
      out[m[1]] = { min: (out[m[1]]?.min ?? 0) + e[0], max: (out[m[1]]?.max ?? 0) + e[1], of: e }
      continue
    }
    m = /^local_weapon_implicit_hidden_added_(minimum|maximum)_(\w+)_damage$/.exec(st.id)
    if (m) {
      const e = out[m[2]] ??= { min: 0, max: 0, of: [0, 0] }
      e[m[1] === 'minimum' ? 'min' : 'max'] += st.max
    }
  }
  return out
}

export const readDrops = (all, known) => readBases(all, known).drops

async function main () {
  const known = new Set(readFileSync(ITEMS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'ITEM').map(i => i.name))
  const repoe = process.argv.includes('--repoe')
  const src = repoe ? null : await openPoe2Sources()
  const { drops, reqs, implicits, weapons } = readBases(repoe ? await bases() : src.baseItems, known, src?.mods)
  const n = Object.keys(drops).length
  if (n < 500) throw new Error(`only ${n} bases read: has the export changed?`)
  if (Object.keys(reqs).length < n / 2) throw new Error(`only ${Object.keys(reqs).length} of ${n} bases have requirements: has the export changed?`)
  const source = repoe ? `${URL} (drop_level, requirements, weapon properties)` : "the game's BaseItemTypes (DropLevel, Implicit_Mods), AttributeRequirements and WeaponTypes"
  writeFileSync(OUT, `{\n  "source": "${source}",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "drops": ${JSON.stringify(drops)},\n  "reqs": ${JSON.stringify(reqs)},\n  "implicits": ${JSON.stringify(implicits)},\n  "weapons": ${JSON.stringify(weapons)}\n}\n`)
  console.log(`${n} bases, ${Object.keys(reqs).length} with requirements, ${Object.keys(implicits).length} with implicits -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
