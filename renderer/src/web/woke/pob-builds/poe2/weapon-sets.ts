// PoE 2 weapon set passives (PoB 2's <WeaponSet1/2/3 nodes>): bought with
// weapon set points, and only working while you hold that weapon set.

// PoB 2's own set colours (colorCodes.WEAPONSET1/2/3), a touch softer.
export const WEAPON_SET_COLOUR: Record<number, string> = { 1: '#e0303f', 2: '#3fe07a', 3: '#40a0ff' }
export const WEAPON_SET_NAME: Record<number, string> = { 1: 'I', 2: 'II', 3: 'III' }

// The sets this tree has passives on, lowest first.
export function weaponSetsIn (ids: readonly number[], sets: Record<number, number> | undefined): number[] {
  if (!sets) return []
  const found = new Set<number>()
  for (const id of ids) if (sets[id]) found.add(sets[id])
  return [...found].sort((a, b) => a - b)
}

// The passives that count while holding `held`: the main tree plus that
// set's own. With no set held (a tree with none), all of them.
export function heldIds (ids: readonly number[], sets: Record<number, number> | undefined, held: number | null): number[] {
  if (!sets || held == null) return [...ids]
  return ids.filter(id => !sets[id] || sets[id] === held)
}

// Weapon set passives added over the tree before, by set (index 0 = set 1).
export function weaponSetAdded (ids: readonly number[], before: readonly number[], sets: Record<number, number> | undefined): number[] {
  if (!sets) return []
  const had = new Set(before)
  const bySet: number[] = []
  for (const id of ids) {
    const set = sets[id]
    if (set && !had.has(id)) bySet[set - 1] = (bySet[set - 1] ?? 0) + 1
  }
  return Array.from(bySet, n => n ?? 0)
}

// A tree's passives bought with passive points: its nodes less the weapon set
// passives (paid with weapon set points). PoE 1 trees have none: all nodes.
export function passiveIds (spec: { nodes?: readonly number[], weaponSets?: Record<number, number> } | null | undefined): number[] {
  const nodes = spec?.nodes ?? []
  const sets = spec?.weaponSets
  return sets ? nodes.filter(id => !sets[id]) : [...nodes]
}

// Weapon set adds by set (weaponSetAdded) as words, naming each set that has
// any: "3 on set II", "2 on set I, 3 on set II" ("+3 on set II" with sign
// '+', as a step's adds). '' when none.
export function weaponSetText (bySet: readonly number[], sign = ''): string {
  return bySet
    .map((n, i) => n ? `${sign}${n} on set ${WEAPON_SET_NAME[i + 1] ?? i + 1}` : '')
    .filter(Boolean)
    .join(', ')
}
