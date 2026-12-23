// PoE 2's "quality ring" / "catalyst life" in Ctrl+Space: lookups/quality.ts,
// with PoE 2's catalysts and quality currency read from its item text. A
// provider of registry.ts.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { loadPoe2ItemText } from '@/assets/data/poe2/wiki'
import { poe2Quality, qualityLookup } from '../lookups/quality'
import type { QualityItem } from '../lookups/quality'
import type { Poe2SearchProvider } from './registry'

const list = shallowRef<QualityItem[] | null>(null)
let asked = false
let generation = 0
onSharedDataChange(() => { generation++; list.value = null; asked = false })

export const provider: Poe2SearchProvider = {
  id: 'quality',
  order: 61,
  lookup: () => {
    if (!asked) {
      asked = true
      const mine = generation
      loadPoe2ItemText().then(t => { if (mine === generation) list.value = poe2Quality(t.file.stackables) }, e => { if (mine === generation) asked = false; console.warn('[search] PoE 2 quality', e) })
    }
    return list.value ? qualityLookup(list.value) : () => []
  }
}
