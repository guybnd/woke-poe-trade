// Builds public/data/tips/gems.json, the gem tooltips (English), from the
// game's own files: no third-party data. Run it after a patch:
//
//   node scripts/build-gem-tips.mjs [--steam "C:/.../Path of Exile"]
//
// Read through scripts/game-data (GGG's patch servers, or a Steam install):
//   SkillGems, GemEffects    a gem's colour, tags, attribute split and skill
//   GrantedEffects*          the skill: cast time, costs, required level and
//                            the stats at each level
//   ActiveSkills             the skill's description
//   ItemExperiencePerLevel   how far the gem levels
//   stat descriptions        the stats as the game words them, in the file the
//                            game picks for the skill (skillpopup_stat_filters.txt)
//
// Each gem: { c colour, s support, t tags, d description, cm cost multiplier,
// ct cast time, st lines at every level, q quality lines, lv per level
// { r required level, a attributes, c cost, x lines } }, levels 1 to the
// highest the gem reaches with experience, plus one (the corrupted level).
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { roundTo } from '../../scripts/game-data/stat-text.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/tips/gems.json')

// Attribute and internal tags the game doesn't list on a gem.
const HIDDEN_TAGS = new Set(['strength', 'dexterity', 'intelligence', 'default', 'exceptional', 'grants_active_skill', 'low_max_level', 'support_gem', 'active_skill'])
export const COLOURS = { 1: 'r', 2: 'g', 3: 'b', 4: 'w' }

// A gem's attribute requirement from its required level, by its split of
// that attribute (SkillGems' *RequirementPercent): round(level * a + b),
// none under 14. The game keeps this in code, not in its files: a and b are
// fitted to the requirements the game shows (PyPoE's poe1formula; they give
// every level of every 3.30 gem). A split not listed gives no requirement,
// with a warning (white gems' 33 and 34 need none).
export const ATTRIBUTE_FIT = {
  active: { 100: [2.1, 7.75], 75: [1.62, 6], 60: [1.325, 4.8], 40: [0.924, 3.2] },
  support: { 250: [3.39, 15], 100: [1.495, 6], 60: [0.945, 3.6], 40: [0.6575, 2.4] }
}
export function attribute (level, support, percent, warn = () => {}) {
  if (!percent || !level) return 0
  const fit = ATTRIBUTE_FIT[support ? 'support' : 'active'][percent]
  if (!fit) {
    if (percent !== 33 && percent !== 34) warn(`no attribute formula for a ${support ? 'support' : 'skill'} with ${percent}%`)
    return 0
  }
  // A half rounds to even (22.5 is 22), as the fit was made with.
  const req = roundTo(level * fit[0] + fit[1], 0)
  return req < 14 ? 0 : req
}

// "[Keyword|Shown text]" and "[Keyword]" links in the game's text.
export const unlink = (s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

/**
 * A level's stats, in the order the game lists them (damage first, then the
 * skill's fixed stats, the level's own, its flags). A stat in two places
 * (a base radius and a per level bonus) is their sum.
 */
export function levelStats (set, level, statId) {
  const v = {}
  const add = (key, n) => { const id = statId(key); v[id] = (v[id] ?? 0) + n }
  ;(level?.FloatStats ?? []).forEach((k, i) => add(k, level.BaseResolvedValues?.[i] ?? level.FloatStatsValues[i]))
  ;(set?.ConstantStats ?? []).forEach((k, i) => add(k, set.ConstantStatsValues[i]))
  ;(level?.AdditionalStats ?? []).forEach((k, i) => add(k, level.AdditionalStatsValues[i]))
  ;(set?.ImplicitStats ?? []).forEach(k => add(k, 1))
  ;(level?.AdditionalFlags ?? []).forEach(k => add(k, 1))
  return v
}

/** A level's cost as the game words it ("5 Mana, 3 Life"), '' for none. */
export function costText (level, costTypes) {
  return (level.CostAmounts ?? []).map((n, k) => {
    const type = costTypes[level.CostTypes[k]]
    return type.FormatText.replace(/^\[DNT\]\s*/, '').trim().replace('{0}', String(roundTo(n / (type.Divisor || 1), 2)))
  }).join(', ')
}

/** Rows by one column, then by a level: Map of key -> Map of level -> row. */
export function byLevel (rows, key, level) {
  const m = new Map()
  for (const r of rows) { if (!m.has(r[key])) m.set(r[key], new Map()); m.get(r[key]).set(r[level], r) }
  return m
}

// A gem's tags as its tooltip lists them.
export const tagNames = (keys, gemTags) => (keys ?? []).map(k => gemTags[k].Id).filter(tag => !HIDDEN_TAGS.has(tag))
  .map(tag => tag.replace(/_/g, ' ').replace(/\b\w/g, c => c.toUpperCase()))

/** The stat description file of an effect: a support's, its skill's own, or every skill's. */
export const textFile = (effect, skill, popup) => effect.IsSupport ? 'gem_stat_descriptions' : popup.get(skill?.Id) ?? 'skill_stat_descriptions'

/**
 * Which stat description file each skill's tooltip uses, by active skill id,
 * from the game's skillpopup_stat_filters.txt:
 *   arc "Metadata/StatDescriptions/beam_skill_stat_descriptions.csd"
 *   copy storm_rain_alt_x storm_rain     (a transfigured skill uses its base's)
 */
export function popupFiles (text) {
  const files = new Map()
  const copies = []
  for (const line of text.split('\n')) {
    const own = /^\s*(\S+)\s+"Metadata\/StatDescriptions\/([^"]+)\.csd"/.exec(line)
    if (own) files.set(own[1], own[2])
    const copy = /^\s*copy\s+(\S+)\s+(\S+)/.exec(line)
    if (copy) copies.push([copy[1], copy[2]])
  }
  // A copy may name a skill listed further down, or another copy.
  for (let changed = true; changed;) {
    changed = false
    for (const [to, from] of copies) if (!files.has(to) && files.has(from)) { files.set(to, files.get(from)); changed = true }
  }
  return files
}

/**
 * @param t the game's tables: skillGems, gemEffects, bases, effects,
 *   effectLevels (GrantedEffectsPerLevel), statSets, statSetLevels, stats,
 *   quality, activeSkills, costTypes, xp (ItemExperiencePerLevel)
 * @param textFor (file name) -> wordings() of that stat description file
 * @param popup Map of active skill id -> its stat description file
 * @param names the gem names to build (the app's GEM items), as a Set, or a
 *   Map to each gem's highest level: when two gems share a name (an old
 *   version of the skill left in the tables), the one with that level wins.
 * @param onGem (name, gem effect) for each gem built; a later call for a name replaces the one before.
 */
export function gemTips (t, textFor, popup, names, warn = (m) => console.warn(m), onGem = () => {}) {
  const statId = (k) => t.stats[k].Id
  const top = new Map()
  for (const r of t.xp) top.set(r.ItemExperienceType, Math.max(top.get(r.ItemExperienceType) ?? 0, r.ItemCurrentLevel))
  const effectLevels = byLevel(t.effectLevels, 'GrantedEffect', 'Level')
  const setLevels = byLevel(t.statSetLevels, 'StatSet', 'GemLevel')
  const warned = new Set()
  const once = (m) => { if (!warned.has(m)) { warned.add(m); warn(m) } }

  const gems = {}
  const fits = new Map()
  for (const sg of t.skillGems) {
    for (const v of sg.GemVariants ?? []) {
      const ge = t.gemEffects[v]
      // A transfigured gem has its own name; the plain one goes by its base's.
      const name = ge.Name || t.bases[sg.BaseItemTypesKey]?.Name
      if (!name || !names.has(name) || fits.get(name) || ge.GrantedEffect == null) continue
      const effect = t.effects[ge.GrantedEffect]
      const support = Boolean(effect.IsSupport)
      const skill = effect.ActiveSkill != null ? t.activeSkills[effect.ActiveSkill] : undefined
      const text = textFor(textFile(effect, skill, popup))
      const lines = (values, opts) => text.lines(values, opts).map(unlink)

      const max = top.get(sg.ItemExperienceType) ?? 1
      const want = names instanceof Map ? names.get(name) : undefined
      if (gems[name] && max !== want) continue
      fits.set(name, want == null || max === want)
      onGem(name, ge)
      const perLevel = effectLevels.get(ge.GrantedEffect) ?? new Map()
      const levels = []
      for (let l = 1; l <= max + 1 && perLevel.has(l); l++) levels.push(l)
      const set = t.statSets[effect.StatSet1]
      const statLevels = setLevels.get(effect.StatSet1) ?? new Map()
      const text1 = levels.map(l => lines(levelStats(set, statLevels.get(l), statId)))
      // Lines the same at every level show once, above the levels.
      const fixed = text1[0]?.filter(line => text1.every(ls => ls.includes(line))) ?? []

      const lv = {}
      levels.forEach((l, i) => {
        const p = perLevel.get(l)
        const r = Math.round(p.PlayerLevelReq)
        const a = {}
        for (const [k, pct] of [['s', sg.StrengthRequirementPercent], ['d', sg.DexterityRequirementPercent], ['i', sg.IntelligenceRequirementPercent]]) {
          const n = attribute(r, support, pct, once)
          if (n) a[k] = n
        }
        const cost = costText(p, t.costTypes)
        const x = text1[i].filter(line => !fixed.includes(line))
        lv[l] = {
          ...(r ? { r } : {}),
          ...(Object.keys(a).length ? { a } : {}),
          ...(cost ? { c: cost } : {}),
          ...(x.length ? { x } : {})
        }
      })

      // Quality, per 1% in thousandths. Only "#% increased" style lines have
      // a known scale (1000 is 1% a quality point); others use the stat's own
      // unit, such as milliseconds or tenths.
      const quality = t.quality.filter(q => q.GrantedEffectsKey === ge.GrantedEffect)
        .flatMap(q => (q.StatsKeys ?? []).map((k, i) => ({ id: statId(k), v: q.StatsValuesPermille[i] })))
        // The wording already fits the sign ("#% reduced" for a negative
        // value, "#% increased" for a negated one): keep the size only.
        .map(({ id, v }) => ({ t: lines({ [id]: v }, { quality: true })[0], v: [Math.abs(v)] }))
        .filter(q => q.t && /^[^#]*#% (increased|reduced|more|less) [^#]*$/.test(q.t))

      const multipliers = new Set(levels.map(l => perLevel.get(l).CostMultiplier))
      const description = !support && skill?.Description ? unlink(skill.Description) : undefined
      gems[name] = {
        c: COLOURS[sg.GemColour] ?? 'w',
        ...(support ? { s: 1 } : {}),
        t: tagNames(ge.GemTags, t.gemTags),
        ...(description ? { d: description } : {}),
        ...(support && multipliers.size === 1 && [...multipliers][0] ? { cm: [...multipliers][0] } : {}),
        ...(!support && effect.CastTime ? { ct: effect.CastTime } : {}),
        ...(fixed.length ? { st: fixed } : {}),
        ...(quality.length ? { q: quality } : {}),
        lv
      }
    }
  }
  return gems
}

/** What gemTips reads from the game: its tables, the wording of each stat description file, and the app's gem names. */
export async function readGemSource (game) {
  const [skillGems, gemEffects, bases, effects, effectLevels, statSets, statSetLevels, stats, quality, activeSkills, costTypes, xp, gemTags] = await Promise.all([
    game.table('SkillGems'),
    game.table('GemEffects', ['Name', 'GrantedEffect', 'GemTags']),
    game.table('BaseItemTypes', ['Name']),
    game.table('GrantedEffects', ['Id', 'IsSupport', 'ActiveSkill', 'CastTime', 'StatSet1']),
    game.table('GrantedEffectsPerLevel', ['GrantedEffect', 'Level', 'PlayerLevelReq', 'CostMultiplier', 'CostAmounts', 'CostTypes']),
    game.table('GrantedEffectStatSets', ['ImplicitStats', 'ConstantStats', 'ConstantStatsValues']),
    game.table('GrantedEffectStatSetsPerLevel', ['StatSet', 'GemLevel', 'BaseResolvedValues', 'AdditionalStatsValues', 'AdditionalFlags', 'FloatStats', 'AdditionalStats', 'FloatStatsValues']),
    game.table('Stats', ['Id']),
    game.table('GrantedEffectQualityStats', ['GrantedEffectsKey', 'StatsKeys', 'StatsValuesPermille']),
    game.table('ActiveSkills', ['Id', 'DisplayedName', 'Description']),
    game.table('CostTypes', ['Id', 'FormatText', 'Divisor']),
    game.table('ItemExperiencePerLevel', ['ItemExperienceType', 'ItemCurrentLevel']),
    game.table('GemTags', ['Id'])
  ])
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const popup = popupFiles(await game.text('Metadata/StatDescriptions/skillpopup_stat_filters.txt'))
  const files = new Map()
  for (const f of new Set(['gem_stat_descriptions', 'skill_stat_descriptions', ...popup.values()])) files.set(f, await statText(game, f))
  const names = new Map(readFileSync(join(RENDERER, 'public/data/en/items.ndjson'), 'utf8').trim().split('\n')
    .map(l => JSON.parse(l)).filter(i => i.namespace === 'GEM').map(i => [i.name, i.gem?.maxLevel]))
  return {
    tables: { skillGems, gemEffects, bases, effects, effectLevels, statSets, statSetLevels, stats, quality, activeSkills, costTypes, xp, gemTags },
    textFor: f => files.get(f),
    popup,
    names
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const { tables, textFor, popup, names } = await readGemSource(game)
  const gems = gemTips(tables, textFor, popup, names)
  const sorted = Object.fromEntries(Object.entries(gems).sort(([a], [b]) => a < b ? -1 : 1))
  const text = JSON.stringify(sorted)
  writeFileSync(OUT, text)
  console.log(`gems.json: ${Object.keys(gems).length} gems, ${(text.length / 1024).toFixed(0)} KB, patch ${game.version}`)
  const missing = [...names.keys()].filter(n => !gems[n])
  console.log(`Gems in the app with no tooltip: ${missing.join(', ') || 'none'}`)
}
