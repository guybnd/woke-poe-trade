// PoE 2's skill gems and the skills they grant, from the game's tables, in
// the shape of RePoE's PoE 2 skill_gems.json and skills.json, for
// renderer/scripts/build-poe2-gem-levels.mjs. Only the fields that build
// reads are filled.
//
//   const { gems, skills } = await poe2Gems(await openGame('poe2'), [1, 5, 10, 15, 20])
//   gems['Metadata/Items/Gem/SkillGemFireball'] -> { base_item: { id, display_name: 'Fireball',
//     release_state: 'released' }, grants_skills: ['FireballPlayer'], recommended_supports: [...],
//     required_levels: [0, 0, 3, 6, ..., 90] (character level by gem level),
//     attributes: [0, 0, 100] (its Str, Dex, Int split, % ) }
//   skills.FireballPlayer -> { is_support, cast_time: 1200, per_level: { 1: { costs: { Mana: 10 } } },
//     stat_sets: [{ id, label: ['Projectile'], static: { crit_chance, quality_stats, stat_text },
//       per_level: { 1: { stat_text: { '<ids>': 'Deals 8 to 12 [Fire] Damage' } } } }] }
import { parseStatDescriptions } from './stat-descriptions.mjs'
import { wordings } from './stat-text.mjs'

// A stat's text over two lines is either one sentence the game wrapped
// ("Ignites as though dealing 30% of" / "Overkill damage as ...") or two
// sentences ("... at their location" / "Secondary explosions cannot Consume
// Freeze"). It is a wrap when the next line starts in lower case (or with
// "Converted"), or the line before ends on a word that needs more after it: a
// function word, a verb waiting for its object, an adjective waiting for its
// noun, a possessive or a comma. From every two-line stat in the 1.0 gem data
// (218 wraps, 117 separate lines): the 3 wraps it misses ("... for every 0.57%
// of enemy" / "Ailment Threshold ...") keep the label on both lines, as before.
const WRAP_END = /(?:\b(?:of|a|an|the|to|for|with|by|and|or|as|per|if|from|at|in|on|than|that|into|during|against|upon|within|also|you|your|their|its|is|are|be|can|cannot|not|no|deal|deals|have|has|when|while|each|every|next|previous|additional|increased|reduced|more|less|maximum|total|elemental|corresponding|absorbed|inflict|trigger|consuming|hitting|supported|at least \d+)|\w's|,)$/i
const plain = l => l.replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2').replace(/\[([^\]]+)\]/g, '$1').replace(/\{[^}]*\}/g, '1').trim()
export const wrapsOnto = (prev, next) => /^(?:[a-z]|Converted\b)/.test(plain(next)) || WRAP_END.test(plain(prev))

/**
 * @param game openGame('poe2')
 * @param levels the gem levels to fill (all levels when left out)
 */
export async function poe2Gems (game, levels) {
  if (game.game !== 'poe2') throw new Error('poe2Gems: PoE 2 only')
  const [skillGems, gemEffects, effects, perLevel, sets, setLevels, quality, labels, active, costTypes, supports, bases, stats, experience] = await Promise.all([
    game.table('SkillGems', ['BaseItemType', 'GemEffects', 'ItemExperienceType', 'StrengthRequirementPercent', 'DexterityRequirementPercent', 'IntelligenceRequirementPercent']),
    game.table('GemEffects', ['Id', 'GrantedEffect', 'AdditionalGrantedEffects']),
    game.table('GrantedEffects', ['Id', 'IsSupport', 'CastTime', 'ActiveSkill', 'StatSet', 'AdditionalStatSets', 'CostTypes']),
    game.table('GrantedEffectsPerLevel', ['GrantedEffect', 'Level', 'Cooldown', 'Reservation', 'CostAmounts', 'AttackSpeedMultiplier']),
    game.table('GrantedEffectStatSets', ['Id', 'Label', 'ImplicitStats', 'ConstantStats', 'ConstantStatsValues', 'IgnoredStats']),
    game.table('GrantedEffectStatSetsPerLevel', ['StatSet', 'GemLevel', 'SpellCritChance', 'AttackCritChance', 'BaseResolvedValues', 'FloatStats', 'AdditionalStats', 'AdditionalStatsValues', 'AdditionalFlags', 'BaseMultiplier']),
    game.table('GrantedEffectQualityStats', ['GrantedEffect', 'Stats', 'StatsValuesPermille', 'ApplyToStatSets', 'AltStats', 'AltStatValuesPermille', 'AltApplyToStatSets']),
    game.table('GrantedEffectLabels', ['Id', 'Text']),
    game.table('ActiveSkills', ['StatDescription', 'WeaponRequirements']),
    game.table('CostTypes', ['Id']),
    game.table('SkillGemSupports', ['SkillGem', 'Supports']),
    game.table('BaseItemTypes', ['Id', 'Name']),
    game.table('Stats', ['Id']),
    game.table('ItemExperiencePerLevel', ['ItemExperienceType', 'ItemCurrentLevel', 'Level'])
  ])
  // The weapons a skill needs, as its tooltip words them: the requirement's
  // own string ("Dual Swords, Two Hand Sword"), else its item classes' names
  // ("One Hand Mace, Two Hand Mace").
  const [weaponReqs, clientStrings, wieldable, itemClasses] = await Promise.all([
    game.table('ActiveSkillWeaponRequirement', ['String', 'WieldableClasses']),
    game.table('ClientStrings', ['Text']),
    game.table('WieldableClasses', ['ItemClass']),
    game.table('ItemClasses', ['Name'])
  ])
  // The class names are plural ("One Hand Maces"); the tooltip's are not.
  const one = n => n.replace(/staves$/i, 'staff').replace(/s$/, '')
  const weaponText = (r) => r && (clientStrings[r.String]?.Text || (r.WieldableClasses ?? []).map(k => itemClasses[wieldable[k]?.ItemClass]?.Name).filter(Boolean).map(one).join(', '))
  const want = lvl => !levels || levels.includes(lvl)
  const statId = k => stats[k].Id

  // A stat description file and every file it includes, most general first.
  const files = new Map()
  async function chain (p) {
    const key = p.toLowerCase()
    if (!files.has(key)) {
      files.set(key, (async () => {
        const text = await game.text(key)
        const inc = [...text.matchAll(/^\s*include\s+"([^"]+)"/gm)].map(m => m[1])
        const parents = []
        for (const i of inc) parents.push(...await chain(i))
        return [...parents, parseStatDescriptions(text)]
      })())
    }
    return files.get(key)
  }
  const texts = new Map()
  // A support's lines are worded by gem_stat_descriptions (skill_stat_descriptions
  // has the skill table's short "Label@value" forms of them).
  async function wordingsOf (p, support) {
    const key = (p || `Data/StatDescriptions/${support ? 'gem' : 'skill'}_stat_descriptions.csd`).toLowerCase()
    if (!texts.has(key)) texts.set(key, chain(key).then(wordings))
    return texts.get(key)
  }

  // Set n's description file: statset_<n>.csd beside set 0's, when the game has one.
  async function sibling (p, n) {
    const q = p.replace(/statset_0\.csd$/i, `statset_${n}.csd`)
    if (q === p) return p
    try { await game.text(q.toLowerCase()); return q } catch (err) { if (err?.name === 'NoFileInfoError') return p; throw err }
  }

  // The stats' text, one entry per line, keyed by the stats it words (as RePoE keys it).
  const statText = (w, values) => {
    const out = {}
    for (const [ids, line] of w.lines(values, { withIds: true, fileOrder: true })) out[ids.join('\n')] = line
    return out
  }

  const perLevelOf = new Map()
  for (const r of perLevel) {
    if (!want(r.Level)) continue
    if (!perLevelOf.has(r.GrantedEffect)) perLevelOf.set(r.GrantedEffect, [])
    perLevelOf.get(r.GrantedEffect).push(r)
  }
  const setLevelsOf = new Map()
  for (const r of setLevels) {
    if (!setLevelsOf.has(r.StatSet)) setLevelsOf.set(r.StatSet, [])
    setLevelsOf.get(r.StatSet).push(r)
  }
  const qualityOf = new Map()
  for (const q of quality) if (!qualityOf.has(q.GrantedEffect)) qualityOf.set(q.GrantedEffect, q)

  // Only the skills some gem grants.
  const granted = new Set()
  for (const g of skillGems) {
    for (const e of g.GemEffects ?? []) {
      const ge = gemEffects[e]
      if (ge.GrantedEffect != null) granted.add(ge.GrantedEffect)
      for (const a of ge.AdditionalGrantedEffects ?? []) granted.add(a)
    }
  }

  const skills = {}
  for (const i of granted) {
    const e = effects[i]
    const desc = active[e.ActiveSkill]?.StatDescription
    const skill = { is_support: Boolean(e.IsSupport), cast_time: e.IsSupport ? undefined : e.CastTime, per_level: {}, stat_sets: [] }
    const weapons = [active[e.ActiveSkill]?.WeaponRequirements].flat().filter(k => k != null).map(k => weaponText(weaponReqs[k])).filter(Boolean)
    if (weapons.length) skill.weapons = weapons
    for (const r of perLevelOf.get(i) ?? []) {
      const row = {}
      const costs = {}
      ;(e.CostTypes ?? []).forEach((k, j) => { if (r.CostAmounts?.[j]) costs[costTypes[k].Id] = r.CostAmounts[j] })
      if (Object.keys(costs).length) row.costs = costs
      if (r.Reservation) row.reservations = { spirit: r.Reservation }
      if (r.Cooldown) row.cooldown = r.Cooldown
      // "Attack Speed: 85% of base" (-15).
      if (r.AttackSpeedMultiplier) row.attack_speed_multiplier = r.AttackSpeedMultiplier
      skill.per_level[r.Level] = row
    }
    const q = qualityOf.get(i)
    // A stat set's own stats: the implicit flags, the constant stats, and
    // each level's values (every level, so steady ones can be told apart).
    const ownStats = (k) => {
      const set = sets[k]
      const implicit = new Set((set.ImplicitStats ?? []).map(statId))
      const constant = Object.fromEntries((set.ConstantStats ?? []).map((s, j) => [statId(s), set.ConstantStatsValues[j]]))
      const rows = (setLevelsOf.get(k) ?? []).sort((a, b) => a.GemLevel - b.GemLevel)
      const levels = new Map(rows.map(r => {
        const values = {}
        ;(r.FloatStats ?? []).forEach((s, j) => { values[statId(s)] = r.BaseResolvedValues[j] })
        ;(r.AdditionalStats ?? []).forEach((s, j) => { values[statId(s)] = r.AdditionalStatsValues[j] })
        // Flags a level turns on (1), like the set's implicit ones.
        ;(r.AdditionalFlags ?? []).forEach(s => { values[statId(s)] = 1 })
        return [r.GemLevel, values]
      }))
      return { implicit, constant, levels, first: rows[0] }
    }
    // Values of the same stat from two sources add up (a set's 40% conversion
    // on top of set 0's 60% shows as 100%).
    const add = (...vs) => {
      const out = {}
      for (const v of vs) for (const [id, x] of Object.entries(v)) out[id] = (out[id] ?? 0) + x
      return out
    }
    const base = e.StatSet == null ? null : ownStats(e.StatSet)
    for (const [n, k] of [e.StatSet, ...(e.AdditionalStatSets ?? [])].entries()) {
      if (k == null) continue
      const set = sets[k]
      // Each stat set has its own file beside set 0's (".../statset_1.csd").
      const w = await wordingsOf(n && desc ? await sibling(desc, n) : desc, e.IsSupport)
      const own = n ? ownStats(k) : base
      // Another set also has set 0's stats, less the ones it lists as ignored.
      const ignored = new Set((set.IgnoredStats ?? []).map(statId))
      const inherit = v => n && base ? Object.fromEntries(Object.entries(v).filter(([id]) => !ignored.has(id))) : {}
      const flags = Object.fromEntries([...(n && base ? [...base.implicit].filter(id => !ignored.has(id)) : []), ...own.implicit].map(id => [id, 1]))
      const lvls = [...new Set([...own.levels.keys(), ...(n && base ? base.levels.keys() : [])])].sort((a, b) => a - b)
      const levels = lvls.map(l => [l, add(inherit(base?.levels.get(l) ?? {}), own.levels.get(l) ?? {})])
      // A level stat with the same value at every level is a fixed one.
      const steady = {}
      for (const id of new Set(levels.flatMap(([, v]) => Object.keys(v)))) {
        const vals = levels.map(([, v]) => v[id])
        if (vals.every(x => x === vals[0])) steady[id] = vals[0]
      }
      const constant = { ...add(inherit(base?.constant ?? {}), own.constant, steady), ...flags }
      const levelValues = levels.filter(([l]) => want(l)).map(([l, v]) => [l, Object.fromEntries(Object.entries(v).filter(([id]) => !(id in steady)))])
      const crit = own.first ? (own.first.SpellCritChance || own.first.AttackCritChance) : 0
      // label: [its id, the name the game's tab shows ("Explosion")].
      const out = { id: set.Id, label: labels[set.Label]?.Text ? [labels[set.Label].Id ?? null, labels[set.Label].Text] : [labels[set.Label]?.Id ?? null], static: {}, per_level: {} }
      if (crit) out.static.crit_chance = crit
      // A line that words a fixed stat with a per-level one ("10% more area
      // per 50 Blood Loss") belongs to each level, not the fixed text.
      const levelIds = new Set(levelValues.flatMap(([, v]) => Object.keys(v)))
      const byLevel = key => key.split('\n').some(id => levelIds.has(id))
      const still = Object.fromEntries(Object.entries(statText(w, constant)).filter(([key]) => !byLevel(key)))
      if (Object.keys(still).length) out.static.stat_text = still
      // The quality line: its stats per 1% quality, in thousandths, and the
      // wording with each number's handlers ("{stat/negate}"), as RePoE writes it.
      // It sits on the skill's first set, worded by the file of the set it improves.
      // The row's second stats (AltStats) are what quality also adds for a
      // Gemling Legionnaire with Advanced Thaumaturgy (that passive's stat is
      // ascendancy_gemling_enable_thaumaturgy_quality_stats): alt_quality_stats.
      if (q && n === 0) {
        const worded = async (ids, values, targets) => {
          const qs = Object.fromEntries((ids ?? []).map((s, j) => [statId(s), values?.[j]]))
          if (!Object.keys(qs).length) return null
          const at20 = Object.fromEntries(Object.entries(qs).map(([id, v]) => [id, v * 20 / 1000]))
          let stat = ''
          // The sets it names (none: set 0), then, when those word nothing, the
          // skill's other sets (Blade Vortex's AltStats are only in set 2's file)
          // and gem_stat_descriptions (Shield Wall's, Wolf Pack's).
          const setCount = 1 + (e.AdditionalStatSets?.length ?? 0)
          const tries = [...new Set([...(targets?.length ? targets : [0]), ...Array.from({ length: setCount }, (_, i) => i)])]
          const sources = [...tries.map(t => async () => t ? await wordingsOf(desc ? await sibling(desc, t) : desc, e.IsSupport) : w), () => wordingsOf(null, true)]
          for (const source of sources) {
            const qw = await source()
            // One line per sentence: a stat's wrapped lines ("... +5% of\nOverkill
            // damage ...") join with a space, so the builder's "; " only goes
            // between two sentences (Plague Bearer's "... up to 65" / "Deals ...").
            stat = qw.lines(at20, { template: true, quality: true }).map(l => l.split(/\s*\n\s*/).reduce((a, b) => a + (wrapsOnto(a.slice(a.lastIndexOf('\n') + 1), b) ? ' ' : '\n') + b)).join('\n')
            if (stat) break
          }
          return stat ? { stat, stats: qs } : null
        }
        const main = await worded(q.Stats, q.StatsValuesPermille, q.ApplyToStatSets)
        if (main) out.static.quality_stats = [main]
        const alt = await worded(q.AltStats, q.AltStatValuesPermille, q.AltApplyToStatSets)
        if (alt) out.static.alt_quality_stats = [alt]
      }
      // "Attack Damage: 60% of base": the set's BaseMultiplier, in hundredths of
      // a percent off 100% (-4000).
      const multiplier = new Map((setLevelsOf.get(k) ?? []).map(r => [r.GemLevel, r.BaseMultiplier]))
      for (const [lvl, values] of levelValues) {
        const t = Object.fromEntries(Object.entries(statText(w, { ...add(constant, values), ...flags })).filter(([key]) => byLevel(key)))
        out.per_level[lvl] = Object.keys(t).length ? { stat_text: t } : {}
        if (multiplier.get(lvl)) out.per_level[lvl].base_multiplier = multiplier.get(lvl)
      }
      skill.stat_sets.push(out)
    }
    skills[e.Id] = skill
  }

  const gemBase = new Map(skillGems.map(g => [g._index, bases[g.BaseItemType]]))
  const supportsOf = new Map()
  // A gem with several rows: the last one, as RePoE reads it.
  for (const s of supports) supportsOf.set(s.SkillGem, (s.Supports ?? []).map(k => gemBase.get(k)?.Id).filter(Boolean))
  // The character level each gem level needs, by the gem's experience type
  // (index = gem level; 0 or none: no requirement).
  const requires = new Map()
  for (const e of experience) {
    if (!requires.has(e.ItemExperienceType)) requires.set(e.ItemExperienceType, [])
    requires.get(e.ItemExperienceType)[e.ItemCurrentLevel] = e.Level
  }
  const gems = {}
  for (const g of skillGems) {
    const base = bases[g.BaseItemType]
    if (!base?.Name) continue
    const grants = []
    for (const e of g.GemEffects ?? []) {
      const ge = gemEffects[e]
      for (const k of [ge.GrantedEffect, ...(ge.AdditionalGrantedEffects ?? [])]) if (k != null && !grants.includes(effects[k].Id)) grants.push(effects[k].Id)
    }
    gems[base.Id] = {
      base_item: { id: base.Id, display_name: base.Name, release_state: /^\[/.test(base.Name) ? 'unreleased' : 'released' },
      grants_skills: grants,
      recommended_supports: supportsOf.get(g._index) ?? [],
      required_levels: Array.from(requires.get(g.ItemExperienceType) ?? [], v => v ?? 0),
      // How its attribute requirement splits (renderer's gem-attributes.ts
      // turns it into Str/Dex/Int by character level).
      attributes: [g.StrengthRequirementPercent ?? 0, g.DexterityRequirementPercent ?? 0, g.IntelligenceRequirementPercent ?? 0]
    }
  }
  return { gems, skills }
}
