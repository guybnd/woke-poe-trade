// PoE 2's over-socketed gear (Guy's pick, 13 Dec, pick page "oversock2" A):
// one more socket than the class can roll (a corruption adds one). Gear that
// rolls two sockets (two-handed weapons, body armours, talismans and, from
// the reference filter's 1.0.0a, traps) counts from 3; every other socketed
// class rolls one, so it counts from 2. Kept apart so the weights can read
// it without the filter text builders.
export const OVERSOCKET_3 = ['Body Armours', 'Bows', 'Crossbows', 'Quarterstaves', 'Staves', 'Talismans', 'Two Hand Maces', 'Two Hand Swords', 'Traps']
export const OVERSOCKET_2 = ['Boots', 'Bucklers', 'Crest Shields', 'Daggers', 'Foci', 'Gloves', 'Helmets', 'One Hand Maces', 'One Hand Swords', 'Sceptres', 'Spears', 'Targes', 'Tower Shields', 'Wands']
export const OVERSOCKET: ReadonlyArray<readonly [number, readonly string[]]> = [[3, OVERSOCKET_3], [2, OVERSOCKET_2]]
// Has this item of this filter Class an extra socket?
export function overSocketed (cls: string | null | undefined, sockets: number): boolean {
  if (!cls) return false
  return OVERSOCKET.some(([n, list]) => list.includes(cls) && sockets >= n)
}
