// PoE 2's gem and stackable item text from the game's tables, in the shape
// of public/data/poe2/item-text.json (renderer/scripts/build-poe2-item-text.mjs
// writes it; Ctrl+Space cards read it through src/assets/data/poe2/wiki.ts).
//
//   gems['Fireball'] -> { class: 'active', tags: ['Spell', ...], attr: 'intelligence',
//     tier: 3, level: 1, text: 'Launch a large ball of Fire ...' }
//   stackables['Exalted Orb'] -> { class: 'StackableCurrency',
//     text: 'Augments a Rare item ...', help: 'Right click this item ...' }
//
//   stackables['Legacy of Bluetongue'] -> { class: 'SoulCore', augment: { type: 'Rune',
//     stats: ['One Hand Swords: 75% increased Damage while on Low Mana'],
//     bonded: ['One Hand Swords: 5% increased maximum Mana'], limit: '1 Aldur's Legacy' } }
//   stackables['Urn Trap'] -> { class: 'TrapTool', stats: ['Grants Skill: Release Toxins'],
//     text: 'Releases a cloud of Poisonous gas ...' }
//
// A rune, soul core or abyssal eye's lines per slot come from the game's
// SoulCores tables (SoulCoreStats, worded by the stat descriptions), as the
// game's tooltip lists them: "Slot: line", more lines of the same slot after
// it bare. A trap's text is the skill it grants (ItemInherentSkills); most
// traps grant none and have no text.
//
// An essence's outcomes follow its description, as its tooltip lists them:
// "... guaranteed modifier Staff or Wand: <the mod's line>" (essenceOutcomes).
//
// What the game's tables don't hold (a tablet's stat lines) the build carries
// over from the file it replaces: see mergeItemText.

import { statText } from './stat-text.mjs'

const GEM_CLASS = { 'Active Skill Gem': 'active', 'Support Skill Gem': 'support', 'Meta Skill Gem': 'meta' }
const ATTR = { 1: 'strength', 2: 'dexterity', 3: 'intelligence' }

// Stackable classes Ctrl+Space describes (the same list the wiki build reads).
export const STACKABLE_CLASSES = [
  'StackableCurrency', 'Omen', 'SoulCore', 'MapFragment', 'PinnacleKeyStackable', 'Breachstone',
  'VaultKey', 'UltimatumKey', 'ItemisedSanctum', 'TowerAugmentation', 'IncubatorStackable',
  'ExpeditionLogbook', 'BrequelFruit', 'UncutSkillGemStackable', 'UncutSupportGemStackable',
  'UncutReservationGemStackable', 'TrapTool'
]

// The game's markup as plain text: "[ItemRarity|Rare]" -> "Rare", "[Fire]" ->
// "Fire", "<colour:x>{text}" -> "text"; line breaks only wrap the text box.
export function plain (s) {
  return String(s ?? '')
    .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2')
    .replace(/\[([^\]]+)\]/g, '$1')
    .replace(/<[^>]*>\{([^}]*)\}/g, '$1')
    .replace(/\s+/g, ' ')
    .trim()
}

const sortKeys = (o) => Object.fromEntries(Object.entries(o).sort(([x], [y]) => x < y ? -1 : x > y ? 1 : 0))
const hidden = (name) => !name || /^\[/.test(name)

/**
 * An essence's row as it ships. Apps up to 1.330.47 don't know Trap as a kind of
 * gear and ran it into the line before, so `text` leaves it out and `now` has the
 * whole text, which this app reads (src/assets/data/poe2/wiki.ts). `now` can go
 * once apps that old no longer matter.
 */
export const forReleasedApps = (row) => row.text?.includes(', Trap or ')
  ? { ...row, text: row.text.replaceAll(', Trap or ', ' or '), now: row.text }
  : row

/**
 * What each essence adds, by its base's row number: "Belt or Ring: +(30-39) to
 * maximum Life Boots: ...", one part per kind of gear, in the game's order.
 */
export async function essenceOutcomes (game, words) {
  const [essences, essenceMods, targets, mods, stats] = await Promise.all([
    game.table('Essences', ['BaseItemType']),
    game.table('EssenceMods', ['Essence', 'TargetItemCategory', 'Mod', 'DisplayMod', 'Text']),
    game.table('EssenceTargetItemCategories', ['Text']),
    game.table('Mods', [1, 2, 3, 4, 5, 6, 7, 8].flatMap(k => [`Stat${k}`, `Stat${k}Value`])),
    game.table('Stats', ['Id'])
  ])
  const out = new Map()
  for (const e of essenceMods) {
    // Its own line ("Mark of the Abyssal Lord"), else the mod the game shows
    // for one that adds one of several, else the mod it adds.
    let line = plain(e.Text)
    const mod = mods[e.DisplayMod ?? e.Mod]
    if (!line && mod) {
      const values = {}
      for (let k = 1; k <= 8; k++) if (mod[`Stat${k}`] != null) values[stats[mod[`Stat${k}`]].Id] = mod[`Stat${k}Value`]
      line = words.lines(values).map(plain).filter(Boolean).join(' ')
    }
    // "Ranged Weapon" by its classes, as the other groups name theirs.
    const slot = plain(targets[e.TargetItemCategory]?.Text).replace('Ranged Weapon', 'Bow, Trap or Crossbow')
    if (!line || !slot) continue
    const base = essences[e.Essence].BaseItemType
    out.set(base, [...out.get(base) ?? [], `${slot}: ${line}`])
  }
  return new Map([...out].map(([base, parts]) => [base, parts.join(' ')]))
}

/**
 * @param game openGame('poe2')
 * @param {{ words?: { lines: (values: Record<string, number>) => string[] } }} [opts]
 *   words: the stat wording (stat-text.mjs's statText of stat_descriptions); read from the game if not given.
 */
// SoulCoreStatCategories ids whose label the game words less clearly than the
// rest: its "Shields" also means Bucklers and Targes, "Parrying Shields" and
// "Other Shields" are no item class, and "Sword" is the one singular class name.
export const SLOT_NAMES = {
  Shield: 'Shields and Bucklers',
  'Shield or Buckler': 'Shields and Bucklers',
  'Buckler or Targe': 'Bucklers and Targes',
  'Non-parrying Shields': 'Tower and Crest Shields',
  Sword: 'Swords'
}

export async function poe2ItemText (game, opts = {}) {
  if (game.game !== 'poe2') throw new Error('poe2ItemText: PoE 2 only')
  const [skillGems, gemEffects, gemTags, effects, active, bases, classes, currency, inherent, cores, coreStats, coreCats, coreTypes, coreLimits, stats, fruits, fruitRewards] = await Promise.all([
    game.table('SkillGems', ['BaseItemType', 'GemEffects', 'GemType', 'GemColour', 'CraftingLevel', 'MinLevelReq']),
    game.table('GemEffects', ['GrantedEffect', 'SupportText', 'GemTags']),
    game.table('GemTags', ['Name']),
    game.table('GrantedEffects', ['ActiveSkill', 'IsSupport']),
    game.table('ActiveSkills', ['Description']),
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClass']),
    game.table('ItemClasses', ['Id', 'Name']),
    game.table('CurrencyItems', ['BaseItemType', 'Description', 'Directions']),
    game.table('ItemInherentSkills', ['BaseItemType', 'SkillsGranted']),
    game.table('SoulCores', ['BaseItemType', 'Limit', 'Type']),
    game.table('SoulCoreStats', ['SoulCore', 'StatCategory', 'Stats', 'StatsValues', 'BondedStats', 'BondedStatsValues']),
    game.table('SoulCoreStatCategories', ['Id', 'TargetItemClasses', 'Display']),
    game.table('SoulCoreTypes', ['Name']),
    game.table('SoulCoreLimits', ['Limit', 'Text']),
    game.table('Stats', ['Id']),
    // A Wombgift (BrequelFruit) has no CurrencyItems row: what it grows into
    // and how it's used are its reward type's Description and PCPrompt.
    game.table('BrequelFruitTypes', ['BaseItemType', 'Reward']),
    game.table('BrequelFruitRewardTypes', ['Description', 'PCPrompt'])
  ])
  const words = opts.words ?? await statText(game, 'stat_descriptions')

  // What a gem does: a support's text, or its skill's description.
  const gemText = (g) => {
    const effect = gemEffects[g.GemEffects?.[0]]
    const granted = effects[effect?.GrantedEffect]
    return plain(granted?.IsSupport ? effect.SupportText : active[granted?.ActiveSkill]?.Description)
  }

  const gems = {}
  // Item-granted copies of a gem (a unique's own skill) share its name: the
  // real gem, with a tier and an attribute, wins.
  const score = (r) => (r.tier ? 2 : 0) + (r.attr ? 1 : 0)
  for (const g of skillGems) {
    const base = bases[g.BaseItemType]
    const cls = GEM_CLASS[classes[base?.ItemClass]?.Id]
    if (!cls || hidden(base.Name)) continue
    const effect = gemEffects[g.GemEffects?.[0]]
    const row = { class: cls }
    const tags = (effect?.GemTags ?? []).map(t => plain(gemTags[t]?.Name)).filter(Boolean)
    if (tags.length) row.tags = tags
    if (ATTR[g.GemColour]) row.attr = ATTR[g.GemColour]
    if (g.CraftingLevel > 0) row.tier = g.CraftingLevel
    // A support (a lineage one at 65) needs its level to equip; a skill gem
    // asks for none at level 1.
    row.level = g.GemType === 1 && g.MinLevelReq > 0 ? g.MinLevelReq : 1
    const text = gemText(g)
    if (text) row.text = text
    if (gems[base.Name] && score(gems[base.Name]) >= score(row)) continue
    gems[base.Name] = row
  }

  const stackable = new Set(STACKABLE_CLASSES)
  const currencyOf = new Map(currency.map(c => [c.BaseItemType, c]))
  const inherentOf = new Map(inherent.map(i => [i.BaseItemType, i]))
  const coreOf = new Map(cores.map(c => [c.BaseItemType, c]))
  const fruitOf = new Map(fruits.map(f => [f.BaseItemType, fruitRewards[f.Reward]]))
  const statsOf = new Map()
  for (const s of coreStats) statsOf.set(s.SoulCore, [...statsOf.get(s.SoulCore) ?? [], s])
  // Stats the game gives a rune that no wording covers (a hidden flag is
  // fine; a real line lost is not): listed for the build to print.
  const unworded = []
  // A slot's name as the tooltip has it: its own ("Martial Weapon", "Wand or
  // Staff"), else its item classes' ("One Hand Swords", "Body Armours"). A
  // few of the game's own names hide which items they mean, so those name the
  // classes (SLOT_NAMES).
  const slotOf = (cat) => SLOT_NAMES[cat?.Id] || plain(cat?.Display) || (cat?.TargetItemClasses ?? []).map(i => plain(classes[i]?.Name)).filter(Boolean).join(', ')
  const linesOf = (name, label, keys, values) => {
    const v = Object.fromEntries((keys ?? []).map((k, i) => [stats[k]?.Id, values?.[i] ?? 0]))
    const lines = words.lines(v).flatMap(l => l.split('\n')).map(plain).filter(Boolean)
    if ((keys ?? []).length && !lines.length) unworded.push(`${name} (${label}): ${Object.keys(v).join(', ')}`)
    return lines.map((l, i) => i || !label ? l : `${label}: ${l}`)
  }
  const augmentOf = (name, core) => {
    const st = []
    const bonded = []
    for (const s of statsOf.get(core._index) ?? []) {
      const label = slotOf(coreCats[s.StatCategory])
      st.push(...linesOf(name, label, s.Stats, s.StatsValues))
      bonded.push(...linesOf(name, label, s.BondedStats, s.BondedStatsValues))
    }
    if (!st.length && !bonded.length) return null
    const out = { type: plain(coreTypes[core.Type]?.Name) || 'Rune', stats: st }
    if (bonded.length) out.bonded = bonded
    const limit = coreLimits[core.Limit]
    if (limit) out.limit = plain(String(limit.Text ?? '').replace('{0}', String(limit.Limit))) || String(limit.Limit)
    return out
  }
  const outcomes = await essenceOutcomes(game, words)
  const stackables = {}
  for (const b of bases) {
    const cls = classes[b.ItemClass]?.Id
    if (!stackable.has(cls) || hidden(b.Name) || stackables[b.Name]) continue
    const c = currencyOf.get(b._index)
    const fruit = fruitOf.get(b._index)
    const row = { class: cls }
    const description = [plain(c?.Description ?? fruit?.Description), outcomes.get(b._index)].filter(Boolean).join(' ')
    const directions = plain(c?.Directions ?? fruit?.PCPrompt)
    // A rune or soul core's description is how it's used ("Place into an
    // empty Augment Socket..."), as the wiki keeps it.
    if (cls === 'SoulCore') {
      const core = coreOf.get(b._index)
      const augment = core && augmentOf(b.Name, core)
      if (augment) row.augment = augment
      if (description) row.help = description
    } else {
      if (description) row.text = description
      if (directions) row.help = directions
    }
    // A trap: the skill it grants, as its tooltip names it, and what it does.
    const granted = (inherentOf.get(b._index)?.SkillsGranted ?? []).map(i => skillGems[i]).filter(Boolean)
    if (cls === 'TrapTool' && granted.length) {
      row.stats = granted.map(g => `Grants Skill: ${plain(bases[g.BaseItemType]?.Name)}`)
      const text = granted.map(gemText).filter(Boolean).join(' ')
      if (text) row.text = text
    }
    stackables[b.Name] = outcomes.has(b._index) ? forReleasedApps(row) : row
  }
  return { gems: sortKeys(gems), stackables: sortKeys(stackables), flasks: await poe2Flasks(game, words), outcomes: new Set([...outcomes.keys()].map(b => bases[b].Name)), unworded }
}

// The Flasks table's FlaskType: 1 life, 2 mana, 3 charm.
const FLASK_KIND = { 1: 'life', 2: 'mana', 3: 'charm' }

/**
 * Every flask and charm the game has (its Flasks table), with what its
 * tooltip shows: what it recovers or grants, for how long, its charges and
 * the level it needs, plus its item class and size so a base the trade
 * site doesn't list yet (1.0's Cleansing Charm) still gets an item line.
 *
 *   flasks['Dousing Charm'] -> { kind: 'charm', category: 'Charm', class: 'Charms',
 *     w: 1, h: 1, level: 32, seconds: 3, charges: [30, 40],
 *     lines: ['Used when you become Ignited'], buff: ['Immune to Ignite'] }
 *   flasks['Ultimate Life Flask'] -> { kind: 'life', ..., recovers: 920, seconds: 3, charges: [10, 75] }
 *
 * A charm's buff is its stats (Ruby Charm's +25% Fire Resistance) or, for an
 * immunity, the flag it grants, worded by the stat descriptions; the buff's
 * own description when no wording covers it.
 */
export async function poe2Flasks (game, words) {
  const [flasks, bases, classes, charges, utility, buffs, mods, stats] = await Promise.all([
    game.table('Flasks', ['BaseItemType', 'Type', 'LifePerUse', 'ManaPerUse', 'RecoveryTime', 'UtilityBuff']),
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClass', 'Width', 'Height', 'DropLevel', 'Implicit_Mods']),
    game.table('ItemClasses', ['Id', 'Name']),
    game.table('ComponentCharges', ['BaseItemTypesKey', 'MaxCharges', 'PerCharge']),
    game.table('UtilityFlaskBuffs', ['BuffDefinition', 'StatValues']),
    game.table('BuffDefinitions', ['Description', 'Stats', 'GrantedFlags']),
    game.table('Mods', ['Id', ...[1, 2, 3, 4, 5, 6].flatMap(k => [`Stat${k}`, `Stat${k}Value`])]),
    game.table('Stats', ['Id'])
  ])
  const chargesOf = new Map(charges.map(c => [c.BaseItemTypesKey, c]))
  const worded = (values) => words.lines(values).flatMap(l => l.split('\n')).map(plain).filter(Boolean)
  const modLines = (m) => {
    const v = {}
    for (let k = 1; k <= 6; k++) {
      const st = m?.[`Stat${k}`]
      if (st == null) continue
      const val = m[`Stat${k}Value`]
      v[stats[st]?.Id] = Array.isArray(val) ? val[0] : val ?? 0
    }
    return worded(v)
  }
  const out = {}
  for (const f of flasks) {
    const b = bases[f.BaseItemType]
    const kind = FLASK_KIND[f.Type]
    if (!b || !kind || hidden(b.Name) || out[b.Name]) continue
    const cls = classes[b.ItemClass]
    const row = {
      kind,
      category: kind === 'charm' ? 'Charm' : 'Flask',
      w: b.Width,
      h: b.Height,
      level: b.DropLevel
    }
    if (cls?.Id === 'LifeFlask' || cls?.Id === 'ManaFlask' || cls?.Id === 'UtilityFlask') row.class = plain(cls.Name)
    const recovers = kind === 'life' ? f.LifePerUse : kind === 'mana' ? f.ManaPerUse : 0
    if (recovers > 0) row.recovers = recovers
    if (f.RecoveryTime > 0) row.seconds = f.RecoveryTime / 10
    const ch = chargesOf.get(b.Id)
    if (ch) row.charges = [ch.PerCharge, ch.MaxCharges]
    const lines = (b.Implicit_Mods ?? []).flatMap(i => modLines(mods[i]))
    if (lines.length) row.lines = lines
    const buff = []
    for (const u of (f.UtilityBuff ?? []).map(i => utility[i]).filter(Boolean)) {
      const def = buffs[u.BuffDefinition]
      if (!def) continue
      const values = Object.fromEntries((def.Stats ?? []).map((st, i) => [stats[st]?.Id, u.StatValues?.[i] ?? 1]))
      for (const st of def.GrantedFlags ?? []) values[stats[st]?.Id] = 1
      const l = worded(values)
      buff.push(...(l.length ? l : [plain(def.Description)].filter(Boolean)))
    }
    if (buff.length) row.buff = buff
    out[b.Name] = row
  }
  return sortKeys(out)
}

/**
 * The game's rows, with what only the old file has kept: fields the game
 * doesn't give (stats, help, augment lines for a rune the game's tables
 * have none for), and a text that is the game's text
 * with more after it (an essence's outcomes).
 *
 * The game's tables still hold PoE 1 items PoE 2 never drops (Fossils,
 * Incubators): a name new to the file is added only when `known` (the app's
 * PoE 2 item list) has it. A name the game's tables don't have under it ("Uncut
 * Skill Gem" is "Uncut Skill Gem (Level 1)" there) keeps its old row, listed
 * in `kept`.
 */
export function mergeItemText (game, old, known) {
  const kept = []
  // The game reworded a text the old file had more lines after (an essence's
  // outcomes): those lines are gone, listed so the wiki build can bring them back.
  const reworded = []
  const out = {}
  // Flasks: the game's own rows only (every row is a real flask or charm).
  if (game.flasks) out.flasks = game.flasks
  for (const kind of ['gems', 'stackables']) {
    const rows = {}
    for (const [name, row] of Object.entries(game[kind])) {
      const prev = old?.[kind]?.[name]
      if (!prev) { if (!known || known.has(name)) rows[name] = row; continue }
      const merged = { ...prev, ...row }
      // A row with the game's outcomes (essences, alloys) is whole: a line it lacks is gone from the game.
      if (row.text && prev.text && prev.text.length > row.text.length && !game.outcomes?.has(name)) {
        if (prev.text.startsWith(row.text)) merged.text = prev.text
        else reworded.push(`${kind}: ${name}`)
      }
      if (!row.now) delete merged.now
      // Keep the old file's key order, so a diff shows only real changes.
      rows[name] = Object.fromEntries([...new Set([...Object.keys(prev), ...Object.keys(row)])].map(k => [k, merged[k]]).filter(([, v]) => v !== undefined))
    }
    for (const [name, row] of Object.entries(old?.[kind] ?? {})) if (!rows[name]) { rows[name] = row; kept.push(`${kind}: ${name}`) }
    out[kind] = sortKeys(rows)
  }
  return { ...out, kept, reworded }
}
