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
// bases.json: equipment bases: armour/evasion/energy shield/ward ranges,
//   weapon damage, attack time (ms), crit (hundredths of a %), level and
//   attribute requirements.
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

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
 */
export function baseTips (t, itText, passiveText, names) {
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

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const at = process.argv.indexOf('--steam')
  const game = await openGame('poe1', at > 0 ? { steam: process.argv[at + 1] } : {})
  const [bases, classes, armour, weapons, requirements, currency, tattoos, overrides, limits, stats, strings] = await Promise.all([
    game.table('BaseItemTypes', ['Id', 'Name', 'DropLevel', 'ItemClassesKey']),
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
  const out = baseTips({ bases, classes, armour, weapons, requirements, currency, tattoos, overrides, limits, stats }, id => itTexts.get(id), passive, names)
  const sorted = (o) => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a < b ? -1 : 1))
  for (const [file, data] of [['items.json', out.items], ['bases.json', out.bases]]) {
    const json = JSON.stringify(sorted(data))
    writeFileSync(join(OUT, file), json)
    console.log(`${file}: ${Object.keys(data).length} entries, ${(json.length / 1024).toFixed(0)} KB, patch ${game.version}`)
  }
  const none = appItems.filter(i => i.namespace === 'ITEM' && !i.craftable && !out.items[i.name] && !out.bases[i.name]).map(i => i.name)
  console.log(`Items in the app with no tooltip: ${none.join(', ') || 'none'}`)
}
