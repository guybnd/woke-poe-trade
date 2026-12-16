// Builds public/data/poe2/gem-levels.json: each PoE 2 gem's numbers at levels
// 1, 5, 10, 15 and 20 (cost, cooldown, reservation, what it deals or does),
// its lines that never change, its quality line (and the Gemling's extra one,
// altQuality), and the supports GGG
// recommends for it. From the game's own files (scripts/game-data/poe2-gems.mjs),
// or with --repoe from RePoE's PoE 2 export of them
// (https://repoe-fork.github.io/poe2/skill_gems.min.json and skills.min.json).
// Ctrl+Space's gem cards (search/poe2/cards.ts) show it, as PoE 1's gem
// tooltips show their levels.
//
//   node scripts/build-poe2-gem-levels.mjs [--repoe]
//
// RePoE's export is cached in .poe2-repoe-cache/; delete it to read it again.
// RePoE's export has no Gemling quality lines (alt_quality_stats): a --repoe
// build leaves every altQuality out.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { wrapsOnto } from '../../scripts/game-data/poe2-gems.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/gem-levels.json')
const CACHE = join(RENDERER, '.poe2-repoe-cache')
const BASE = 'https://repoe-fork.github.io/poe2/'
// The app's own PoE 2 item data: only gems it knows.
const ITEMS = join(RENDERER, 'public/data/poe2/en/items.ndjson')
// Every level a gem goes to without corruption, for the level table.
export const LEVELS = Array.from({ length: 40 }, (_, i) => i + 1)

async function cached (file) {
  const path = join(CACHE, file)
  if (!existsSync(path)) {
    const res = await fetch(BASE + file, { signal: AbortSignal.timeout(300_000) })
    if (!res.ok) throw new Error(`${file}: ${res.status}`)
    mkdirSync(CACHE, { recursive: true })
    writeFileSync(path, await res.text())
  }
  return JSON.parse(readFileSync(path, 'utf8'))
}

// "[Fire|Fire] Damage" -> "Fire Damage". A text over several lines is several
// lines; empty ones are left out.
export function cleanLines (text) {
  return String(text).split('\n')
    .map(l => l
      .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2')
      .replace(/\[([^\]]+)\]/g, '$1')
      .replace(/\s+/g, ' ')
      .trim())
    .filter(Boolean)
}

// The quality line at 20% quality. The export gives each stat per 1% quality
// in thousandths (Fireball's 500 is +10% at 20%), then the game's display
// handlers apply in order. A line with a number the export leaves out is
// dropped; an unknown handler fails the build.
const HANDLERS = {
  negate: v => -v,
  divide_by_ten_1dp_if_required: v => v / 10,
  divide_by_one_hundred_2dp_if_required: v => v / 100,
  per_minute_to_per_second_2dp_if_required: v => v / 60,
  milliseconds_to_seconds: v => v / 1000,
  milliseconds_to_seconds_1dp: v => v / 1000,
  milliseconds_to_seconds_2dp_if_required: v => v / 1000
}
export function qualityLine (q) {
  if (!q?.stat) return null
  let missing = false
  const text = q.stat.replace(/\{([^}]+)\}/g, (m, inner) => {
    const [id, ...handlers] = inner.split('/')
    const per = q.stats?.[id]
    if (per == null) { missing = true; return m }
    let v = per * 20 / 1000
    for (const h of handlers) {
      const fn = HANDLERS[h]
      if (!fn) throw new Error(`quality handler "${h}" in "${q.stat}": add it to HANDLERS`)
      v = fn(v)
    }
    return String(Math.round(v * 100) / 100)
  })
  if (missing) return null
  // One line per stat (the game-file reader joins a stat's own wrapped lines
  // with a space), so "; " only goes between two stats ("Chains +2 times").
  const lines = cleanLines(text)
  if (!lines.length) return null
  const line = lines.join('; ')
  // "Limit 2 Summoned Raging Spirits" is what quality adds: "+2", or it reads
  // as the gem's own limit.
  if (!/[+-]\d|\b(increased|reduced|more|less|fewer|additional)\b/i.test(line)) return line.replace(/(\d+(?:\.\d+)?)/, '+$1')
  return line
}

// "ManaPercent": a share of the pool, "1% Mana".
const amount = (v, k) => /Percent$/.test(k) ? `${v}% ${k.replace(/Percent$/, '')}` : `${v} ${k}`
// "ManaPerMinute": shown per second, as the game does. Ward costs are left
// out: unchecked in game.
export function costText (costs) {
  const out = []
  for (const [k, v] of Object.entries(costs ?? {})) {
    const per = /^(\w+?)PerMinute$/.exec(k)
    if (per) {
      if (per[1] === 'Ward') continue
      out.push(`${amount(Math.round(v / 60 * 10) / 10, per[1])} per second`)
    } else if (k !== 'Ward') out.push(amount(v, k))
  }
  return out.join(', ')
}
const reserveText = (r) => Object.entries(r ?? {}).map(([k, v]) => `${v} ${k.charAt(0).toUpperCase()}${k.slice(1).replace(/_/g, ' ')}`).join(', ')

// The skill a gem is about: not the ammo or reservation stub some gems grant
// first (crossbow ammo, banners, Blink).
const STUB = /Reservation|Ammo/
export function mainSkill (gem, skills) {
  const granted = (gem.grants_skills ?? []).map(id => ({ id, s: skills[id] })).filter(x => x.s)
  return (granted.find(x => !STUB.test(x.id) && !x.s.is_support) ?? granted.find(x => !STUB.test(x.id)) ?? granted[0])?.s
}

// A set's lines, one per sentence: a sentence the game wrapped over two
// lines ("While Dual Wielding, both weapons Hit separately with 30%" / "less
// damage") is joined back into one. A second or third set's lines carry its
// label ("Explosion: ..."). With `same` off, a set's fixed lines that set 0
// already has word for word are left out: Viper Strike's Hidden set repeats
// all but its range, and shows only "Hidden: +0.8 metres to Melee Strike
// Range". Damage by level stays per set: Fireball's explosion dealing what
// the bolt deals is worth saying.
export function setLines (skill, pick, { same = true } = {}) {
  const out = []
  const sets = skill.stat_sets ?? []
  const first = new Set()
  sets.forEach((set, i) => {
    const t = pick(set)
    if (!t) return
    // "VolatileIce" -> "Volatile Ice".
    const label = i > 0 && typeof set.label?.[0] === 'string' ? set.label[0].replace(/([a-z])([A-Z])/g, '$1 $2') : ''
    const seen = new Set()
    for (const text of Object.values(t)) {
      const joined = []
      for (const line of cleanLines(text)) {
        if (joined.length && wrapsOnto(joined[joined.length - 1], line)) joined[joined.length - 1] += ' ' + line
        else joined.push(line)
      }
      for (const line of joined) {
        if (i === 0) first.add(line)
        // A Hidden set's copy of a line the gem shows anyway (Viper Strike,
        // Ice Nova) is left out at every level.
        else if ((!same || label === 'Hidden') && first.has(line)) continue
        if (seen.has(line)) continue
        seen.add(line)
        out.push(label ? `${label}: ${line}` : line)
      }
    }
  })
  return out
}

// A skill whose stat sets the game shows as tabs ("Slam", "Explosion" on
// Earthshatter): each set's own lines, fixed and by level, under the name its
// tab shows. Set 0 has no name when the game gives none: the tooltip calls it
// by the gem's name. A Hidden set is never a tab. None for a one-set skill.
// A set with its own Attack Damage (its BaseMultiplier, by level) or crit
// chance keeps them: the tooltip shows the picked tab's, as the game does.
export function gemTabs (skill) {
  const sets = (skill.stat_sets ?? []).map((set, i) => ({ set, i })).filter(({ set, i }) => i === 0 || set.label?.[0] !== 'Hidden')
  const one = set => ({ stat_sets: [set] })
  const tabs = sets.map(({ set, i }) => {
    const tab = {}
    const name = set.label?.[1] || (i ? String(set.label?.[0] ?? '').replace(/([a-z])([A-Z])/g, '$1 $2') : '')
    if (name) tab.name = name
    const still = setLines(one(set), s => s.static?.stat_text)
    if (still.length) tab.static = still
    const levels = {}
    for (const lvl of LEVELS) {
      const lines = setLines(one(set), s => s.per_level?.[lvl]?.stat_text)
      if (lines.length) levels[lvl] = lines
    }
    if (Object.keys(levels).length) tab.levels = levels
    const damage = {}
    for (const lvl of LEVELS) {
      const bm = set.per_level?.[lvl]?.base_multiplier
      if (bm) damage[lvl] = Math.round((100 + bm / 100) * 10) / 10
    }
    if (Object.keys(damage).length) tab.damage = damage
    const crit = set.static?.crit_chance
    if (crit) tab.crit = crit / 100
    return tab
  }).filter((t, n) => n === 0 || t.static || t.levels)
  return tabs.length > 1 ? tabs : null
}

// One gem per name: the plain skill or support gem over a unique's or an
// ascendancy's copy of it.
const SIDE = /Unique|Ascendancy|PlayerDefault/
export function readGems (gems, skills, known) {
  const names = new Map()
  for (const [id, g] of Object.entries(gems)) if (g.base_item?.display_name) names.set(g.base_item.id ?? id, g.base_item.display_name)
  const byName = new Map()
  for (const [id, g] of Object.entries(gems)) {
    const name = g.base_item?.display_name
    if (!name || g.base_item.release_state !== 'released' || !known.has(name)) continue
    const had = byName.get(name)
    if (!had || (SIDE.test(had.id) && !SIDE.test(id))) byName.set(name, { id, g })
  }
  const out = {}
  for (const [name, { g }] of byName) {
    const granted = (g.grants_skills ?? []).map(id => skills[id]).filter(Boolean)
    // A persistent buff whose own skill says nothing (Lingering Illusion,
    // Projected Mirage): the skill it spawns has the lines.
    const says = s => setLines(s, set => set.static?.stat_text).length || LEVELS.some(l => setLines(s, set => set.per_level?.[l]?.stat_text).length)
    const main = mainSkill(g, skills)
    const skill = main && !says(main) ? granted.find(s => s !== main && !s.is_support && says(s)) ?? main : main
    const entry = {}
    const supports = (g.recommended_supports ?? []).map(s => names.get(s)).filter(n => n && known.has(n))
    if (supports.length) entry.supports = [...new Set(supports)]
    if (skill) {
      if (skill.cast_time) entry.cast = skill.cast_time / 1000
      const crit = skill.stat_sets?.[0]?.static?.crit_chance
      if (crit) entry.crit = crit / 100
      // The quality line: the main skill's, else a stub's.
      for (const s of [skill, ...granted]) {
        const q = qualityLine(s.stat_sets?.[0]?.static?.quality_stats?.[0])
        if (q) { entry.quality = q; break }
      }
      // What quality also adds with the Gemling Legionnaire's Advanced
      // Thaumaturgy (the game's AltStats), the same way.
      for (const s of [skill, ...granted]) {
        const q = qualityLine(s.stat_sets?.[0]?.static?.alt_quality_stats?.[0])
        if (q) { entry.altQuality = q; break }
      }
      // A support that also grants a skill (Overchannel, Impending Doom), or a
      // skill that supports others (Projected Mirage): the support's lines
      // first, then the skill's.
      const support = granted.find(s => s.is_support && s !== skill)
      const still = [...(support ? setLines(support, set => set.static?.stat_text, { same: false }) : []), ...setLines(skill, set => set.static?.stat_text, { same: false })]
      if (still.length) entry.static = still
      // Its stat sets as the game's tabs, and the weapons it needs.
      const tabs = gemTabs(skill)
      if (tabs) entry.tabs = tabs
      if (skill.weapons?.length) entry.weapons = skill.weapons.flatMap(w => cleanLines(w))
      // A level at exactly 100% has no multiplier: it shows 100.
      // Set 0's, else the first set that has one (Rolling Slam's impacts).
      const dmgSet = [0, ...(skill.stat_sets ?? []).keys()].find(k => LEVELS.some(l => skill.stat_sets?.[k]?.per_level?.[l]?.base_multiplier))
      const anyDamage = dmgSet != null
      const levels = {}
      for (const lvl of LEVELS) {
        // Costs and reservations from whichever granted skill has them.
        const per = [skill, ...granted].map(s => s.per_level?.[lvl]).filter(Boolean)
        if (!per.length) continue
        const row = {}
        const cost = costText(per.find(p => p.costs && costText(p.costs))?.costs)
        if (cost) row.cost = cost
        const reserve = reserveText(per.find(p => p.reservations)?.reservations)
        if (reserve) row.reserve = reserve
        const cd = per.find(p => p.cooldown)?.cooldown
        if (cd) row.cooldown = cd / 1000
        const lines = setLines(skill, set => set.per_level?.[lvl]?.stat_text)
        // Attack damage and speed as % of base (the game's "Attack Damage: 60%
        // of base"), when not 100%.
        const bm = skill.stat_sets?.[dmgSet]?.per_level?.[lvl]?.base_multiplier
        if (anyDamage) row.damage = Math.round((100 + (bm ?? 0) / 100) * 10) / 10
        const sp = skill.per_level?.[lvl]?.attack_speed_multiplier
        if (sp) row.speed = 100 + sp
        if (lines.length) row.lines = lines
        levels[lvl] = row
      }
      // A gem whose levels all read the same (most supports) keeps none.
      const rows = Object.values(levels).map(r => JSON.stringify(r))
      if (rows.length > 1 && new Set(rows).size > 1) entry.levels = levels
    }
    // The character level each gem level needs (index = gem level). Every gem
    // gets one ([] or zeros: none), so after hoistRequires a gem with none is
    // known to use the shared table.
    if (g.required_levels) entry.requires = g.required_levels
    // Its Str, Dex, Int split in % (none: needs no attributes).
    if (g.attributes?.some(Boolean)) entry.attributes = g.attributes
    if (Object.keys(entry).length) out[name] = entry
  }
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)))
}

/**
 * Most gems share one level requirement table: it goes to the file's top
 * (requires), and a gem keeps its own only when it differs (so a gem entry
 * without requires uses the top one; one with none at all keeps its zeros).
 */
export function hoistRequires (gems) {
  const count = new Map()
  for (const g of Object.values(gems)) if (g.requires?.some(v => v > 1)) { const k = JSON.stringify(g.requires); count.set(k, (count.get(k) ?? 0) + 1) }
  const top = [...count].sort((a, b) => b[1] - a[1])[0]?.[0]
  const out = {}
  for (const [name, g] of Object.entries(gems)) {
    const { requires, ...rest } = g
    const own = requires && JSON.stringify(requires) !== top ? { ...rest, requires } : rest
    // A gem on the shared table stays listed (even with nothing else), so it
    // is told apart from a gem the file doesn't have.
    out[name] = own
  }
  return { requires: top ? JSON.parse(top) : undefined, gems: out }
}

async function main () {
  const known = new Set(readFileSync(ITEMS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'GEM').map(i => i.name))
  const repoe = process.argv.includes('--repoe')
  let src
  if (repoe) src = { gems: await cached('skill_gems.min.json'), skills: await cached('skills.min.json') }
  else {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    const { poe2Gems } = await import('../../scripts/game-data/poe2-gems.mjs')
    const game = await openGame('poe2')
    src = { ...await poe2Gems(game, LEVELS), version: game.version }
  }
  const { requires, gems } = hoistRequires(readGems(src.gems, src.skills, known))
  const n = Object.keys(gems).length
  if (n < 300) throw new Error(`only ${n} gems read: has the ${repoe ? 'export' : 'game data'} changed?`)
  const source = repoe ? `${BASE}skill_gems.min.json + skills.min.json` : `the game's skill gem tables (${src.version})`
  const body = Object.entries(gems).map(([k, v]) => `${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "${source}",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "levels": ${JSON.stringify(LEVELS)},\n${requires ? `  "requires": ${JSON.stringify(requires)},\n` : ''}  "gems": {\n    ${body}\n  }\n}\n`)
  console.log(`${n} gems, ${Object.values(gems).filter(g => g.levels).length} with levels, ${Object.values(gems).filter(g => g.supports).length} with supports -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
