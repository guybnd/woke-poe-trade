// PoE 2's mod tiers (data/poe2/mod-tiers.json, from the game files) in the shape the
// price check's tier table reads (ui/tooltip/mod-tiers.ts TierData), so the
// row's hover ladder and right-click "Min from tier" work in PoE 2 the way
// they do in PoE 1, without changing that code. PoE 2 only: loaded as its own
// chunk by tier-ladder.ts when the game is PoE 2.
import type { ParsedItem } from '@/parser'
import { loadPoe2ModTiers, type Poe2BaseInfo, type Poe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import type { TierData } from '@/web/woke/ui/tooltip/mod-tiers'

/** What the PoE 2 data needs to know about an item's base. */
export function poe2BaseOf (item: ParsedItem): Poe2BaseInfo | null {
  const info = item.info as ParsedItem['info'] & { tags?: string[] }
  // The base's own class in PoE 2's data ("Two Hand Mace"), not the app's
  // renamed category (parser/poe2/steps.ts normalizeCategory).
  const category = info.craftable?.category as string | undefined
  if (!category) return null
  return { name: info.refName, category, tags: info.tags }
}

const converted = new WeakMap<Poe2ModTiers, TierData>()

/** The PoE 2 table as TierData: one class per kind of gear ("Helmets_str"),
 *  each row [text, family, prefix 1 / suffix 2, level]; keyOf picks an item's
 *  kind from its base. */
export function poe2TierData (tiers: Poe2ModTiers): TierData {
  let out = converted.get(tiers)
  if (out) return out
  const { texts, words, classes } = tiers.file
  const rows: TierData['classes'] = {}
  for (const [kind, c] of Object.entries(classes)) {
    rows[kind] = [
      ...c.mods.map((m): TierData['classes'][string][number] => [m[3], words[m[1]], m[0], m[2]]),
      // Desecrated (Abyss) mods have tiers of their own, a ladder apart.
      ...(c.desecrated ?? []).map((m): TierData['classes'][string][number] => [m[3], `desecrated:${words[m[1]]}`, m[0], m[2]])
    ]
  }
  out = {
    texts,
    classes: rows,
    keyOf: (item) => {
      const base = poe2BaseOf(item)
      return base ? tiers.kindOf(base) : null
    }
  }
  converted.set(tiers, out)
  return out
}

export async function loadPoe2TierData (): Promise<TierData | null> {
  try {
    return poe2TierData(await loadPoe2ModTiers())
  } catch {
    return null
  }
}
