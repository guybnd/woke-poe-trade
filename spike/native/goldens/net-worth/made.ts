// Made-up stashes and poe.ninja downloads for both games: real names and art,
// made-up amounts and prices. Nobody's own stash.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { ITEM_BY_REF } from '@/assets/data'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { random } from '../sessions/made'
import type { Random } from '../sessions/made'

export { random }
export type { Random }
export function save (name: string, lines: unknown[]) {
  fs.writeFileSync(path.join(__dirname, `${name}.ndjson.gz`), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${name}: ${lines.length} lines`)
}

type G = Array<number | null>
const GRAPHS: G[] = [[1, 2, 3, 4, 5, 6, 7], [0, 0, 0, 0, 0, 0, 0], [null, null, null, null, 0, 1, 2], [null, 0, null, 1, null, null, 3], [null, null, null, null, null, null, 0], [0, 1, 0, 2, 1, 900, 950], [0, 1, 0, 2, 1, 0, 8000],
  [0, 1, 2, 900, 950, 940, 930], [], [0, 5, -20, -45.5, -60, -70, -100], [null, null, null, null, null, null, null], [0, 3, 5, 5, 9, 12, null], [1, 2], [0, -3, -8, -12, -15, -20, -28], [0, 0, 0, 0, 0, 0, 0], [2, 1, 3, 2, 4, 1, 0], [0, null, null, 0, 0, null, 700]]

const POE1 = {
  Currency: ['Divine Orb', 'Exalted Orb', 'Mirror of Kalandra', 'Orb of Annulment', 'Stacked Deck', 'Orb of Alteration', 'Alteration Shard', 'Chaos Orb'],
  Fragment: ['Mortal Fragment', "Al-Hezmin's Crest", 'Simulacrum', "The Maven's Writ"],
  Scarab: ['Ambush Scarab', 'Titanic Scarab'],
  Omen: ['Omen of Fortune'],
  Essence: ['Deafening Essence of Greed'],
  Artifact: ['Exotic Coinage'],
  DivinationCard: ['The Doctor', 'Rain of Chaos', 'Humility', 'The Nurse', 'Loyalty', 'Rain Tempter', 'Thirst for Knowledge', 'The Lover'],
  Map: ['Strand Map', 'Map (Tier 16)', 'The Purifier Map (Tier 16)', 'Drox Map (Tier 16)'],
  BlightedMap: ['Blighted Strand Map'],
  Wombgift: ['Ancient Wombgift', 'Lavish Wombgift'],
  UniqueArmour: ["Kaom's Heart", 'Tabula Rasa', 'Goldrim', "Foulborn Kaom's Heart"],
  UniqueWeapon: ['Arborix', 'Death\'s Harp'],
  UniqueAccessory: ['Headhunter', 'Mageblood', 'Foulborn Mageblood', 'Screams of the Desiccated', 'Bated Breath'],
  UniqueJewel: ["Watcher's Eye", 'Grand Spectrum', 'Forbidden Flame', 'Forbidden Flesh', 'Lioneye\'s Fall'],
  SkillGem: ['Empower Support', 'Awakened Multistrike Support', 'Fireball', 'Enlighten Support'],
  BaseType: ['Vaal Regalia', 'Stygian Vise'],
  ValdoMap: ['Tempting Vine', 'Torture Cage'],
  ForbiddenJewel: ['Unnatural Strength', 'Avatar of the Slaughter'],
  ShrineBelt: ['Screams of the Desiccated']
}
const POE2 = {
  Currency: ['Divine Orb', 'Exalted Orb', 'Mirror of Kalandra', 'Orb of Annulment', 'Chaos Orb', 'Regal Orb'],
  Fragments: ['Breachstone', 'Simulacrum', 'Expedition Logbook'],
  Runes: ['Iron Rune', 'Greater Iron Rune'],
  Ritual: ['Omen of Sinistral Alchemy', 'Omen of Whittling'],
  Essences: ['Essence of the Body', 'Perfect Essence of Haste'],
  UniqueArmour: ["Kaom's Heart", "Atziri's Disdain", 'Constricting Command'],
  UniqueAccessory: ['Headhunter', 'Mageblood', "Yriel's Fostering"],
  UniqueJewel: ['Heart of the Well', 'Megalomaniac', 'Grand Spectrum'],
  UniqueSanctumRelic: ['The Desperate Alliance'],
  LineageSupportGems: ["Dialla's Desire", "Rakiata's Flow"]
}
const VARIANTS: Record<string, string[]> = {
  "Kaom's Heart": ['', '5L', '6L'], 'Tabula Rasa': ['6L', '5L'], Arborix: ['Imperial Bow', 'Imperial Bow, 5L', 'Imperial Bow, 6L'], "Death's Harp": ['Death Bow', 'Death Bow, 6L', 'Imperial Bow, 6L', 'Imperial Bow, 5L'],
  Mageblood: ['2 Flasks, Heavy Belt', '4 Flasks, Heavy Belt', '5 Flasks, Heavy Belt', '1 Flask, Heavy Belt'], 'Foulborn Mageblood': ['4 Flasks, Heavy Belt'],
  'Grand Spectrum': ['Endurance, Crimson Jewel', 'Life, Crimson Jewel', 'Mana, Cobalt Jewel'], 'Screams of the Desiccated': ['', 'Gloom', 'Gloom, Impenetrable', 'Acceleration, Gloom'],
  'Empower Support': ['1', '3', '4c', '1/20'], 'Enlighten Support': ['3', '4c'], 'Awakened Multistrike Support': ['1', '5', '5/20', '6/20c'], Fireball: ['1', '1/20', '20', '20/20', '21/20c', '21/23c'],
  'Vaal Regalia': ['86', '84, Shaper', 'Shaper 85'], 'Stygian Vise': ['86', 'Elder 86', 'Elderly', 'Something'], 'Tempting Vine': ['T0'], 'Torture Cage': ['T0'],
  'Unnatural Strength': ['Forbidden Flame, Unnatural Strength', 'Forbidden Flesh, Unnatural Strength'], 'Avatar of the Slaughter': ['Forbidden Flame, Avatar of the Slaughter'],
  'Ancient Wombgift': ['40', '68', '75', '84'], 'Lavish Wombgift': ['40', '84']
}
const VARIANTS2: Record<string, string[]> = { 'Constricting Command': ['Runemastered Viper Cap', 'Viper Cap'], "Atziri's Disdain": ['Runeforged Gold Circlet'], "Kaom's Heart": ['', 'Runemastered Conqueror Plate'], 'Grand Spectrum': ['Ruby', 'Emerald'], 'The Desperate Alliance': ['Relic'] }

/** `usual`: each row's price, kept from one download to the next. */
export function download (r: Random, poe2: boolean, days: number, usual: Map<string, number>) {
  const cut = (g: G): G => g.length === 7 ? g.map((v, i) => i < 7 - days ? null : v) : g
  const divine = r.one([0.5, 20, 150.4, 187.25, 900])
  const cats = Object.entries(poe2 ? POE2 : POE1).flatMap(([type, names]) => {
    if (type !== 'Currency' && r.rnd() < 0.05) return []
    const rows = names.filter(n => n === 'Divine Orb' ? r.rnd() < 0.95 : r.rnd() < 0.92).flatMap(n => ((poe2 ? VARIANTS2 : VARIANTS)[n] ?? ['']).filter(() => r.rnd() < 0.88).map(v => {
      const id = `${type}|${n}|${v}`
      const was = usual.get(id) ?? r.one([0.004, 0.4, 1, 3.5, 12, 87.25, 400, 3000]) * (0.5 + r.rnd())
      usual.set(id, was)
      const chaos = n === 'Divine Orb' ? divine : r.rnd() < 0.2 ? was * r.one([5, 6, 40, 60, 900]) : was * (0.9 + r.rnd() / 5)
      return JSON.stringify({ name: n, ...(v ? { variant: v } : {}), chaos, ...(r.rnd() < 0.05 ? {} : { graph: cut(r.one(GRAPHS)) }) })
    }))
    return [`{"type":"${type}","lines":[${rows.join(',')}]}`]
  })
  return `{"live":true,"overviews":[${cats.join(',')}]}`
}

const icon = (name: string) => ITEM_BY_REF('UNIQUE', name)?.[0]?.icon ?? ''
const ELDER = 'Map is occupied by The Purifier'
const lower = <T>(o: T) => JSON.parse(JSON.stringify(o)) as T

/** One of everything a stash can hold, and the odd thing it shouldn't. */
export function item (r: Random, poe2: boolean): any {
  const it = (o: any) => ({ name: '', typeLine: '', baseType: o.typeLine ?? '', frame: 0, stack: 1, icon: `https://web.poecdn.com/${(o.name || o.typeLine || '').replace(/\W/g, '')}.png?v=1`, ...o })
  const lists = poe2 ? POE2 : POE1
  const uniques = Object.entries(lists).filter(([k]) => k.startsWith('Unique')).flatMap(([, v]) => v)
  const kind = r.upto(poe2 ? 7 : 14)
  if (kind <= 2) {
    const [type, names] = r.one(Object.entries(lists).filter(([k]) => !k.startsWith('Unique') && !['SkillGem', 'BaseType', 'ValdoMap', 'ForbiddenJewel', 'ShrineBelt', 'Wombgift'].includes(k)))
    return it({ typeLine: r.one([...names, 'Unlisted Thing']), frame: type === 'DivinationCard' ? 6 : type === 'Map' || type === 'BlightedMap' ? 0 : 5, stack: 1 + r.upto(40), ...(type === 'Map' && r.rnd() < 0.5 ? { mapTier: 16 } : {}) })
  }
  if (kind <= 4) {
    const name = r.one([...uniques, 'Unknown Unique'])
    const base = ITEM_BY_REF('UNIQUE', name)?.[0]?.unique?.base ?? r.one(['Imperial Bow', 'Leather Belt'])
    const mods = name.endsWith('Mageblood') ? [`Leftmost ${r.one([1, 2, 4, 5])} Magic Utility Flasks constantly apply their Flask Effects to you`]
      : name === 'Grand Spectrum' ? [r.one(['+1 to Minimum Endurance Charges per Grand Spectrum', '5% increased Maximum Life per Grand Spectrum', 'Gain 30 Mana per Grand Spectrum', 'Minions have +5% to Critical Strike Multiplier per Grand Spectrum'])]
        : name.startsWith('Forbidden') ? [`Allocates ${r.one(['Unnatural Strength', 'Avatar of the Slaughter', 'Nothing Listed'])} if you have the matching modifier on Forbidden ${r.one(['Flame', 'Flesh'])}`]
          : name.startsWith('Screams') ? r.one([['You have Gloom Shrine Buff while affected by no Flasks'], ['Players have Impenetrable Shrine Buff while affected by no Flasks', 'You have Gloom Shrine Buff while affected by no Flasks'], ['You have New Shrine Buff while affected by no Flasks'], ['+40 to maximum Life']]) : ['+40 to maximum Life']
    return it({ name, typeLine: poe2 && r.rnd() < 0.3 ? r.one(['Runemastered Viper Cap', 'Viper Cap', 'Runemastered Conqueror Plate']) : base, baseType: base, frame: r.one([3, 3, 3, 9, 10]), icon: icon(name) || 'x.png', ilvl: 84, ...(r.rnd() < 0.85 ? { mods } : {}), ...(!poe2 && r.rnd() < 0.5 ? { links: r.one([0, 4, 5, 6]) } : {}), corrupted: r.rnd() < 0.2 })
  }
  if (kind === 5) {
    // Unidentified: only the base and its own art.
    const name = r.one([...uniques, r.one([...VARIABLE_ITEMS]), r.one(uniquesOnBase(r.one(poe2 ? ['Heavy Belt', 'Ruby'] : ['Leather Belt', 'Heavy Belt', 'Crimson Jewel', 'Gavel'])))])
    const base = ITEM_BY_REF('UNIQUE', name)?.[0]?.unique?.base ?? 'Leather Belt'
    return it({ typeLine: base, baseType: r.rnd() < 0.8 ? base : '', frame: 3, icon: (icon(name) || 'gone.png') + r.one(['', '?w=2']), ilvl: 80 })
  }
  if (kind === 6) {
    if (poe2) return it({ typeLine: r.one([...POE2.LineageSupportGems, 'Fireball']), frame: 4, gemLevel: r.one([1, 20, 21]), quality: r.one([0, 20]), corrupted: r.rnd() < 0.3 })
    return it({ typeLine: r.one([...POE1.SkillGem, 'Spark']), frame: 4, ...(r.rnd() < 0.9 ? { gemLevel: r.one([1, 3, 4, 5, 6, 12, 20, 21]) } : {}), ...(r.rnd() < 0.7 ? { quality: r.one([0, 5, 16, 20, 23]) } : {}), corrupted: r.rnd() < 0.4 })
  }
  if (kind === 7) return it({ name: r.one(['', 'Foul Trap', 'Dire Bane']), typeLine: r.one(['Strand Map', 'Blighted Strand Map', 'Blight-ravaged Strand Map', 'Superior Blighted Strand Map']), baseType: r.one(['Strand Map', 'Strand Map', 'Blighted Strand Map']), frame: r.one([1, 2]), mapTier: r.one([14, 16]), ...(r.rnd() < 0.3 ? { mods: [r.one([ELDER, "Map contains Drox's Citadel"])] } : {}) })
  if (kind === 8) return it({ name: r.one(['', 'Foul Trap']), typeLine: r.one(['Map (Tier 16)', 'Shaped Map (Tier 16) of Woe', 'Nightmare Map']), baseType: r.one(['Map (Tier 16)', 'Map (Tier 16)', 'Nightmare Map']), frame: r.one([1, 2]), ...(r.rnd() < 0.5 ? { mods: ['+20% more monsters', r.one([` ${ELDER} `, "Map contains Drox's Citadel", 'map contains baran\'s citadel', 'Map contains Someone\'s Citadel'])] } : {}) })
  if (kind === 9) return it({ name: `${r.one(['Doom', 'Woe'])} ${r.one(['Shell', 'Coat', 'Éclat'])}`, typeLine: r.one(['Vaal Regalia', 'Stygian Vise']), frame: r.one([1, 2, 2]), ilvl: 86, mods: ['+90 to maximum Life'] })
  if (kind === 10) return it({ typeLine: r.one(['Vaal Regalia', 'Stygian Vise', 'Simple Robe']), frame: 0, ilvl: r.one([70, 86]) })
  if (kind === 11) return it({ typeLine: r.one(['Ancient Wombgift', 'Lavish Wombgift']), frame: r.one([5, 0]), stack: 1 + r.upto(4), ...(r.rnd() < 0.85 ? { ilvl: r.one([0, 30, 40, 70, 80, 82, 84, 90]) } : {}) })
  if (kind === 12) return it({ name: r.one(['Tempting Vine', 'Torture Cage', 'Else', '']), typeLine: 'Valdo Map', frame: 3 - 3 * r.upto(2) })
  return it({ typeLine: r.one(['Orb of Alteration', 'Divine Orb', 'Chaos Orb', 'Rain Tempter', 'Loyalty']), frame: 5, stack: 1 + r.upto(5000) })
}

/** The next read of it: some of it gone, some new, some moved to another tab. */
export function next (r: Random, poe2: boolean, tabs: any[] | null): any[] {
  if (!tabs) return Array.from({ length: 1 + r.upto(4) }, (_, i) => ({ id: `t${i}`, name: r.one(['$', 'Dump', 'Maps', `Tab ${i}`]), type: r.one(['QuadStash', 'CurrencyStash', 'PremiumStash']), colour: r.one([null, '#ff0000']), readAt: 1, items: Array.from({ length: r.upto(30) }, () => item(r, poe2)) }))
  const out = lower(tabs)
  for (const t of out) {
    t.items = t.items.filter(() => r.rnd() < 0.85)
    for (const i of t.items) {
      if (r.rnd() < 0.2 && i.stack > 1) i.stack = 1 + r.upto(i.stack * 2)
      // It was identified.
      if (i.frame === 3 && !i.name && r.rnd() < 0.4) { const n = uniquesOnBase(i.typeLine).filter(u => i.icon.startsWith(icon(u)) && icon(u))[0]; if (n) { i.name = n; if (n === 'Mageblood') i.mods = ['Leftmost 4 Magic Utility Flasks constantly apply their Flask Effects to you'] } }
    }
    while (r.rnd() < 0.7) t.items.push(item(r, poe2))
  }
  if (out.length > 1 && out[0].items.length) out[1].items.push(out[0].items.pop())
  return out
}
