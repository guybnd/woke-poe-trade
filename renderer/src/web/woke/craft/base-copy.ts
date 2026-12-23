// A base opened from Ctrl + Space search, as "Start from scratch" makes it: its
// damage or defences and its implicit in the copy. Loaded when one is opened, so
// copy-text.ts (part of startup) stays small.
import { isPoe2Data, type BaseType } from '@/assets/data'
import { loadBaseStats } from './data-files'
import { loadCraftModFile } from './pool'
import { baseCopy, craftBases } from './setup'

/** Its copy at an item level; null for a base Craft has no mod list for. */
export async function fullBaseCopy (info: BaseType, itemLevel: number): Promise<string | null> {
  const poe2 = isPoe2Data()
  const [mods, stats] = await Promise.all([
    loadCraftModFile(poe2 ? 'poe2' : 'poe1'),
    loadBaseStats(poe2 ? 'poe2' : 'poe1')
  ])
  const [base] = craftBases(poe2 ? 'poe2' : 'poe1', [info], mods, stats)
  return base ? baseCopy(base, itemLevel) : null
}
