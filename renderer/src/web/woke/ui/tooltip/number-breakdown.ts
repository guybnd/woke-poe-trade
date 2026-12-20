// How a tooltip's big numbers are made (Guy's pick, 20 Dec): with Alt held,
// hovering Armour, Evasion, Energy Shield, Ward or a weapon's Physical Damage
// shows its base, the flat the item's mods add, and the increased from its
// mods and quality, ending on the number the game shows. The base is worked
// back from that number, so the steps always add up to it, and the base
// item's own roll range is shown beside it when known. Pure: GameTooltip.vue
// draws it. Both games word these mods the same way.
//
// Quality is its own multiplier in both games, not added to the increased:
// checked on live listings 20 Dec (PoE 2 Morior Invictus, 182 Armour base:
// 281% and Q20 shows 832 = 182 x 3.81 x 1.2; PoE 1 Belly of the Beast and
// Starforge work back to the same base only that way).

export type BreakdownKey = 'ar' | 'ev' | 'es' | 'wd' | 'ph'

export interface BreakdownStep {
  label: string
  value: string
  // The last step: what the game shows.
  total?: boolean
}

/** The property label a tooltip line starts with, to the key it breaks down. */
export const BREAKDOWN_LABELS: Record<string, BreakdownKey> = {
  'Armour': 'ar',
  'Evasion Rating': 'ev',
  'Evasion': 'ev',
  'Energy Shield': 'es',
  'Ward': 'wd',
  'Physical Damage': 'ph'
}

const NUM = '(\\d+(?:\\.\\d+)?)'
const INC = new RegExp(`^${NUM}% (increased|reduced) (.+)$`)
const FLAT = new RegExp(`^\\+${NUM} to (.+)$`)
const ADDS = new RegExp(`^Adds ${NUM} to ${NUM} Physical Damage$`)

// Which numbers an "increased" mod raises ("Armour and Evasion" raises both).
const INC_OF: Record<string, BreakdownKey[]> = {
  'Armour': ['ar'],
  'Evasion Rating': ['ev'],
  'Evasion': ['ev'],
  'Energy Shield': ['es'],
  'Armour and Evasion': ['ar', 'ev'],
  'Armour and Energy Shield': ['ar', 'es'],
  'Evasion and Energy Shield': ['ev', 'es'],
  'Armour, Evasion and Energy Shield': ['ar', 'ev', 'es'],
  'Ward': ['wd'],
  'Physical Damage': ['ph']
}
// Which a flat "+N to" mod adds to. Local only on armour pieces: a ring's
// "+N to Armour" is global and never on its tooltip, so the caller passes only
// an armour piece's or weapon's mods.
const FLAT_OF: Record<string, BreakdownKey[]> = {
  'Armour': ['ar'],
  'Evasion Rating': ['ev'],
  'maximum Energy Shield': ['es'],
  'Armour and Evasion Rating': ['ar', 'ev'],
  'Armour and Energy Shield': ['ar', 'es'],
  'Evasion Rating and Energy Shield': ['ev', 'es'],
  'Ward': ['wd']
}

const round = (n: number) => Math.round(n)

/**
 * The steps from base to the shown number.
 * `shown`: the number on the tooltip ("1077", or "120-245" for damage).
 * `mods`: the item's implicit and explicit lines as the game words them.
 * `base`: the base item's own roll range for this number, when known.
 * Null when the number can't be read or nothing changes it.
 */
export function breakdown (key: BreakdownKey, shown: string, mods: readonly string[], quality: number, base?: [number, number] | number): BreakdownStep[] | null {
  const nums = shown.match(/\d+(?:\.\d+)?/g)?.map(Number)
  if (!nums?.length) return null
  let inc = 0
  const incFrom: string[] = []
  let flat: [number, number] = [0, 0]
  for (const raw of mods) {
    const mod = raw.trim()
    const i = INC.exec(mod)
    if (i && INC_OF[i[3]]?.includes(key)) {
      const v = Number(i[1]) * (i[2] === 'reduced' ? -1 : 1)
      inc += v
      incFrom.push(`${v > 0 ? '+' : ''}${v}%`)
      continue
    }
    const f = FLAT.exec(mod)
    if (f && key !== 'ph' && FLAT_OF[f[2]]?.includes(key)) { flat = [flat[0] + Number(f[1]), flat[1] + Number(f[1])]; continue }
    const a = key === 'ph' ? ADDS.exec(mod) : null
    if (a) flat = [flat[0] + Number(a[1]), flat[1] + Number(a[2])]
  }
  // An enchant can say quality doesn't count here (PoE 1 calc-q20.ts reads the same lines).
  const noQuality = mods.some(m => m.trim().startsWith(key === 'ph' ? 'Quality does not increase Physical Damage' : 'Quality does not increase Defences'))
  const q = quality > 0 && !noQuality ? quality : 0
  const more = (1 + inc / 100) * (1 + q / 100)
  if (!inc && !q && !flat[0] && !flat[1]) return null
  // Worked back from what the game shows, so the steps add up to it.
  const two = nums.length >= 2 && key === 'ph'
  const low = round(nums[0] / more - flat[0])
  const high = two ? round(nums[1] / more - flat[1]) : low
  const fmt = (a: number, b: number) => a === b ? String(a) : `${a}-${b}`
  // A defence base rolls in a range; a weapon's damage range is fixed, so it gets none.
  const range = key === 'ph' || base == null || typeof base === 'number' || base[0] === base[1] ? '' : ` (rolls ${base[0]}-${base[1]})`
  const steps: BreakdownStep[] = [{ label: 'Base', value: `${fmt(low, high)}${range}` }]
  if (flat[0] || flat[1]) steps.push({ label: key === 'ph' ? 'Added by mods' : 'Flat from mods', value: `+${fmt(flat[0], flat[1])}` })
  if (inc) steps.push({ label: `Increased (${incFrom.length} mod${incFrom.length === 1 ? '' : 's'})`, value: `${inc > 0 ? '+' : ''}${inc}% (×${(1 + inc / 100).toFixed(2)})` })
  if (q) steps.push({ label: 'Quality', value: `+${q}% (×${(1 + q / 100).toFixed(2)})` })
  steps.push({ label: 'Shown', value: two ? `${nums[0]}-${nums[1]}` : String(nums[0]), total: true })
  return steps
}
