// Two quick numbers in Ctrl+Space (Guy's B picks, 17 Dec), PoE 1 and PoE 2:
//   "dps 45-87 1.5", "dps 45-87 + 10-20 1.5": a weapon's DPS from its damage
//     ranges and attacks a second, Enter copies it.
//   "xp 92 t15", "xp 92 82": the experience you keep at your level in an
//     area. PoE 1 with the game's formula; PoE 2's isn't published, so its card
//     gives the area level and the gap only.
// Plain functions, so they test without the palette.
import { xpMultiplier, xpSafeRange } from '../../campaign/route-parse'
import type { Lookup, LookupRow } from './types'

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const fixed = (n: number) => n.toFixed(1)

export interface DpsAnswer { ranges: Array<[number, number]>, aps: number, phys: number, ele: number, total: number }

/** "45-87 + 10-20 1.5" -> each range's DPS (the first is physical). */
export function readDps (text: string): DpsAnswer | null {
  const t = norm(text).replace(/\s*-\s*/g, '-').replace(/\s*\+\s*/g, ' ')
  const ranges: Array<[number, number]> = []
  let aps: number | null = null
  for (const w of t.split(' ')) {
    const r = /^(\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)$/.exec(w)
    if (r) ranges.push([Number(r[1]), Number(r[2])])
    else if (/^\d+(?:\.\d+)?$/.test(w) && aps == null) aps = Number(w)
    else if (!/^(aps|phys|physical|ele|elemental|fire|cold|lightning|chaos)$/.test(w)) return null
  }
  if (!ranges.length || aps == null || aps <= 0 || aps > 10) return null
  const dps = ([a, b]: [number, number]) => (a + b) / 2 * aps!
  const phys = dps(ranges[0])
  const ele = ranges.slice(1).reduce((s, r) => s + dps(r), 0)
  return { ranges, aps, phys, ele, total: phys + ele }
}

export const dpsLookup: Lookup = (query) => {
  const m = /^(?:dps|pdps|weapon dps) (.+)$/.exec(norm(query))
  const a = m && readDps(m[1])
  if (!a) return []
  const rows: LookupRow[] = [
    { label: 'Physical', value: fixed(a.phys), note: `(${a.ranges[0][0]} + ${a.ranges[0][1]}) / 2 × ${a.aps}` },
    ...a.ranges.length > 1 ? [{ label: 'Other damage', value: fixed(a.ele), note: a.ranges.slice(1).map(r => r.join('-')).join(' + ') }] : [],
    { label: 'Attacks a second', value: a.aps.toFixed(2) },
    { label: 'At 20% quality', value: fixed(a.phys * 1.2 + a.ele), note: 'if it has none now: physical × 1.2', dim: true }
  ]
  const total = fixed(a.total)
  return [{
    id: `dps:${total}`,
    group: 'Answer',
    name: `${total} DPS`,
    sub: 'Enter copies it',
    icon: 'fas fa-calculator',
    sections: [{ rows }],
    actions: [{ label: 'Copy', copy: total }]
  }]
}

export type XpGame = 'poe1' | 'poe2'

// A map's area level: PoE 1 T1 68 .. T16 83, T17 84; PoE 2 waystones 64 + tier.
export const tierArea = (game: XpGame, tier: number) => (game === 'poe1' ? 67 : 64) + tier
const maxTier = (game: XpGame) => game === 'poe1' ? 17 : 16

// PoE 1 counts monster levels over 70 as lower for the penalty (the wiki's
// table: 71 -> 70.94, 78 -> 75.84, 83 -> 77.54).
export function effectiveArea (area: number): number {
  return area > 70 ? -0.03 * area * area + 5.17 * area - 144.9 : area
}

/** PoE 1's share of experience kept, 0 to 1, before the extra penalty at 95+. */
export function poe1Xp (level: number, area: number): number {
  const eff = effectiveArea(area)
  // xpMultiplier floors nothing, so the fractional level works as is.
  return xpMultiplier(level, eff)
}

export function xpLookup (game: XpGame): Lookup {
  return (query) => {
    const m = /^(?:xp|exp|experience) (\d{1,3}) (?:(?:t|tier ?)(\d{1,2})|(?:area ?(?:level ?)?|al ?)?(\d{1,2}))$/.exec(norm(query))
    if (!m) return []
    const level = Number(m[1])
    const tier = m[2] != null ? Number(m[2]) : null
    if (level < 1 || level > 100 || (tier != null && (tier < 1 || tier > maxTier(game)))) return []
    const area = tier != null ? tierArea(game, tier) : Number(m[3])
    if (area < 1 || area > 90) return []
    const where = tier != null ? `tier ${tier}` : `area level ${area}`
    const gap = level - area
    if (game === 'poe2') {
      return [{
        id: `xp:poe2:${level}:${area}`,
        group: 'Answer',
        name: `Level ${level} in ${where}`,
        sub: `area level ${area} · ${gap > 0 ? `${gap} over` : gap < 0 ? `${-gap} under` : 'level with it'}`,
        icon: 'fas fa-chart-line',
        sections: [
          { rows: [{ label: 'Area level', value: String(area), note: tier != null ? `waystone tier ${tier}` : undefined }, { label: 'Your level', value: String(level), note: gap === 0 ? 'level with the area' : `${Math.abs(gap)} ${gap > 0 ? 'over' : 'under'} it` }] },
          { text: ['PoE 2\'s experience penalty isn\'t published, so no percentage: the further over the area level you are, the less you get.'] }
        ],
        actions: []
      }]
    }
    const kept = poe1Xp(level, area)
    const eff = effectiveArea(area)
    const pct = (n: number) => `${Math.round(n * 100)}%`
    const rows: LookupRow[] = [
      { label: 'Area level', value: String(area), note: tier != null ? `tier ${tier}` : undefined },
      ...area > 70 ? [{ label: 'Counts as', value: eff.toFixed(1), note: 'area levels over 70 count lower', dim: true }] : [],
      { label: 'Safe range', value: `±${xpSafeRange(level)}`, note: '3 + level / 16' }
    ]
    if (tier != null) {
      for (const t of [tier - 1, tier + 1]) {
        if (t >= 1 && t <= maxTier(game)) rows.push({ label: `In tier ${t}`, value: pct(poe1Xp(level, tierArea(game, t))), note: `area ${tierArea(game, t)}` })
      }
    }
    return [{
      id: `xp:poe1:${level}:${area}`,
      group: 'Answer',
      name: `${pct(kept)} experience`,
      sub: `level ${level} · ${where}${tier != null ? ` (area ${area})` : ''}`,
      icon: 'fas fa-chart-line',
      sections: [
        { rows },
        { text: [level >= 95 ? 'From level 95 the game takes more on top of this; it isn\'t counted here.' : 'Your experience after the level gap, before deaths.'] }
      ],
      actions: []
    }]
  }
}
