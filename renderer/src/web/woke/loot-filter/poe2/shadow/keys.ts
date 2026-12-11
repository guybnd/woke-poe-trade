// Which shadow row an item you checked in game belongs to: the same key the
// sweep gives that item, so a mark sticks to it either way.
import type { ItemFacts2 } from '../match'
import { GOLD_PILES } from './sweep'

const GROUP: Record<string, string> = {
  'Stackable Currency': 'Currency',
  'Omen': 'Omens',
  'Augment': 'Runes and soul cores',
  'Waystones': 'Waystones',
  'Vault Keys': 'Vault keys',
  'Wombgifts': 'Wombgifts',
  'Support Gems': 'Lineage gems',
  'Skill Gems': 'Gems',
  'Relics': 'Relics',
  'Jewels': 'Jewels'
}

export function liveKey (f: ItemFacts2, named?: { name: string, type?: string }): { key: string, label: string, item: { name: string, type?: string }, group: string } {
  const base = f.baseType ?? f.name
  const group = (f.itemClass && GROUP[f.itemClass]) ?? f.itemClass ?? 'Other'
  if (base === 'Gold') {
    const pile = [...GOLD_PILES].reverse().find(p => (f.stackSize ?? 0) >= p) ?? GOLD_PILES[0]
    return { key: `gold|${pile}`, label: `Gold, ${f.stackSize ?? pile}`, item: { name: 'Gold' }, group: 'Gold' }
  }
  if (f.rarity === 'Unique') {
    // An identified unique by its own name, else its base.
    const name = named?.name && named.name !== base ? named.name : base
    return { key: `unique|${base}`, label: name, item: { name }, group: 'Uniques' }
  }
  if (/^Uncut .* Gem$/.test(base) && f.gemLevel != null) {
    return { key: `uncut|${base}|${f.gemLevel}`, label: `${base}, level ${f.gemLevel}`, item: { name: base }, group: 'Uncut gems' }
  }
  if (f.rarity === 'Rare' || ((f.rarity === 'Normal' || f.rarity === 'Magic') && f.itemLevel != null && !GROUP[f.itemClass ?? ''])) {
    return { key: `gear|${base}|${f.rarity}|${f.itemLevel ?? 0}`, label: `${f.rarity} ${base}, item level ${f.itemLevel ?? '?'}`, item: { name: base }, group }
  }
  return { key: `item|${base}`, label: base, item: { name: base }, group }
}
