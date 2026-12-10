// The app's PoE 2 item data as the loot filter pages need it: shadow mode's
// lists (by item class) and its samples of every item, read once.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { ITEMS_ITERATOR } from '@/assets/data'
import { readLists2 } from './shadow/lists2'
import type { Lists2, Poe2DataItem } from './shadow/lists2'
import { sweepSamples } from './shadow/sweep'
import type { Sample2 } from './shadow/sweep'

let lists: Lists2 | null = null
let samples: Sample2[] | null = null
onSharedDataChange(() => { lists = null; samples = null })

export function poe2Lists (): Lists2 | null {
  if (!lists) {
    const got = readLists2(ITEMS_ITERATOR('"namespace":"') as Iterable<Poe2DataItem>)
    // The data isn't in yet: try again next time.
    if (got.currency.length) lists = got
  }
  return lists
}

export function poe2Samples (): Sample2[] {
  if (!samples) {
    const l = poe2Lists()
    if (!l) return []
    samples = sweepSamples(l)
  }
  return samples
}
