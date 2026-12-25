// Builds the tooltip texts of the skills items grant, from the games' own
// files. Run it after a patch, after build-gem-tips.mjs and the PoE 2 gem builds:
//
//   node scripts/build-item-skills.mjs [poe1|poe2]     (both when left out)
//
// Neither file changes gems.json, item-text.json or gem-levels.json: they hold
// what those three don't.
//
// public/data/tips/item-skills.json (PoE 1):
//   skills   a skill only items grant ("Triggers Level 7 Abberath's Fury when
//            Equipped"), by the name the item's line gives it, in the shape of a
//            gems.json gem, at every level the game has for it (to 40). No
//            requirements: an item's skill asks for none.
//   quality  each gem's quality lines at 20% and 23%, with the real numbers.
//   more     a gem's levels above the highest in gems.json that an item grants
//            or supports it at ("Grants Level 25 Blight Skill").
//
// public/data/poe2/item-skills.json (PoE 2):
//   gems     item-text.json rows for the skills it lacks.
//   levels   gem-levels.json rows for the skills it lacks.
//
// The item mods name the skill's effect themselves (PoE 1: Mods'
// GrantedEffectsPerLevelKeys), so a monster's skill of the same name is never
// taken. Names only an item's line in our data has are looked up by name.
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { byLevel, COLOURS, costText, gemTips, levelStats, readGemSource, tagNames, textFile, unlink } from './build-gem-tips.mjs'
import { LEVELS, readGems } from './build-poe2-gem-levels.mjs'

const DATA = join(dirname(fileURLToPath(import.meta.url)), '../public/data')
const read = (file) => JSON.parse(readFileSync(join(DATA, file), 'utf8'))
const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))
const MAX_LEVEL = 40

// ---- Item lines ----

/** Every line of text in a piece of our item data. Flavour text and where an item drops aren't mods. */
export function linesIn (data, skip = new Set(['f', 'flavour', 'from', 'drop'])) {
  if (typeof data === 'string') return data.split('\n')
  if (!data || typeof data !== 'object') return []
  return Object.entries(data).flatMap(([k, v]) => skip.has(k) && !Array.isArray(data) ? [] : linesIn(v, skip))
}

const LEVEL = String.raw`(?:level\s+(?:(\d+)|\((\d+)-(\d+)\))\s+)`
const GRANT = new RegExp(String.raw`\b(?:grants?(?: skill:)?|triggers?|cast)\s+${LEVEL}?(.+)$`, 'i')
const SUPPORT = new RegExp(String.raw`\bsupported by\s+${LEVEL}(.+)$`, 'i')

/**
 * What an item's line grants or supports: { support, levels: [from, to] or
 * undefined, rest: the text from the skill's name on }. Undefined for any other line.
 */
export function parseGrant (line) {
  const text = unlink(line)
  const support = SUPPORT.exec(text)
  const m = support ?? GRANT.exec(text)
  if (!m) return undefined
  const from = Number(m[1] ?? m[2])
  return { support: Boolean(support), ...(from ? { levels: [from, Number(m[1] ?? m[3])] } : {}), rest: m[4] }
}

const compact = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, '')

/**
 * The longest run of words at the start of `text` that is a known name:
 * { name: the known name, said: the words as the line has them }. Spaces and
 * capitals may differ ("Blood Moon Crystals" is "Bloodmoon Crystals").
 * @param names Map of compact name -> name (see nameIndex)
 */
export function leadingName (text, names) {
  const words = text.trim().split(/\s+/)
  for (let n = words.length; n > 0; n--) {
    const said = words.slice(0, n).join(' ').replace(/[,.;:]+$/, '')
    const name = names.get(compact(said))
    if (name) return { name, said }
  }
  return undefined
}
export const nameIndex = (names) => new Map([...names].filter(n => n && !n.startsWith('[')).map(n => [compact(n), n]))

// ---- PoE 1 ----

/** A skill's text at some of its levels: { fixed: the lines every level has, at: [[level, cost, its other lines]] }. */
export function effectText (t, sets, index, levels) {
  const effect = t.effects[index]
  const skill = effect.ActiveSkill != null ? t.activeSkills[effect.ActiveSkill] : undefined
  const text = sets.textFor(textFile(effect, skill, sets.popup))
  const lines = levels.map(l => text.lines(levelStats(t.statSets[effect.StatSet1], sets.statLevels.get(effect.StatSet1)?.get(l), k => t.stats[k].Id)).map(unlink))
  const fixed = lines[0]?.filter(line => lines.every(ls => ls.includes(line))) ?? []
  return { fixed, at: levels.map((l, i) => [l, costText(sets.effectLevels.get(index).get(l), t.costTypes), lines[i].filter(line => !fixed.includes(line))]) }
}

/** The tables effectText looks levels up in. */
export const levelSets = (t, textFor, popup) => ({
  textFor,
  popup,
  effectLevels: byLevel(t.effectLevels, 'GrantedEffect', 'Level'),
  statLevels: byLevel(t.statSetLevels, 'StatSet', 'GemLevel')
})

const levelRow = (cost, x) => ({ ...(cost ? { c: cost } : {}), ...(x.length ? { x } : {}) })

/** A skill as a gems.json row, without requirements. */
export function skillRow (t, sets, index) {
  const effect = t.effects[index]
  const skill = t.activeSkills[effect.ActiveSkill]
  // A skill that was a gem once (Envy) still has the gem's tags and colour.
  const gem = t.gemEffects.findIndex(g => g.GrantedEffect === index)
  const colour = gem < 0 ? undefined : t.skillGems.find(s => s.GemVariants?.includes(gem))?.GemColour
  const levels = [...sets.effectLevels.get(index)?.keys() ?? []].filter(l => l <= MAX_LEVEL).sort((a, b) => a - b)
  const { fixed, at } = effectText(t, sets, index, levels)
  return {
    c: COLOURS[colour] ?? 'w',
    t: gem < 0 ? [] : tagNames(t.gemEffects[gem].GemTags, t.gemTags),
    ...(skill.Description ? { d: unlink(skill.Description) } : {}),
    ...(effect.CastTime ? { ct: effect.CastTime } : {}),
    ...(fixed.length ? { st: fixed } : {}),
    lv: Object.fromEntries(at.map(([l, cost, x]) => [l, levelRow(cost, x)]))
  }
}

/**
 * The skills and supports item mods point at:
 *   [{ effect, level, names: what a line may call it, line: is it in our item data, mod }]
 * A mod that supports with a skill of its own ("Supported by Level 3 Hextoad"
 * brings Bursting Toad) names the support only: that skill gets hidden: true.
 */
export function modGrants (t, mods, words, itemLines = new Set()) {
  const out = []
  for (const mod of mods) {
    const values = {}
    const keys = (mod.GrantedEffectsPerLevelKeys ?? []).map(k => t.effectLevels[k])
    if (!keys.length) continue
    for (let i = 1; i <= 8; i++) {
      const id = t.stats[mod[`StatsKey${i}`]]?.Id
      // "Grants Level # X Skill" holds 0: the level is the skill's own.
      if (id) values[id] = mod[`Stat${i}Min`] || mod[`Stat${i}Max`] ? [mod[`Stat${i}Min`], mod[`Stat${i}Max`]] : keys[0].Level
    }
    const raw = words.lines(values)
    if (raw.some(l => l.startsWith('[DNT'))) continue
    const plain = raw.flatMap(l => unlink(l).split('\n'))
    const line = plain.some(l => itemLines.has(l))
    for (const { GrantedEffect: effect, Level: level } of keys) {
      const e = t.effects[effect]
      const own = t.activeSkills[e.ActiveSkill]?.DisplayedName
      // "[VolatileAnomaly::20|Summon Volatile Anomaly]": what this line calls it.
      const link = raw.map(l => new RegExp(String.raw`\[${e.Id}(?:::\d+|<gemlevel=\d+>)\|([^\]]+)\]`).exec(l)?.[1]).find(Boolean)?.replace(/ when Equipped$/, '')
      const said = link ?? own
      const names = [said].filter(n => n && !n.startsWith('['))
      const hidden = !e.IsSupport && !link && plain.some(l => parseGrant(l)?.support)
      out.push({ effect, level, support: Boolean(e.IsSupport), names, line, mod: mod.Id, ...(hidden ? { hidden } : {}) })
    }
  }
  return out
}

/**
 * Which effect a name stands for, of the ones mods point at: one that has every
 * level the item lines ask for, then the one more of our item lines come from,
 * then the one more mods grant.
 */
export function chooseEffect (grants, asked, hasLevel) {
  const by = new Map()
  for (const g of grants) {
    const c = by.get(g.effect) ?? { effect: g.effect, lines: 0, mods: 0 }
    c.mods++
    if (g.line) c.lines++
    by.set(g.effect, c)
  }
  const has = (c) => [...asked].filter(l => hasLevel(c.effect, l)).length
  return [...by.values()].sort((a, b) => has(b) - has(a) || b.lines - a.lines || b.mods - a.mods).map(c => c.effect)
}

/** A gem's quality lines at some quality: the game keeps thousandths of the stat per 1%, and drops what is left of a whole. */
export function qualityLines (t, sets, index, quality) {
  const effect = t.effects[index]
  const text = sets.textFor(textFile(effect, t.activeSkills[effect.ActiveSkill], sets.popup))
  const values = {}
  for (const q of t.quality) {
    if (q.GrantedEffectsKey !== index) continue
    ;(q.StatsKeys ?? []).forEach((k, i) => {
      const id = t.stats[k].Id
      values[id] = (values[id] ?? 0) + Math.trunc(q.StatsValuesPermille[i] * quality / 1000)
    })
  }
  // -0.5 comes to -0, which is 0.
  const some = Object.fromEntries(Object.entries(values).filter(([, v]) => v))
  return text.lines(some, { quality: true, numbers: true }).map(unlink)
}

// Numbers and plurals aside, the same line ("Maximum 1 Raised Spectre", "Maximum 3 Raised Spectres").
export const shape = (line) => line.replace(/\d+(?:\.\d+)?/g, '#').replace(/s\b/g, '')
/**
 * A quality line the game words like the gem's own ("Base radius is 0.3 metres"
 * beside "Base radius is 1.5 metres") reads as its total: "+0.3", as
 * build-poe2-gem-levels.mjs does. Lines that say they add something stay.
 * @param own Set of the gem's own lines' shapes
 */
export function addsTo (line, own) {
  if (/[+-]\d|\b(increased|reduced|more|less|fewer|additional|faster|slower|further|extra)\b/i.test(line)) return line
  return own.has(shape(line)) ? line.replace(/\d/, '+$&') : line
}

/**
 * The PoE 1 file.
 * @param source readGemSource(game)
 * @param mods the item mods (Mods rows)
 * @param words wordings() of stat_descriptions
 * @param gems gems.json
 * @param itemLines every line of our item data
 * @param monster Set of effects monsters use
 */
export function poe1ItemSkills ({ tables: t, textFor, popup, names }, mods, words, gems, itemLines, monster) {
  const sets = levelSets(t, textFor, popup)
  const notes = { ambiguous: [], unnamed: [], supportOnly: [], unknown: [], noLevel: [], fixedDiffers: [], multiplierDiffers: [], noQualityText: [] }
  const hasLevel = (effect, level) => Boolean(sets.effectLevels.get(effect)?.has(level))
  const gemOf = new Map()
  const rebuilt = gemTips(t, textFor, popup, names, () => {}, (name, ge) => gemOf.set(name, ge.GrantedEffect))
  if (JSON.stringify(sorted(rebuilt)) !== JSON.stringify(gems)) throw new Error('gems.json is not what this patch gives: run build-gem-tips.mjs first')
  const nameOf = new Map([...gemOf].map(([name, effect]) => [effect, name]))

  const lines = [...new Set(itemLines)]
  const grants = modGrants(t, mods, words, new Set(lines))
  const asks = lines.map(line => ({ line, ...parseGrant(line) })).filter(a => a.rest)
  const everySkill = nameIndex([...t.activeSkills.map(a => a.DisplayedName), ...grants.flatMap(g => g.support ? [] : g.names)])
  const gemNames = nameIndex(Object.keys(gems))
  // "Supported by Level 20 Trap", "... Trap Support".
  const supportNames = new Map([...gemNames].flatMap(([k, n]) => gems[n].s ? [[k, n], [k.replace(/support$/, ''), n]] : []))

  // skills
  const skills = {}
  const asked = new Map()
  for (const a of asks) {
    if (a.support) continue
    const found = leadingName(a.rest, everySkill)
    if (!found) { if (a.levels) notes.unknown.push(a.line); continue }
    if (gems[found.name]) continue
    if (!asked.has(found.name)) asked.set(found.name, new Set())
    if (a.levels) for (let l = a.levels[0]; l <= a.levels[1]; l++) asked.get(found.name).add(l)
  }
  const granted = new Map()
  for (const g of grants) {
    if (g.support) continue
    if (g.hidden) { notes.supportOnly.push(g.names[0]); continue }
    for (const n of g.names) if (!gems[n]) granted.set(n, [...granted.get(n) ?? [], g])
  }
  for (const name of new Set([...granted.keys(), ...asked.keys()])) {
    const want = asked.get(name) ?? new Set()
    let choice
    if (granted.has(name)) choice = chooseEffect(granted.get(name), want, hasLevel)
    else {
      // Only our item data has it: every skill of that name, a monster's last.
      const all = t.effects.flatMap((e, i) => t.activeSkills[e.ActiveSkill]?.DisplayedName === name ? [i] : [])
      const fits = all.filter(i => !monster.has(i) && [...want].every(l => hasLevel(i, l)))
      choice = fits
      if (!fits.length) { notes.unnamed.push(name); continue }
    }
    const ids = choice.map(i => t.effects[i].Id)
    if (choice.length > 1) notes.ambiguous.push(`${name}: took ${ids[0]}, not ${ids.slice(1).join(', ')}`)
    for (const l of want) if (!hasLevel(choice[0], l)) notes.noLevel.push(`${name} ${l}`)
    skills[name] = skillRow(t, sets, choice[0])
  }

  // quality
  const quality = {}
  for (const [name, effect] of gemOf) {
    const row = {}
    const own = new Set([...gems[name].st ?? [], ...Object.values(gems[name].lv).flatMap(l => l.x ?? [])].map(shape))
    for (const q of [20, 23]) { const ls = qualityLines(t, sets, effect, q).map(l => addsTo(l, own)); if (ls.length) row[q] = ls }
    if (Object.keys(row).length) quality[name] = row
    else if (t.quality.some(q => q.GrantedEffectsKey === effect && q.StatsKeys?.length)) notes.noQualityText.push(name)
  }

  // more
  const more = {}
  const wanted = new Map()
  const want = (name, level, effect) => {
    if (!(level > Math.max(...Object.keys(gems[name].lv).map(Number)))) return
    if (!wanted.has(name)) wanted.set(name, new Map())
    if (!wanted.get(name).has(level)) wanted.get(name).set(level, effect)
  }
  for (const g of grants) {
    const name = nameOf.get(g.effect) ?? (g.support ? undefined : g.names.find(n => gems[n]))
    if (name) want(name, g.level, g.effect)
  }
  for (const a of asks) {
    if (!a.levels) continue
    const found = leadingName(a.rest, a.support ? supportNames : gemNames)
    if (!found) { if (a.support) notes.unknown.push(a.line); continue }
    // "Animate Guardian's Weapon" is no Animate Guardian: the skill's own name is longer.
    if (!a.support && leadingName(a.rest, everySkill)?.name !== found.name) continue
    for (let l = a.levels[0]; l <= a.levels[1]; l++) want(found.name, l, gemOf.get(found.name))
  }
  for (const [name, levels] of wanted) {
    const st = gems[name].st ?? []
    for (const [level, effect] of [...levels].sort((a, b) => a[0] - b[0])) {
      if (!hasLevel(effect, level)) { notes.noLevel.push(`${name} ${level}`); continue }
      const { fixed, at: [[, cost]] } = effectText(t, sets, effect, [level])
      const gone = st.filter(l => !fixed.includes(l))
      if (gone.length) notes.fixedDiffers.push(`${name} ${level} (${t.effects[effect].Id}): ${gone.join(' / ')}`)
      const cm = sets.effectLevels.get(effect).get(level).CostMultiplier
      if (gems[name].s && gems[name].cm && cm !== gems[name].cm) notes.multiplierDiffers.push(`${name} ${level}: ${cm}, not ${gems[name].cm}`)
      ;(more[name] ??= {})[level] = levelRow(cost, fixed.filter(l => !st.includes(l)))
    }
  }
  notes.supportOnly = [...new Set(notes.supportOnly)].filter(n => !skills[n])
  return { file: { quality: sorted(quality), skills: sorted(skills), more: sorted(more) }, notes }
}

// Mods' domains that aren't a monster's, a chest's or an area's: items, bench
// crafts, delve, veiled and beast crafts.
const ITEM_DOMAINS = new Set([1, 9, 16, 28, 42])
const POE1_ITEMS = ['tips/uniques.json', 'tips/unique-extras.json', 'tips/vestigial.json', 'tips/bases.json', 'tips/base-extras.json']

async function buildPoe1 (openGame, statText) {
  const game = await openGame('poe1')
  const source = await readGemSource(game)
  const mods = (await game.table('Mods', ['Id', 'Domain', 'GrantedEffectsPerLevelKeys', ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(i => [`StatsKey${i}`, `Stat${i}Min`, `Stat${i}Max`])])).filter(m => ITEM_DOMAINS.has(m.Domain))
  const monster = new Set((await game.table('MonsterVarieties', ['GrantedEffectsKeys'])).flatMap(m => m.GrantedEffectsKeys ?? []))
  const { file, notes } = poe1ItemSkills(source, mods, await statText(game, 'stat_descriptions'), read('tips/gems.json'), POE1_ITEMS.flatMap(f => linesIn(read(f))), monster)
  if (Object.keys(file.skills).length < 100) throw new Error('fewer than 100 item skills read: has the game data changed?')
  write('tips/item-skills.json', file, notes, game.version)
}

// ---- PoE 2 ----

/**
 * The skill gems PoE 2 items grant, by the name the item's line has.
 * @param t skillGems, gemEffects, effects, activeSkills, bases, inherent (ItemInherentSkills)
 * @param itemLines lines of the item data and of the item mods
 * @returns {{ gems: Map<string, number>, ambiguous: string[], unknown: string[] }} name -> SkillGems row
 */
export function poe2Granted (t, itemLines) {
  const nameOf = (g) => t.bases[t.skillGems[g].BaseItemType]?.Name
  const idOf = (g) => t.bases[t.skillGems[g].BaseItemType].Id.split('/').pop()
  const effectOf = (g) => t.effects[t.gemEffects[t.skillGems[g].GemEffects?.[0]]?.GrantedEffect]
  const gems = new Map()
  for (const i of t.inherent) {
    // Test items: "[DNT-UNUSED] Unused Staff".
    if (!t.bases[i.BaseItemType]?.Name || t.bases[i.BaseItemType].Name.startsWith('[')) continue
    for (const g of i.SkillsGranted ?? []) {
      gems.set(nameOf(g), g)
      // The gem "Skeletal Warrior" grants "Skeletal Warrior Minion".
      const shown = t.activeSkills[effectOf(g)?.ActiveSkill]?.DisplayedName
      if (shown && shown !== nameOf(g) && !gems.has(shown)) gems.set(shown, g)
    }
  }
  const byName = new Map()
  t.skillGems.forEach((_, g) => { const n = nameOf(g); if (n && !effectOf(g)?.IsSupport) byName.set(n, [...byName.get(n) ?? [], g]) })
  // The skill of the gem "Graven Stakes" is "Load Graven Stakes", and an item's line says the skill.
  t.skillGems.forEach((_, g) => {
    const shown = t.activeSkills[effectOf(g)?.ActiveSkill]?.DisplayedName
    if (nameOf(g) && shown && !nameOf(g).startsWith('[') && !effectOf(g)?.IsSupport && !byName.has(shown)) byName.set(shown, [g])
  })
  const names = nameIndex(byName.keys())
  const ambiguous = []
  const unknown = []
  for (const line of new Set(itemLines)) {
    const ask = parseGrant(line)
    if (!ask || ask.support) continue
    const found = leadingName(ask.rest, names)
    if (!found) { if (/\b(?:Grants Skill:|Triggers?) (?:Level \S+ )?[A-Z]/.test(line)) unknown.push(line); continue }
    // An item that has the skill itself decides; else the gem made for the trigger.
    if (gems.has(found.said) || gems.has(found.name)) {
      const own = byName.get(found.name)
      if (own.length > 1) ambiguous.push(`${found.name}: took ${idOf(gems.get(found.name))}, not ${own.filter(g => g !== gems.get(found.name)).map(idOf).join(', ')}`)
      continue
    }
    const all = [...byName.get(found.name)].sort((a, b) => Number(/Trigger|Unique/.test(idOf(b))) - Number(/Trigger|Unique/.test(idOf(a))))
    gems.set(found.said, all[0])
    if (all.length > 1) ambiguous.push(`${found.said}: took ${idOf(all[0])}, not ${all.slice(1).map(idOf).join(', ')}`)
  }
  return { gems, ambiguous: [...new Set(ambiguous)], unknown }
}

/**
 * Skills of one name that are another skill on another version of the item:
 * Byrnabas has a cold tornado (Storm Caster) or a lightning one. The app takes
 * the element in brackets where the item's other lines are of it.
 */
const VERSIONS = { 'Storm Caster (Lightning)': 'SkillGemByrnabasTornadoLightning' }
const idOf = (bases, gem) => bases[gem.BaseItemType]?.Id.split('/').pop()

/** "take -5% less Damage" is 5% less: the game's own handler for it isn't one we have. */
const positive = (row) => JSON.parse(JSON.stringify(row).replace(/-(\d+(?:\.\d+)?%) (less|reduced)\b/g, '$1 $2'))

async function buildPoe2 (openGame, statText) {
  const { poe2ItemText } = await import('../../scripts/game-data/poe2-item-text.mjs')
  const { poe2Gems } = await import('../../scripts/game-data/poe2-gems.mjs')
  const game = await openGame('poe2')
  const [skillGems, gemEffects, effects, activeSkills, bases, inherent, mods, stats] = await Promise.all([
    game.table('SkillGems'),
    game.table('GemEffects', ['GrantedEffect']),
    game.table('GrantedEffects', ['IsSupport', 'ActiveSkill']),
    game.table('ActiveSkills', ['DisplayedName']),
    game.table('BaseItemTypes', ['Id', 'Name']),
    game.table('ItemInherentSkills', ['BaseItemType', 'SkillsGranted']),
    game.table('Mods', ['Domain', ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(i => [`Stat${i}`, `Stat${i}Value`])]),
    game.table('Stats', ['Id'])
  ])
  const words = await statText(game, 'stat_descriptions')
  // Items (1) and Bloodforged suffixes (30). A mod whose wording needs a
  // handler we don't have (an affinity's name) grants no skill.
  const modLines = mods.filter(m => m.Domain === 1 || m.Domain === 30).flatMap(m => {
    const values = {}
    for (let i = 1; i <= 8; i++) if (m[`Stat${i}`] != null) values[stats[m[`Stat${i}`]].Id] = m[`Stat${i}Value`]
    try { return words.lines(values).flatMap(l => unlink(l).split('\n')) } catch { return [] }
  })
  const itemLines = [...['poe2/uniques.json', 'poe2/granted-skills.json', 'poe2/forgemarks.json'].flatMap(f => linesIn(read(f))), ...linesIn(read('poe2/item-text.json').stackables), ...modLines]
  const { gems: granted, ambiguous, unknown } = poe2Granted({ skillGems, gemEffects, effects, activeSkills, bases, inherent }, itemLines)

  const text = read('poe2/item-text.json').gems
  const old = read('poe2/gem-levels.json')
  const src = await poe2Gems(game, LEVELS)
  /** The rows of some gems, by the gem's name. */
  const rowsOf = async (chosen) => {
    const only = { ...game, table: async (name, ...rest) => { const rows = await game.table(name, ...rest); return name === 'SkillGems' ? rows.filter(r => chosen.has(r._index)) : rows } }
    const rows = (await poe2ItemText(only, { words })).gems
    // The gems the app knows, as build-poe2-gem-levels.mjs has them, and these.
    const known = new Set(readFileSync(join(DATA, 'poe2/en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).filter(i => i.namespace === 'GEM').map(i => i.name))
    // One gem per name, so readGems has nothing left to choose; the supports keep theirs.
    const chosenIds = new Set([...chosen].map(g => bases[skillGems[g].BaseItemType].Id))
    const chosenNames = new Set([...chosen].map(g => bases[skillGems[g].BaseItemType].Name))
    for (const n of chosenNames) known.add(n)
    const built = readGems(Object.fromEntries(Object.entries(src.gems).filter(([id, g]) => chosenIds.has(id) || !chosenNames.has(g.base_item.display_name))), src.skills, known)
    return { rows, built }
  }
  const { rows, built } = await rowsOf(new Set(granted.values()))

  const gems = {}
  const levels = {}
  const notes = { ambiguous, unknown, noText: [], noLevels: [], supportOfThatName: [] }
  for (const [name, g] of granted) {
    const gem = bases[skillGems[g].BaseItemType].Name
    if (text[name]?.class === 'support') notes.supportOfThatName.push(name)
    // A support of the same name is another gem: the skill has a row of its own here.
    const other = text[name]?.class === 'support'
    if (!text[name] || other) { if (rows[gem]?.text && rows[gem].class !== 'support') gems[name] = positive(rows[gem]); else notes.noText.push(name) }
    if (!old.gems[name] || other) {
      if (!built[gem]) { notes.noLevels.push(name); continue }
      // The shared level requirements stay in gem-levels.json's head.
      const { requires, ...row } = built[gem]
      levels[name] = positive(requires && JSON.stringify(requires) !== JSON.stringify(old.requires) ? { ...row, requires } : row)
    }
  }
  for (const [name, id] of Object.entries(VERSIONS)) {
    const g = skillGems.findIndex(r => idOf(bases, r) === id)
    const gem = g < 0 ? undefined : bases[skillGems[g].BaseItemType].Name
    const { rows, built } = await rowsOf(new Set([g]))
    if (!gem || !rows[gem]?.text || !built[gem]) throw new Error(`${name}: ${id} isn't in the game's files as it was`)
    const { requires, ...row } = built[gem]
    gems[name] = positive(rows[gem])
    levels[name] = positive(row)
  }
  write('poe2/item-skills.json', { gems: sorted(gems), levels: sorted(levels) }, notes, game.version)
}

function write (name, file, notes, version) {
  const text = JSON.stringify(file)
  writeFileSync(join(DATA, name), text)
  console.log(`${name}: ${Object.entries(file).map(([k, v]) => `${Object.keys(v).length} ${k}`).join(', ')}, ${(text.length / 1024).toFixed(0)} KB, patch ${version}`)
  for (const [k, v] of Object.entries(notes)) console.log(`  ${k} (${v.length}): ${v.join('; ') || 'none'}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  if (process.argv[2] !== 'poe2') await buildPoe1(openGame, statText)
  if (process.argv[2] !== 'poe1') await buildPoe2(openGame, statText)
}
