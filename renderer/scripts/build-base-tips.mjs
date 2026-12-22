// Base item and currency tooltips (public/data/tips/bases.json and items.json)
// from the game's own files: no RePoE, poedb or Path of Building.
//
//   npm run base-tips              (patch from GGG's CDN)
//   npm run base-tips -- --steam F:/SteamLibrary/steamapps/common/Path\ of\ Exile
//
// items.json: what stacks or is used up (currency, cards, fragments, keys):
//   d  the item's description (CurrencyItems.Description, or a tattoo's
//      effect from its passive override, worded by the passive stat file)
//   u  how to use it (CurrencyItems.Directions, or the item file's
//      description_text, a ClientStrings key)
//   n  stack size
//   A Viscera (3.30): d is its Wickerman slot (its viscera_<slot> tag) and
//   each version's implicit (its VisceraMod<file><tier> mods, worded by the
//   stat file), u the game's VisceraDescriptionString.
// bases.json: equipment bases: armour/evasion/energy shield/ward ranges,
//   weapon damage, attack time (ms), crit (hundredths of a %), level and
//   attribute requirements.
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { modValues } from '../../scripts/game-data/mod-text.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/tips')

// The game's "[Keyword|Shown text]", "[Id::1|Shown text]" and "[Keyword]" links.
export const unlink = (s) => s.replace(/\[([^\]|]*\|)?([^\]]*)\]/g, '$2')

// Item classes that are equipment: their item file's text ("Place into an
// allocated Jewel Socket", "Right click to drink") is not a currency's use.
const EQUIPMENT = /Jewel|Flask|HeistContract/
// Not bases a tooltip shows stats for (Viscera parts have their own tooltip).
const NOT_GEAR = new Set(['Viscera', 'CocoonedItem'])

// Each line trimmed: the game's text has stray trailing spaces.
const tidy = (s) => unlink(s).split(/\r?\n/).map(l => l.trimEnd()).join('\n')

/**
 * @param t the game tables: bases (BaseItemTypes Id, Name, DropLevel,
 *   ItemClassesKey), classes (ItemClasses Id), armour, weapons,
 *   requirements (ComponentAttributeRequirements), currency (CurrencyItems),
 *   tattoos (PassiveSkillTattoos), overrides (PassiveSkillOverrides),
 *   limits (PassiveOverrideLimits), stats (Stats Id)
 * @param itText the item file's description_text for a base's Id, if any
 * @param passiveText wordings of the passive stat file (stat-text.mjs)
 * @param names the app's ITEM and DIVINATION_CARD names
 * @param viscera a Viscera base's key -> { slot, tiers: [{ label, lines }] }
 *   and use: its use text (VisceraTips); none in older data
 */
export function baseTips (t, itText, passiveText, names, viscera) {
  const currency = new Map(t.currency.map(r => [r.BaseItemTypesKey, r]))
  const armour = new Map(t.armour.map(r => [r.BaseItemTypesKey, r]))
  const weapons = new Map(t.weapons.map(r => [r.BaseItemTypesKey, r]))
  const requirements = new Map(t.requirements.map(r => [r.BaseItemTypesKey, r]))
  const effects = new Map()
  for (const tat of t.tattoos) {
    const o = t.overrides[tat.Override]
    const values = Object.fromEntries((o.Stats ?? []).map((s, i) => [t.stats[s].Id, o.StatValues[i]]))
    const lines = passiveText.lines(values).map(unlink)
    if (o.Limit != null) lines.push(`Limited to ${t.limits[o.Limit].Description}`)
    if (lines.length) effects.set(tat.Tattoo, lines.join('\n'))
  }

  // A name can have several rows (quest copies, old versions): the last one
  // with a currency row wins (the stackable Resonators and Incubators, the
  // Ancestral Silver Coin come after the old ones), then one whose item file
  // has a use text.
  const rows = new Map()
  for (const [k, b] of t.bases.entries()) if (b.Name && names.has(b.Name)) (rows.get(b.Name) ?? rows.set(b.Name, []).get(b.Name)).push(k)

  const items = {}
  const bases = {}
  for (const [name, keys] of rows) {
    const k = keys.filter(k => currency.has(k)).pop() ?? keys.find(k => itText(t.bases[k].Id)) ?? keys[0]
    const b = t.bases[k]
    const c = currency.get(k)
    const cls = t.classes[b.ItemClassesKey]?.Id ?? ''
    const vis = cls === 'Viscera' ? mergeViscera(keys.map(x => viscera?.byBase.get(x)).filter(Boolean)) : undefined
    if (vis) {
      items[name] = { d: visceraMarkup(vis), ...(viscera.use ? { u: tidy(viscera.use) } : {}) }
      continue
    }
    const use = !c && !EQUIPMENT.test(cls) ? itText(b.Id) : undefined
    if (c || use) {
      // A retired card's reward reads "Disabled": show none.
      const d = (c?.Description !== 'Disabled' && c?.Description) || effects.get(k)
      const u = c?.Directions || use
      items[name] = {
        ...(d ? { d: tidy(d) } : {}),
        ...(u ? { u: tidy(u) } : {}),
        ...(c?.StackSize ? { n: c.StackSize } : {})
      }
      continue
    }
    if (NOT_GEAR.has(cls)) continue
    const a = armour.get(k)
    const w = weapons.get(k)
    const r = requirements.get(b.Id)
    bases[name] = {
      ...(a?.ArmourMax ? { ar: [a.ArmourMin, a.ArmourMax] } : {}),
      ...(a?.EvasionMax ? { ev: [a.EvasionMin, a.EvasionMax] } : {}),
      ...(a?.EnergyShieldMax ? { es: [a.EnergyShieldMin, a.EnergyShieldMax] } : {}),
      ...(a?.WardMax ? { wd: [a.WardMin, a.WardMax] } : {}),
      ...(w?.DamageMax ? { ph: [w.DamageMin, w.DamageMax] } : {}),
      ...(w?.Speed ? { at: w.Speed } : {}),
      ...(w?.Critical ? { cr: w.Critical } : {}),
      // A level only with attribute requirements, as the old data had it
      // (the game also shows one on amulets, rings and flasks: not yet here).
      ...(r ? { l: b.DropLevel } : {}),
      ...(r?.ReqStr ? { s: r.ReqStr } : {}),
      ...(r?.ReqDex ? { d: r.ReqDex } : {}),
      ...(r?.ReqInt ? { i: r.ReqInt } : {})
    }
  }
  return { items, bases }
}

// The Viscera's slot, then each version's implicit: one version plain, several
// each under its name ("Lesser: ...").
// "(-6--4)%" as the game's advanced copy writes it: "-(6-4)%".
const markupSafe = (s) => s.replace(/[{}<>]/g, '').replace(/\(-(\d+(?:\.\d+)?)--(\d+(?:\.\d+)?)\)/g, '-($1-$2)')
export function visceraMarkup ({ slot, tiers }) {
  const lines = [`<default>{${slot}}`]
  for (const t of tiers) {
    const text = t.lines.flatMap(l => unlink(l).split(/\r?\n/)).map(markupSafe)
    if (tiers.length === 1) lines.push(...text.map(l => `<augmented>{${l}}`))
    else text.forEach((l, i) => lines.push(i === 0 ? `<default>{${t.label}: }<augmented>{${l}}` : `<augmented>{${l}}`))
  }
  return lines.join('\n')
}

const VISCERA_SLOTS = { viscera_head: 'Head', viscera_body: 'Torso', viscera_arm: 'Upper Limb', viscera_leg: 'Lower Limb' }
// A version's name as the game prefixes it (Low = Lesser, High = Greater);
// the mod with no suffix beside an Uber one is the standard; numbered ones
// are variants (one rolls); named versions (Uber) as named.
const TIER_LABELS = { '': 'Standard', Low: 'Lesser', Med: 'Standard', High: 'Greater' }
export function tierLabel (suffix) {
  if (suffix in TIER_LABELS) return TIER_LABELS[suffix]
  const n = /^(Low|Med|High)?(\d+)$/.exec(suffix)
  if (n) return n[1] ? `${TIER_LABELS[n[1]]} ${n[2]}` : `Variant ${n[2]}`
  return suffix.replace(/([a-z])([A-Z0-9])/g, '$1 $2')
}

// Several bases under one name (Artificial Appendage: three files, one
// version each): their versions together, as variants when the labels clash.
export function mergeViscera (list) {
  if (list.length <= 1) return list[0]
  const tiers = list.flatMap(v => v.tiers)
  const clash = new Set(tiers.map(t => t.label)).size < tiers.length
  return { slot: list[0].slot, tiers: clash ? tiers.map((t, i) => ({ ...t, label: `Variant ${i + 1}` })) : tiers }
}

// A mod's lines. A stat with no wording the game draws as "Grants Level N
// <Skill>" (local_display_grant_level_x_<skill>) is worded so; a version is
// never dropped. A single rolled stat whose wording changes across its range
// ("(75-100)% chance to gain..." reads "Gain..." at 100) takes the low end's
// wording with the range in it.
const titleCase = (id) => id.split('_').map(w => w[0].toUpperCase() + w.slice(1)).join(' ')
export function visceraLines (values, words) {
  const lines = words.lines(values)
  const ids = Object.keys(values).filter(id => values[id][1] !== 0)
  for (const id of ids) {
    const skill = /^local_display_grant_level_x_(.+)$/.exec(id)
    if (skill && !lines.some(l => /^Grants Level/.test(l))) lines.push(`Grants Level ${values[id][1]} ${titleCase(skill[1])}`)
  }
  if (ids.length === 1) {
    const [min, max] = values[ids[0]]
    if (min !== max && min > 0) {
      const low = words.lines({ ...values, [ids[0]]: [min, min] })
      const range = `(${min}-${max})`
      // Only when the top of the range has no number to show (it reads as a sure thing).
      if (low.length === 1 && lines.length === 1 && !/\d/.test(lines[0]) && new RegExp(`(?<![\\d.])${min}(?![\\d.])`).test(low[0])) {
        return [low[0].replace(new RegExp(`(?<![\\d.])${min}(?![\\d.])`), range)]
      }
    }
  }
  return lines
}
const TIER_ORDER = ['Low', 'Med', 'High']

/**
 * Each Viscera base's slot and versions: Metadata/Items/Viscera/Viscera<X>
 * has the mods VisceraMod<X><tier>.
 * @param t bases (Id, TagsKeys, ItemClassesKey), classes, tags (Tags Id), mods
 *   (Mods Id + stats), stats (Stats Id); words: the stat file's wordings
 */
export function visceraTips (t, words) {
  const files = new Map()
  for (const [k, b] of t.bases.entries()) {
    if (t.classes[b.ItemClassesKey]?.Id !== 'Viscera') continue
    const file = /\/Viscera([^/]+)$/.exec(b.Id)?.[1]
    if (file) files.set(file, k)
  }
  // Each mod goes to the longest base file it starts with (BoneQueen before Bone).
  const names = [...files.keys()].sort((a, b) => b.length - a.length)
  const modsOf = new Map()
  for (const m of t.mods) {
    if (!/^VisceraMod/.test(m.Id ?? '')) continue
    const rest = m.Id.slice('VisceraMod'.length)
    let file = names.find(f => rest.startsWith(f))
    if (!file) continue
    let suffix = rest.slice(file.length)
    // <Boss>Queen: the Coven Queen's Crown's version that copies that boss's
    // Viscera (DwellerQueen, RhysQueen), not a version of the boss's own.
    if (suffix === 'Queen' && files.has('CovenQueen')) [file, suffix] = ['CovenQueen', file]
    ;(modsOf.get(file) ?? modsOf.set(file, []).get(file)).push([suffix, m])
  }
  const byBase = new Map()
  for (const [file, k] of files) {
    const b = t.bases[k]
    const slot = (b.TagsKeys ?? []).map(x => VISCERA_SLOTS[t.tags[x]?.Id]).find(Boolean)
    if (!slot) continue
    const tiers = (modsOf.get(file) ?? [])
      .map(([suffix, m]) => ({ suffix, label: tierLabel(suffix), lines: visceraLines(modValues(m, key => t.stats[key].Id), words) }))
      .filter(x => {
        if (!x.lines.length) console.warn(`Viscera ${file} ${x.suffix || '(plain)'}: no wording for its stats, version left out`)
        return x.lines.length
      })
      .sort((a, b) => rank(a.suffix) - rank(b.suffix))
      .map(({ label, lines }) => ({ label, lines }))
    byBase.set(k, { slot, tiers })
  }
  return byBase
}
const rank = (s) => { const i = TIER_ORDER.indexOf(s); return i < 0 ? TIER_ORDER.length : i }

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [bases, classes, armour, weapons, requirements, currency, tattoos, overrides, limits, stats, strings] = await Promise.all([
    game.table('BaseItemTypes', ['Id', 'Name', 'DropLevel', 'ItemClassesKey', 'TagsKeys']),
    game.table('ItemClasses', ['Id']),
    game.table('ArmourTypes', ['BaseItemTypesKey', 'ArmourMin', 'ArmourMax', 'EvasionMin', 'EvasionMax', 'EnergyShieldMin', 'EnergyShieldMax', 'WardMin', 'WardMax']),
    game.table('WeaponTypes', ['BaseItemTypesKey', 'Critical', 'Speed', 'DamageMin', 'DamageMax']),
    game.table('ComponentAttributeRequirements', ['BaseItemTypesKey', 'ReqStr', 'ReqDex', 'ReqInt']),
    game.table('CurrencyItems', ['BaseItemTypesKey', 'StackSize', 'Directions', 'Description']),
    game.table('PassiveSkillTattoos', ['Tattoo', 'Override']),
    game.table('PassiveSkillOverrides', ['Stats', 'StatValues', 'Limit']),
    game.table('PassiveOverrideLimits', ['Description']),
    game.table('Stats', ['Id']),
    game.table('ClientStrings', ['Id', 'Text'])
  ])
  const appItems = readFileSync(join(RENDERER, 'public/data/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l))
  const names = new Set(appItems.filter(i => i.namespace === 'ITEM' || i.namespace === 'DIVINATION_CARD').map(i => i.name))

  // description_text of the item file or the nearest file it extends. An
  // item whose file isn't in the patch (Expedition Logbook) has its text
  // under the game's own name for it, ItemDescription<file name>.
  const text = new Map(strings.map(s => [s.Id, s.Text]))
  const itTexts = new Map()
  for (const b of bases) {
    if (!b.Name || !names.has(b.Name)) continue
    const own = text.get(`ItemDescription${b.Id.split('/').pop()}`)
    if (own && !(await game.text(`${b.Id}.it`).catch(() => ''))) { itTexts.set(b.Id, own); continue }
    for (let p = b.Id; p;) {
      const file = await game.text(`${p}.it`).catch(() => '')
      const key = /description_text\s*=\s*"([^"]+)"/.exec(file)?.[1]
      if (key && text.has(key)) { itTexts.set(b.Id, text.get(key)); break }
      p = /extends "([^"]+)"/.exec(file)?.[1]
    }
  }

  const passive = await statText(game, 'passive_skill_stat_descriptions')
  const [tags, mods, itemWords] = await Promise.all([
    game.table('Tags', ['Id']),
    game.table('Mods', ['Id', ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(n => [`StatsKey${n}`, `Stat${n}Min`, `Stat${n}Max`])]),
    statText(game, 'stat_descriptions')
  ])
  const viscera = { byBase: visceraTips({ bases, classes, tags, mods, stats }, itemWords), use: text.get('VisceraDescriptionString') }
  const out = baseTips({ bases, classes, armour, weapons, requirements, currency, tattoos, overrides, limits, stats }, id => itTexts.get(id), passive, names, viscera)
  const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a < b ? -1 : 1))
  for (const [file, data] of [['items.json', out.items], ['bases.json', out.bases]]) {
    const json = JSON.stringify(sorted(data))
    writeFileSync(join(OUT, file), json)
    console.log(`${file}: ${Object.keys(data).length} entries, ${(json.length / 1024).toFixed(0)} KB, patch ${game.version}`)
  }
  const none = appItems.filter(i => i.namespace === 'ITEM' && !i.craftable && !out.items[i.name] && !out.bases[i.name]).map(i => i.name)
  console.log(`Items in the app with no tooltip: ${none.join(', ') || 'none'}`)
}
