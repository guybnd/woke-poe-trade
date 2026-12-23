// A base opened from Ctrl + Space search, as "Start from scratch" makes it: its
// damage or defences and its implicit in the copy. Loaded when one is opened, so
// copy-text.ts (part of startup) stays small.
import { isPoe2Data, type BaseType } from '@/assets/data'
import { dataFileUrl } from '@/web/woke/app/live-data'
import { loadCraftModFile } from './pool'
import { baseCopy, craftBases, poe1StatsOf, poe2StatsOf } from './setup'

const json = async (file: string) => {
  const r = await fetch(dataFileUrl(file))
  if (!r.ok) throw new Error(`${file}: HTTP ${r.status}`)
  return await r.json()
}

/** Its copy at an item level; null for a base Craft has no mod list for. */
export async function fullBaseCopy (info: BaseType, itemLevel: number): Promise<string | null> {
  const poe2 = isPoe2Data()
  const [mods, stats] = await Promise.all([
    loadCraftModFile(poe2 ? 'poe2' : 'poe1'),
    poe2
      ? json('poe2/base-drops.json').then(poe2StatsOf)
      : Promise.all([json('tips/bases.json'), json('tips/base-extras.json')]).then(([b, e]) => poe1StatsOf(b, e))
  ])
  const [base] = craftBases(poe2 ? 'poe2' : 'poe1', [info], mods, stats)
  return base ? baseCopy(base, itemLevel) : null
}
