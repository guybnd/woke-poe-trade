// One reader for league variant names, so every tool tells a Foulborn unique,
// a Replica or a Fated base from its original the same way.
//
// A Foulborn unique and a Fated base are not in the item data under their own
// names, so tools look them up by the original's (dataUniqueName, unfatedBase).
// A Replica unique is in the data under its own name.
// Pure: no item data is loaded here, so pure modules can use it.

// Currency the game itself names "Foulborn ..." (the orbs that make Foulborn
// uniques). They are items of their own, not Foulborn copies of a unique. A
// test checks this list against the item data.
export const FOULBORN_ITEMS: ReadonlySet<string> = new Set([
  'Foulborn Exalted Orb',
  'Foulborn Orb of Augmentation',
  'Foulborn Regal Orb'
])

export function isFoulborn (name: string): boolean {
  return name.startsWith('Foulborn ') && !FOULBORN_ITEMS.has(name)
}

export function isReplica (name: string): boolean {
  return name.startsWith('Replica ')
}

// The name the item data knows a unique by: Foulborn copies share their
// unique's entry (the data has no Foulborn names). Other names are kept.
export function dataUniqueName (name: string): string {
  return isFoulborn(name) ? name.slice('Foulborn '.length) : name
}

// A Fated item's base ("Fated Lathi" -> "Lathi"), as filters' BaseType names it.
export function unfatedBase (base: string): string {
  return isFated(base) ? base.slice('Fated '.length) : base
}

export function isFated (name: string): boolean {
  return name.startsWith('Fated ')
}
