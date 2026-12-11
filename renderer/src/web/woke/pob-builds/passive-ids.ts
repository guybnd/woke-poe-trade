// Shared with PoE 1 (kept out of poe2/, which loads on demand).
// A tree's passives bought with passive points: its nodes less the weapon set
// passives (paid with weapon set points). PoE 1 trees have none: all nodes.
export function passiveIds (spec: { nodes?: readonly number[], weaponSets?: Record<number, number> } | null | undefined): number[] {
  const nodes = spec?.nodes ?? []
  const sets = spec?.weaponSets
  return sets ? nodes.filter(id => !sets[id]) : [...nodes]
}
