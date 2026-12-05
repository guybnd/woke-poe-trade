// Writes src/web/woke/soul-cores/soul-cores.json: for each PoE 1 skill gem (and each
// transfigured version), the supports a Soul Core can imbue it with. From the
// game's own data files (scripts/game-data):
//
// - A support fits a skill the way the game links them: the support's
//   GrantedEffects.AllowedActiveSkillTypes / ExcludedActiveSkillTypes (postfix
//   lists with OR / AND / NOT entries) against the skill's ActiveSkillTypes,
//   plus its MinionActiveSkillTypes unless the support ignores minion types.
//   A support whose stats say "disable_skill_if_melee_attack" skips melee skills.
// - Colour: SkillGems.GemColour (1 red, 2 green, 3 blue). The twelve "bad"
//   outcomes (Disempower, Poverty...) are colour 4 with the low_max_level tag.
// - Never rolled (poewiki, Imbued gem): exceptional supports, supports that
//   grant a skill (grants_active_skill), awakened ones, and ones that never
//   drop (NEVER_DROP below). A support whose level 1 can't support a level 20
//   skill (local_support_gem_max_skill_level_requirement_to_support, Cast when
//   Damage Taken) never rolls on a level 20 gem either.
// - Only gems players can have: names in public/data/en/items.ndjson.
//
// The odds of each outcome are not in the game files (the server rolls them).
//
//   npm run soul-cores
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const OUT = join(here, '../src/web/woke/soul-cores/soul-cores.json')
const ITEMS = join(here, '../public/data/en/items.ndjson')

const COLOUR = { 1: 'r', 2: 'g', 3: 'b' }
// Supports that never drop, so never roll (poewiki, Imbued gem): the game files
// don't mark this. Block Chance Reduction and Elemental Penetration are drop
// restricted, Earthbreaker only comes from an item, Item Quantity is retired.
// The test checks this against the gems a vendor or quest hands out.
export const NEVER_DROP = ['Block Chance Reduction Support', 'Elemental Penetration Support', 'Earthbreaker Support', 'Item Quantity Support']
const LEVEL_20_REQUIREMENT = 70
const SKIP_NAME = /^\[|^WIP\b|Royale|Playtest/
// Battle royale copies of gems share the real gem's name.
const ROYALE = /Royale/

/**
 * Whether a postfix list of skill types matches a skill's types. Plain lists
 * (no operators) mean "any of these"; what's left on the stack is OR'd.
 * @param {string[]} expr
 * @param {Set<string>} types
 */
export function matchTypes (expr, types) {
  if (!expr.length) return false
  const stack = []
  for (const t of expr) {
    if (t === 'AND' || t === 'OR') {
      if (stack.length < 2) return false
      const b = stack.pop(); const a = stack.pop()
      stack.push(t === 'AND' ? a && b : a || b)
    } else if (t === 'NOT') {
      if (!stack.length) return false
      stack.push(!stack.pop())
    } else stack.push(types.has(t))
  }
  return stack.some(Boolean)
}

/**
 * @param {{ allowed: string[], excluded: string[], ignoreMinion: boolean, notMelee: boolean }} support
 * @param {{ types: string[], minionTypes: string[] }} skill
 */
export function supports (support, skill) {
  if (support.notMelee && skill.types.includes('Melee')) return false
  const types = new Set(support.ignoreMinion ? skill.types : [...skill.types, ...skill.minionTypes])
  if (support.allowed.length && !matchTypes(support.allowed, types)) return false
  if (support.excluded.length && matchTypes(support.excluded, types)) return false
  return true
}

/** Every table row the build needs, by name, from an opened game. */
export async function readTables (game) {
  const [bases, skillGems, gemEffects, granted, active, types, tags, stats, statSets, perLevel] = await Promise.all([
    game.table('BaseItemTypes', ['Name']),
    game.table('SkillGems', ['BaseItemTypesKey', 'IsSupport', 'GemColour', 'GemVariants', 'RegularVariant', 'IsVaalVariant']),
    game.table('GemEffects', ['Name', 'GrantedEffect', 'GemTags']),
    game.table('GrantedEffects', ['Id', 'AllowedActiveSkillTypes', 'ExcludedActiveSkillTypes', 'IgnoreMinionTypes', 'ActiveSkill', 'StatSet1']),
    game.table('ActiveSkills', ['ActiveSkillTypes', 'MinionActiveSkillTypes']),
    game.table('ActiveSkillType', ['Id']),
    game.table('GemTags', ['Id']),
    game.table('Stats', ['Id']),
    game.table('GrantedEffectStatSets', ['ImplicitStats', 'ConstantStats', 'ConstantStatsValues']),
    game.table('GrantedEffectStatSetsPerLevel', ['StatSet', 'GemLevel', 'AdditionalStats', 'AdditionalStatsValues'])
  ])
  return { bases, skillGems, gemEffects, granted, active, types, tags, stats, statSets, perLevel }
}

/**
 * @param t tables from readTables
 * @param {Set<string>} released gem names players can have
 */
export function buildSoulCores (t, released) {
  const typeId = (i) => t.types[i]?.Id
  const statId = (i) => t.stats[i]?.Id
  const tagIds = (fx) => (fx.GemTags ?? []).map(i => t.tags[i]?.Id)
  // A stat's value at gem level 1 in a stat set (constant, else level 1's own).
  const level1 = new Map()
  for (const r of t.perLevel) if (r.GemLevel === 1) level1.set(r.StatSet, r)
  function statAt1 (setIdx, id) {
    const set = t.statSets[setIdx]
    if (!set) return null
    const c = (set.ConstantStats ?? []).findIndex(s => statId(s) === id)
    if (c >= 0) return set.ConstantStatsValues[c]
    const l = level1.get(setIdx)
    const a = (l?.AdditionalStats ?? []).findIndex(s => statId(s) === id)
    if (a >= 0) return l.AdditionalStatsValues[a]
    return (set.ImplicitStats ?? []).some(s => statId(s) === id) ? 1 : null
  }

  const supportsOut = []
  for (const gem of t.skillGems) {
    if (!gem.IsSupport || gem.RegularVariant != null) continue
    const name = t.bases[gem.BaseItemTypesKey]?.Name
    const fx = t.gemEffects[gem.GemVariants?.[0]]
    const ge = fx && t.granted[fx.GrantedEffect]
    if (!name || !ge || SKIP_NAME.test(name) || ROYALE.test(ge.Id)) continue
    const tg = tagIds(fx)
    const bad = gem.GemColour === 4 && tg.includes('low_max_level') && !tg.includes('exceptional')
    const colour = bad ? 'w' : COLOUR[gem.GemColour]
    if (!colour) continue
    if (!bad && (!released.has(name) || tg.includes('exceptional') || tg.includes('grants_active_skill') || NEVER_DROP.includes(name))) continue
    // The highest level requirement it supports at level 1: a level 20 skill
    // gem needs level 70 (Cast when Damage Taken stops at 40).
    const maxReq = statAt1(ge.StatSet1, 'local_support_gem_max_skill_level_requirement_to_support')
    if (maxReq != null && maxReq < LEVEL_20_REQUIREMENT) continue
    supportsOut.push({
      name,
      colour,
      bad,
      allowed: (ge.AllowedActiveSkillTypes ?? []).map(typeId),
      excluded: (ge.ExcludedActiveSkillTypes ?? []).map(typeId),
      ignoreMinion: !!ge.IgnoreMinionTypes,
      notMelee: statAt1(ge.StatSet1, 'disable_skill_if_melee_attack') != null
    })
  }
  supportsOut.sort((a, b) => a.name.localeCompare(b.name, 'en'))

  const skills = {}
  for (const gem of t.skillGems) {
    if (gem.IsSupport || gem.IsVaalVariant || !COLOUR[gem.GemColour]) continue
    const base = t.bases[gem.BaseItemTypesKey]?.Name
    for (const v of gem.GemVariants ?? []) {
      const fx = t.gemEffects[v]
      // The gem's own version has no name of its own: it's the base's.
      const name = fx && (fx.Name || base)
      if (!name || SKIP_NAME.test(name) || !released.has(name) || skills[name]) continue
      const ge = t.granted[fx.GrantedEffect]
      const skill = ge && t.active[ge.ActiveSkill]
      if (!skill || ROYALE.test(ge.Id)) continue
      const s = { types: (skill.ActiveSkillTypes ?? []).map(typeId), minionTypes: (skill.MinionActiveSkillTypes ?? []).map(typeId) }
      const fits = []
      supportsOut.forEach((sup, i) => { if (supports(sup, s)) fits.push(i) })
      if (fits.length) skills[name] = { c: COLOUR[gem.GemColour], s: fits }
    }
  }
  return {
    supports: supportsOut.map(s => ({ name: s.name, colour: s.colour, ...(s.bad ? { bad: true } : {}) })),
    skills
  }
}

export function releasedNames (ndjson) {
  const out = new Set()
  for (const line of ndjson.split('\n')) {
    if (!line.trim()) continue
    const it = JSON.parse(line)
    if (it.namespace === 'GEM') out.add(it.refName ?? it.name)
  }
  return out
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe1')
  const data = buildSoulCores(await readTables(game), releasedNames(readFileSync(ITEMS, 'utf8')))
  const n = Object.keys(data.skills).length
  const bad = data.supports.filter(s => s.bad).length
  if (n < 400 || bad !== 12) throw new Error(`${n} skills, ${bad} bad outcomes: the game's tables changed?`)
  writeFileSync(OUT, JSON.stringify({ patch: game.version, ...data }) + '\n')
  console.log(`patch ${game.version}: ${data.supports.length} supports (${bad} bad), ${n} skills -> ${OUT}`)
}
