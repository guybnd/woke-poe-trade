// An armour piece's Armour, Evasion and Energy Shield in the Craft tool, before
// and after a press. Like weapon.ts: the copy shows them with the item's local
// mods already in, so the base is worked back out
// (base = shown / (1 + increased / 100) / (1 + quality / 100) - added) and any
// set of mod lines is put back on it. Same wording in both games. Quality is its
// own multiplier in both games (live listings, 20 Dec: number-breakdown.ts).

const NUM = '(\\d[\\d,]*)'
const num = (s: string) => Number(s.replace(/,/g, ''))

export type DefenceKey = 'ar' | 'ev' | 'es'
export type Defences = Record<DefenceKey, number>
export const DEFENCE_LABEL: Record<DefenceKey, string> = { ar: 'Armour', ev: 'Evasion Rating', es: 'Energy Shield' }

export interface DefenceBase {
  base: Defences
  quality: number
  // Which the item has at all (a pure evasion piece never gains Armour from a hybrid line).
  has: DefenceKey[]
  fixed: string[]
}

const PROPS: Record<DefenceKey, RegExp> = {
  ar: new RegExp(`^Armour: ${NUM}`, 'm'),
  ev: new RegExp(`^Evasion Rating: ${NUM}`, 'm'),
  es: new RegExp(`^Energy Shield: ${NUM}`, 'm')
}
const FLAT: Record<DefenceKey, RegExp> = {
  ar: /^\+(\d+) to Armour$/,
  ev: /^\+(\d+) to Evasion Rating$/,
  es: /^\+(\d+) to maximum Energy Shield$/
}
// "% increased X" lines and which defences each raises.
const INC: Array<[RegExp, DefenceKey[]]> = [
  [/^(\d+)% increased Armour, Evasion and Energy Shield$/, ['ar', 'ev', 'es']],
  [/^(\d+)% increased Armour and Evasion(?: Rating)?$/, ['ar', 'ev']],
  [/^(\d+)% increased Armour and Energy Shield$/, ['ar', 'es']],
  [/^(\d+)% increased Evasion(?: Rating)? and Energy Shield$/, ['ev', 'es']],
  [/^(\d+)% increased Armour$/, ['ar']],
  [/^(\d+)% increased Evasion Rating$/, ['ev']],
  [/^(\d+)% increased Energy Shield$/, ['es']]
]

function sums (lines: string[]) {
  const flat: Defences = { ar: 0, ev: 0, es: 0 }
  const inc: Defences = { ar: 0, ev: 0, es: 0 }
  for (const l of lines) {
    for (const k of ['ar', 'ev', 'es'] as DefenceKey[]) {
      const m = FLAT[k].exec(l)
      if (m) flat[k] += Number(m[1])
    }
    for (const [re, keys] of INC) {
      const m = re.exec(l)
      if (m) { for (const k of keys) inc[k] += Number(m[1]); break }
    }
  }
  return { flat, inc }
}

/** The piece's base defences from its copy and the mod lines it has now (clean). null without any. */
export function defenceBaseOf (text: string, lines: string[], fixed: string[]): DefenceBase | null {
  const has = (['ar', 'ev', 'es'] as DefenceKey[]).filter(k => PROPS[k].test(text))
  if (!has.length) return null
  const q = /^Quality: \+(\d+)%/m.exec(text)
  const quality = q ? num(q[1]) : 0
  const { flat, inc } = sums([...fixed, ...lines])
  const base: Defences = { ar: 0, ev: 0, es: 0 }
  for (const k of has) {
    const shown = num(PROPS[k].exec(text)![1])
    base[k] = Math.max(0, shown / ((1 + inc[k] / 100) * (1 + quality / 100)) - flat[k])
  }
  return { base, quality, has, fixed }
}

/** The piece's defences with these mod lines (clean). */
export function defenceWith (d: DefenceBase, lines: string[]): Defences {
  const { flat, inc } = sums([...d.fixed, ...lines])
  const out: Defences = { ar: 0, ev: 0, es: 0 }
  for (const k of d.has) out[k] = Math.round((d.base[k] + flat[k]) * (1 + inc[k] / 100) * (1 + d.quality / 100))
  return out
}
