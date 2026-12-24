// A weapon's damage block in the Craft tool, before and after a press. The
// copy shows the weapon's numbers with its mods already in, so the base is
// worked back out of them (base = shown / (1 + increased) - added), and the
// shared weaponStats (ui/tooltip/weapon-stats.ts) puts any set of mod lines
// back on it. Same reading in both games.
import { weaponStats, type WeaponStats } from '@/web/woke/ui/tooltip/weapon-stats'
import type { TipBase } from '@/web/woke/ui/tooltip/tip-content'

const NUM = '(\\d[\\d,]*(?:\\.\\d+)?)'
const num = (s: string) => Number(s.replace(/,/g, ''))

export interface WeaponBase {
  base: TipBase
  quality: number
  // Lines that stay whatever is crafted: implicits, an enchant.
  fixed: string[]
  // The base's own fire, cold, lightning or chaos damage (44 PoE 2 bases have some), as added damage lines.
  own: string[]
}

/** An item line without its roll range or marker: "151(135-154)% increased X (rune)" -> "151% increased X". */
export function cleanLine (line: string) {
  return line
    .replace(/ \((?:desecrated|fractured|crafted|rune|implicit|enchant|augmented)\)$/, '')
    .replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1')
}

/** The implicit lines of an advanced copy ({ Implicit Modifier } sections); `corrupted`: those a
 *  Vaal Orb gave it instead ({ Corruption Implicit Modifier }, PoE 1). */
export function implicitLines (text: string, corrupted = false): string[] {
  const out: string[] = []
  const head = corrupted ? /^\{ Corruption Implicit Modifier\b/ : /^\{ Implicit Modifier\b/
  let on = false
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim()
    if (line.startsWith('{')) { on = head.test(line); continue }
    if (line.startsWith('--------') || !line) { on = false; continue }
    if (on && !line.startsWith('(')) out.push(cleanLine(line))
  }
  return out
}

const prop = (text: string, re: RegExp) => re.exec(text)

// PoE 2's damage past physical: "Lightning Damage: 16-246 (lightning)", or on one
// line "Elemental Damage: 27-36 (fire), 9-13 (cold)". (PoE 1's names no type, and
// none of its bases has any.)
function otherDamage (text: string): Array<[string, number, number]> {
  const out: Array<[string, number, number]> = []
  for (const line of text.match(/^(?:Fire|Cold|Lightning|Chaos|Elemental) Damage: .+$/gm) ?? []) {
    for (const m of line.matchAll(new RegExp(`${NUM}-${NUM} \\((fire|cold|lightning|chaos)\\)`, 'g'))) out.push([m[3][0].toUpperCase() + m[3].slice(1), num(m[1]), num(m[2])])
  }
  return out
}

/**
 * The weapon's base worked out of its copy and the mod lines it has now
 * (`lines`: its prefixes, suffixes and runes, clean). null for anything that
 * isn't a weapon with a damage block.
 */
export function weaponBaseOf (text: string, lines: string[]): WeaponBase | null {
  const aps = prop(text, new RegExp(`^Attacks per Second: ${NUM}`, 'm'))
  if (!aps) return null
  const phys = prop(text, new RegExp(`^Physical Damage: ${NUM}-${NUM}`, 'm'))
  const crit = prop(text, new RegExp(`^Critical (?:Hit|Strike) Chance: ${NUM}%`, 'm'))
  const q = prop(text, /^Quality: \+(\d+)%/m)
  const quality = q ? num(q[1]) : 0
  const fixed = [...implicitLines(text), ...implicitLines(text, true)]
  const sum = (re: RegExp) => [...fixed, ...lines].reduce((n, l) => { const m = re.exec(l); return m ? n + Number(m[1]) * (m[2] === 'reduced' ? -1 : 1) : n }, 0)
  const incPhys = sum(/^(\d+(?:\.\d+)?)% (increased|reduced) Physical Damage$/)
  const incSpeed = sum(/^(\d+(?:\.\d+)?)% (increased|reduced) Attack Speed$/)
  const incCrit = sum(/^(\d+(?:\.\d+)?)% (increased|reduced) Critical (?:Hit|Strike) Chance$/)
  const flatCrit = [...fixed, ...lines].reduce((n, l) => { const m = /^\+(\d+(?:\.\d+)?)% to Critical (?:Hit|Strike) Chance$/.exec(l); return m ? n + Number(m[1]) : n }, 0)
  const added = lines.concat(fixed).reduce<[number, number]>((n, l) => { const m = /^Adds (\d+) to (\d+) Physical Damage$/.exec(l); return m ? [n[0] + Number(m[1]), n[1] + Number(m[2])] : n }, [0, 0])
  // Quality is its own multiplier (weapon-stats.ts).
  const more = (1 + incPhys / 100) * (1 + quality / 100)
  const ph: [number, number] = phys ? [Math.max(0, num(phys[1]) / more - added[0]), Math.max(0, num(phys[2]) / more - added[1])] : [0, 0]
  const own = otherDamage(text).flatMap(([type, lo, hi]) => {
    const add = [...fixed, ...lines].reduce<[number, number]>((n, l) => { const m = /^Adds (\d+) to (\d+) (\w+) Damage$/i.exec(l); return m && m[3] === type ? [n[0] + Number(m[1]), n[1] + Number(m[2])] : n }, [0, 0])
    const [a, b] = [Math.max(0, lo - add[0]), Math.max(0, hi - add[1])]
    return b > 0 ? [`Adds ${a} to ${b} ${type} Damage`] : []
  })
  const rate = num(aps[1]) / (1 + incSpeed / 100)
  const cr = crit ? (num(crit[1]) / (1 + incCrit / 100) - flatCrit) * 100 : 0
  return { base: { ph, at: 1000 / rate, cr: Math.max(0, cr) }, quality, fixed, own }
}

/** The weapon's damage block with these mod lines (clean). */
export function weaponWith (w: WeaponBase, lines: string[]): WeaponStats | null {
  return weaponStats(w.base, [...w.fixed, ...w.own, ...lines], w.quality)
}
