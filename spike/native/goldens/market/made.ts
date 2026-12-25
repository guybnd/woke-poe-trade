// Made-up poe.ninja downloads of both games, with everything a real one has:
// gaps, steps, categories twice, variants, a category newer than the league.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'

export function random (seed: number) {
  const rnd = () => {
    seed = (seed + 0x6D2B79F5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  return { rnd, one: <T>(l: readonly T[]): T => l[Math.floor(rnd() * l.length)], upto: (n: number) => Math.floor(rnd() * n) }
}
export type Random = ReturnType<typeof random>

export function save (name: string, lines: unknown[]) {
  fs.writeFileSync(path.join(__dirname, `${name}.ndjson.gz`), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
  console.log(`${name}: ${lines.length} lines`)
}

type G = Array<number | null>
const GRAPHS: G[] = [[1, 2, 3, 4, 5, 6, 7], [0, 0, 0, 0, 0, 0, 0], [null, null, null, null, 0, 1, 2], [null, 0, null, 1, null, null, 3], [null, null, null, null, null, null, 0], [0, 1, 0, 2, 1, 900, 950], [0, 1, 0, 2, 1, 0, 8000], [], [0, 5, -20, -45.5, -60, -70, -100], [null, null, null, null, null, null, null], [0, 3, 5, 5, 9, 12, null], [1, 2]]

export const NAMES = {
  poe1: {
    Currency: ['Divine Orb', 'Exalted Orb', 'Mirror of Kalandra', 'Orb of Annulment', 'Chaos Orb', 'Stacked Deck', 'Orb of Alteration', "Hinekora's Lock"],
    Fragment: ['Mortal Fragment', 'Sacrifice at Midnight', "Al-Hezmin's Crest", 'Simulacrum'],
    Scarab: ['Ambush Scarab', 'Titanic Scarab', 'Divination Scarab of The Cloister'],
    DivinationCard: ['The Doctor', 'The Fiend', 'Rain of Chaos', 'Humility', 'The Nurse', 'House of Mirrors', 'The Lover', "Emperor's Luck"],
    UniqueArmour: ["Kaom's Heart", 'Tabula Rasa', 'Shavronne\'s Wrappings', "Foulborn Kaom's Heart", 'Black Mórrigan'],
    UniqueJewel: ["Watcher's Eye", 'Foulborn Sublime Vision', 'Sublime Vision'],
    SkillGem: ['Empower Support', 'Minion Damage Support', 'Fireball'],
    BaseType: ['Vaal Regalia'],
    ValdoMap: ['Mage Map'],
    ScourgeRune: ['Rune of Wisps', 'Rune of Ash']
  },
  poe2: {
    Currency: ['Divine Orb', 'Exalted Orb', 'Mirror of Kalandra', 'Orb of Annulment', 'Chaos Orb', 'Regal Orb', "Hinekora's Lock"],
    Fragments: ['Breachstone', 'Simulacrum', 'Expedition Logbook'],
    Runes: ['Iron Rune', 'Greater Iron Rune', 'Farrul\'s Rune of Grace'],
    Ritual: ['Omen of Sinistral Alchemy', 'Omen of Whittling'],
    Essences: ['Essence of the Body', 'Perfect Essence of Haste'],
    UniqueArmour: ["Kaom's Heart", 'Atziri\'s Disdain', "Foulborn Kaom's Heart"],
    UniqueSanctumRelic: ['The Desperate Alliance'],
    LineageSupportGems: ["Dialla's Desire", "Rakiata's Flow"],
    NewThings: ['Shiny Thing', 'Dull Thing']
  }
} as const

export interface Made { text: string, divine: number, exalt: number }
/** `days`: how many days the league has prices for. */
export function download (r: Random, poe2: boolean, days = 7, rates?: { divine: number, exalt: number }): Made {
  const divine = rates?.divine ?? r.one([0.5, 20, 150.4, 187.25, 999.6])
  const exalt = rates?.exalt ?? r.one([0.043, 0.11, 9])
  const cut = (g: G): G => g.length === 7 ? g.map((v, i) => i < 7 - days ? null : v) : g
  const variants: Record<string, string[]> = poe2
    ? { UniqueArmour: ['Runemastered Viper Cap', 'Viper Cap', ''], UniqueSanctumRelic: ['Relic'] }
    : { UniqueArmour: ['', '5L', '6L'], UniqueJewel: ['', 'Wrath, Chaos'], SkillGem: ['1', '20/20', '21/20c', '4c'], BaseType: ['86', '84, Shaper'] }
  const row = (type: string, name: string, variant: string) => {
    const chaos = name === 'Divine Orb' && !variant ? divine : name === 'Exalted Orb' ? exalt : r.one([0.004, 0.4, 1, 3.5, 12, 87.25, 400, 3000, 52000]) * (0.5 + r.rnd())
    return JSON.stringify({
      name, ...(variant ? { variant } : {}), chaos, ...(r.rnd() < 0.04 ? {} : { graph: cut(r.one(GRAPHS)) }),
      ...(poe2 && !type.startsWith('Unique') && r.rnd() < 0.8 ? { vol: r.one([0, 0.01, 0.049, 0.05, 1.5, 330]) } : {}),
      ...(poe2 && type.startsWith('Unique') ? { list: r.one([0, 1, 30, 412]) } : {})
    })
  }
  const cats = Object.entries(NAMES[poe2 ? 'poe2' : 'poe1']).flatMap(([type, names]) => {
    if (type !== 'Currency' && r.rnd() < 0.08) return []
    const rows = names.filter(n => n === 'Divine Orb' || n === 'Exalted Orb' || r.rnd() < 0.85).flatMap(n => (variants[type] ?? ['']).filter(v => !variants[type] || variants[type].length === 1 || r.rnd() < 0.7).map(v => row(type, n, v)))
    if (r.rnd() < 0.2 && rows.length) rows.push(rows[0])
    const cat = `{"type":"${type}","lines":[${rows.join(',')}]}`
    return type === 'Currency' && r.rnd() < 0.5 ? [cat, cat] : [cat]
  })
  if (poe2 && r.rnd() < 0.5) cats.push(`{"type":"Runes","est":1,"lines":[${JSON.stringify({ name: 'Lost Rune', chaos: 4, est: 'day1' })},${JSON.stringify({ name: 'Iron Rune', chaos: 7, est: 'day1' })}]}`)
  return { text: `{"live":true,"overviews":[${cats.join(',')}]}`, divine, exalt }
}
