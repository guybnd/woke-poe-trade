// PoE 2's Market lists every item of a category, not only what poe.ninja
// prices (Guy, 12 Dec: early in a league poe.ninja prices a fraction of each
// category). Beside poe.ninja's rows each category gets:
// - est rows: the day-one stand-ins (background/poe2/ninja.ts estBlocks), the
//   last league's first-days price for what poe.ninja has no row for yet
// - no-price rows: every other item the game has in it, from the trade site's
//   exchange groups (data/poe2/exchange-groups.json) and the unique items in
//   the item data
// For the Market window only: its history (collector.ts) and price lookups
// never see them. Loaded with import() only in PoE 2.
import type { BaseType } from '@/assets/data'
import type { ExchangeGroup } from '@/web/background/poe2/exchange-groups'
import type { DenseChunk } from '../parse'
import { slugForType, typeForSlug } from '../types'

// chaos: the stand-in's price; none for an item with no price at all.
export interface ExtraRow { name: string, variant: string, chaos?: number }

const ENTRY_START = '{"name":'
const keyOf = (name: string, variant: string) => `${name}\u0000${variant}`

function * entries (lines: string): Generator<{ name: string, variant: string, chaos: number }> {
  let pos = lines.indexOf(ENTRY_START)
  while (pos !== -1) {
    // Entries hold no nested objects, so the first closing brace ends one (browser.ts).
    const end = lines.indexOf('}', pos)
    if (end === -1) return
    try {
      const e = JSON.parse(lines.slice(pos, end + 1)) as { name?: unknown, variant?: unknown, chaos?: unknown }
      if (typeof e.name === 'string' && typeof e.chaos === 'number' && Number.isFinite(e.chaos)) {
        yield { name: e.name, variant: typeof e.variant === 'string' ? e.variant : '', chaos: e.chaos }
      }
    } catch {}
    pos = lines.indexOf(ENTRY_START, end)
  }
}

// poe.ninja's unique category for a unique, by its item data tags (its
// categories: weapons, armours with quivers, shields and foci, accessories,
// flasks, charms, jewels, tablets, Sanctum relics). Null: one it doesn't list.
export function uniqueType (tags: readonly string[]): string | null {
  const has = (t: string) => tags.includes(t)
  if (has('demigods')) return null
  if (has('flask')) return has('utility_flask') ? 'UniqueCharm' : 'UniqueFlask'
  if (has('jewel')) return 'UniqueJewel'
  if (has('tower_augment')) return 'UniqueTablet'
  if (tags.some(t => t.endsWith('sanctum_relic'))) return 'UniqueSanctumRelic'
  if (has('ring') || has('amulet') || has('belt')) return 'UniqueAccessory'
  if (has('armour') || has('quiver') || has('shield') || has('focus')) return 'UniqueArmour'
  if (has('weapon') || has('onehand') || has('twohand')) return 'UniqueWeapon'
  return null
}

// A unique's row as poe.ninja names it (background/poe2/ninja.ts itemRows):
// by its base, a flask by name alone, a Sanctum relic as "Relic".
export function uniqueVariant (type: string, base: string): string {
  return type === 'UniqueFlask' ? '' : type === 'UniqueSanctumRelic' ? 'Relic' : base
}

export type UniqueItem = Pick<BaseType, 'name' | 'unique'> & { tags?: string[] }

// The rows each Market type adds to poe.ninja's (`chunks`, the Market's).
export function marketExtras (chunks: DenseChunk[], standIns: DenseChunk[], groups: readonly ExchangeGroup[], uniques: Iterable<UniqueItem>): Map<string, ExtraRow[]> {
  const out = new Map<string, ExtraRow[]>()
  const add = (type: string, row: ExtraRow) => {
    const list = out.get(type)
    if (list) list.push(row)
    else out.set(type, [row])
  }
  // What poe.ninja prices, and where (an item goes where its price is).
  const taken = new Set<string>()
  const typeOfName = new Map<string, string>()
  for (const chunk of chunks) {
    const type = typeForSlug(chunk.url)
    if (!type) continue
    for (const e of entries(chunk.lines)) {
      taken.add(keyOf(e.name, e.variant))
      if (!typeOfName.has(e.name)) typeOfName.set(e.name, type)
    }
  }
  // The stand-ins for what it doesn't price yet.
  for (const chunk of standIns) {
    const type = typeForSlug(chunk.url)
    if (!type) continue
    for (const e of entries(chunk.lines)) {
      const key = keyOf(e.name, e.variant)
      if (taken.has(key)) continue
      taken.add(key)
      if (!typeOfName.has(e.name)) typeOfName.set(e.name, type)
      add(type, { name: e.name, variant: e.variant, chaos: e.chaos })
    }
  }
  // Every other exchange item, in its group's own category. poe.ninja splits
  // some groups (Ritual into omens and idols, Vaal's soul cores), but an item
  // it or the stand-ins price is placed above by its price already.
  for (const g of groups) {
    const fallback = typeForSlug(slugForType(g.id))
    if (!fallback) continue
    for (const name of g.names) {
      const key = keyOf(name, '')
      if (taken.has(key)) continue
      taken.add(key)
      add(fallback, { name, variant: '' })
    }
  }
  // Every unique, by base. One priced (or estimated) under any base isn't
  // listed again as "no price": a base renamed since (Alpha's Howl's in 1.0)
  // would read as a second item.
  for (const u of uniques) {
    if (!u.unique?.base || typeOfName.has(u.name)) continue
    const type = uniqueType(u.tags ?? [])
    if (!type) continue
    const variant = uniqueVariant(type, u.unique.base)
    const key = keyOf(u.name, variant)
    if (taken.has(key)) continue
    taken.add(key)
    add(type, { name: u.name, variant })
  }
  return out
}
