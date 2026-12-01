// Builds public/data/poe2/gem-levels.json: each PoE 2 gem's numbers at levels
// 1, 5, 10, 15 and 20 (cost, cooldown, reservation, what it deals or does),
// its lines that never change, its quality line, and the supports GGG
// recommends for it. From RePoE's PoE 2 export of the game data
// (https://repoe-fork.github.io/poe2/skill_gems.min.json and skills.min.json).
// Ctrl+Space's gem cards (search/poe2/cards.ts) show it, as PoE 1's gem
// tooltips show their levels.
//
//   node scripts/build-poe2-gem-levels.mjs
//
// The export is cached in .poe2-repoe-cache/; delete it to read it again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/gem-levels.json')
const CACHE = join(RENDERER, '.poe2-repoe-cache')
const BASE = 'https://repoe-fork.github.io/poe2/'
// The app's own PoE 2 item data: only gems it knows.
const ITEMS = join(RENDERER, 'public/data/poe2/en/items.ndjson')
export const LEVELS = [1, 5, 10, 15, 20]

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

// "[Fire|Fire] Damage" -> "Fire Damage", "{x}%" placeholders left out.
export function clean (text) {
  return text
    .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2')
    .replace(/\[([^\]]+)\]/g, '$1')
    .replace(/\s+/g, ' ')
    .trim()
}

// The quality line at 20% quality: the export gives each stat per 1% quality
// in thousandths ("number_of_chains": 100 is +2 chains at 20%). A line with a
// number the export leaves out is dropped.
export function qualityLine (q) {
  if (!q?.stat) return null
  let missing = false
  const text = q.stat.replace(/\{([^}/]+)(?:\/([^}]+))?\}/g, (m, id, handler) => {
    const per = q.stats?.[id]
    if (per == null) { missing = true; return m }
    let v = per * 20 / 1000
    if (handler && /milliseconds_to_seconds/.test(handler)) v /= 1000
    return String(Math.round(v * 100) / 100)
  })
  return missing ? null : clean(text)
}

const costText = (costs) => Object.entries(costs ?? {}).map(([k, v]) => `${v} ${k.replace(/([a-z])([A-Z])/g, '$1 $2')}`).join(', ')

function levelLines (skill, lvl) {
  const out = []
  for (const set of skill.stat_sets ?? []) {
    const t = set.per_level?.[lvl]?.stat_text
    if (t) for (const line of Object.values(t)) out.push(clean(line))
  }
  return [...new Set(out)]
}

function staticLines (skill) {
  const out = []
  for (const set of skill.stat_sets ?? []) {
    const t = set.static?.stat_text
    if (t) for (const line of Object.values(t)) out.push(clean(line))
  }
  return [...new Set(out)]
}

export function readGems (gems, skills, known) {
  const names = new Map()
  for (const [id, g] of Object.entries(gems)) if (g.base_item?.display_name) names.set(g.base_item.id ?? id, g.base_item.display_name)
  const out = {}
  for (const [id, g] of Object.entries(gems)) {
    const name = g.base_item?.display_name
    if (!name || g.base_item.release_state !== 'released' || !known.has(name) || out[name]) continue
    const skill = skills[g.grants_skills?.[0]]
    const entry = {}
    const supports = (g.recommended_supports ?? []).map(s => names.get(s)).filter(n => n && known.has(n))
    if (supports.length) entry.supports = [...new Set(supports)]
    if (skill) {
      if (skill.cast_time) entry.cast = skill.cast_time / 1000
      const crit = skill.stat_sets?.[0]?.static?.crit_chance
      if (crit) entry.crit = crit / 100
      const q = qualityLine(skill.stat_sets?.[0]?.static?.quality_stats?.[0])
      if (q) entry.quality = q
      const still = staticLines(skill)
      if (still.length) entry.static = still
      const levels = {}
      for (const lvl of LEVELS) {
        const p = skill.per_level?.[lvl]
        if (!p) continue
        const row = {}
        const cost = costText(p.costs)
        if (cost) row.cost = cost
        if (p.reservations) row.reserve = costText(Object.fromEntries(Object.entries(p.reservations).map(([k, v]) => [k.replace(/_/g, ' '), v])))
        if (p.cooldown) row.cooldown = p.cooldown / 1000
        const lines = levelLines(skill, lvl)
        if (lines.length) row.lines = lines
        if (Object.keys(row).length) levels[lvl] = row
      }
      // A gem whose levels all read the same (most supports) keeps none.
      const rows = Object.values(levels).map(r => JSON.stringify(r))
      if (rows.length > 1 && new Set(rows).size > 1) entry.levels = levels
    }
    if (Object.keys(entry).length) out[name] = entry
  }
  return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a.localeCompare(b)))
}

async function main () {
  const known = new Set(readFileSync(ITEMS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'GEM').map(i => i.name))
  const gems = readGems(await cached('skill_gems.min.json'), await cached('skills.min.json'), known)
  const n = Object.keys(gems).length
  if (n < 300) throw new Error(`only ${n} gems read: has the export changed?`)
  const body = Object.entries(gems).map(([k, v]) => `${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(',\n    ')
  writeFileSync(OUT, `{\n  "source": "${BASE}skill_gems.min.json + skills.min.json",\n  "built": "${new Date().toISOString().slice(0, 10)}",\n  "levels": ${JSON.stringify(LEVELS)},\n  "gems": {\n    ${body}\n  }\n}\n`)
  console.log(`${n} gems, ${Object.values(gems).filter(g => g.levels).length} with levels, ${Object.values(gems).filter(g => g.supports).length} with supports -> ${OUT}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
