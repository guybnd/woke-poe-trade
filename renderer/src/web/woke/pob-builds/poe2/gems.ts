// PoE 2's gems for the PoB builds tool: each gem's colour (its attribute),
// and the uncut gem that makes it, from PoE 2's own data (item-text.json, the
// game's gem tables), in place of PoE 1's campaign table. Loaded only in
// PoE 2 (gems.ts usePoe2Gems).
import { loadPoe2ItemText } from '@/assets/data/poe2/wiki'
import type { Poe2Gem } from '@/assets/data/poe2/wiki'
import { poe2Gems } from '../gems'
import type { GemColour, Poe2GemInfo } from '../gems'
import { uncutOf } from '../uncut'
export { uncutOf }

const COLOUR: Record<NonNullable<Poe2Gem['attr']>, GemColour> = { strength: 'r', dexterity: 'g', intelligence: 'b' }

export function gemInfo (g: Poe2Gem): Poe2GemInfo {
  return { colour: g.attr ? COLOUR[g.attr] : 'w', support: g.class === 'support', text: g.text, uncut: uncutOf(g) }
}

export async function load (): Promise<void> {
  const data = await loadPoe2ItemText()
  const map = new Map<string, Poe2GemInfo>()
  for (const [name, g] of Object.entries(data.file.gems)) map.set(name, gemInfo(g))
  poe2Gems.value = map
}
