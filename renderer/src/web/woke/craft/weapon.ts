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
}

/** An item line without its roll range or marker: "151(135-154)% increased X (rune)" -> "151% increased X". */
export function cleanLine (line: string) {
  return line
    .replace(/ \((?:desecrated|fractured|crafted|rune|implicit|enchant|augmented)\)$/, '')
    .replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1')
}

/** The implicit lines of an advanced copy ({ Implicit Modifier } sections). */
export function implicitLines (text: string): string[] {
  const out: string[] = []
  let on = false
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim()
    if (line.startsWith('{')) { on = /^\{ Implicit Modifier\b/.test(line); continue }
    if (line.startsWith('--------') || !line) { on = false; continue }
    if (on && !line.startsWith('(')) out.push(cleanLine(line))
  }
  return out
}

const prop = (text: string, re: RegExp) => re.exec(text)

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
  const fixed = implicitLines(text)
  const sum = (re: RegExp) => [...fixed, ...lines].reduce((n, l) => { const m = re.exec(l); return m ? n + Number(m[1]) * (m[2] === 'reduced' ? -1 : 1) : n }, 0)
  const incPhys = sum(/^(\d+(?:\.\d+)?)% (increased|reduced) Physical Damage$/)
  const incSpeed = sum(/^(\d+(?:\.\d+)?)% (increased|reduced) Attack Speed$/)
  const incCrit = sum(/^(\d+(?:\.\d+)?)% (increased|reduced) Critical (?:Hit|Strike) Chance$/)
  const flatCrit = [...fixed, ...lines].reduce((n, l) => { const m = /^\+(\d+(?:\.\d+)?)% to Critical (?:Hit|Strike) Chance$/.exec(l); return m ? n + Number(m[1]) : n }, 0)
  const added = lines.concat(fixed).reduce<[number, number]>((n, l) => { const m = /^Adds (\d+) to (\d+) Physical Damage$/.exec(l); return m ? [n[0] + Number(m[1]), n[1] + Number(m[2])] : n }, [0, 0])
  // Quality is its own multiplier (weapon-stats.ts).
  const more = (1 + incPhys / 100) * (1 + quality / 100)
  const ph: [number, number] = phys ? [Math.max(0, num(phys[1]) / more - added[0]), Math.max(0, num(phys[2]) / more - added[1])] : [0, 0]
  const rate = num(aps[1]) / (1 + incSpeed / 100)
  const cr = crit ? (num(crit[1]) / (1 + incCrit / 100) - flatCrit) * 100 : 0
  return { base: { ph, at: 1000 / rate, cr: Math.max(0, cr) }, quality, fixed }
}

/** The weapon's damage block with these mod lines (clean). */
export function weaponWith (w: WeaponBase, lines: string[]): WeaponStats | null {
  return weaponStats(w.base, [...w.fixed, ...lines], w.quality)
}
