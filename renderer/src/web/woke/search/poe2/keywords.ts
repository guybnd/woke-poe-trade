// PoE 2's keyword search, a Ctrl+Space provider (registry.ts): "onslaught",
// "chill" or "spirit" gives the game's definition and what mentions it:
// uniques, gems, currency and runes, mods, passives and other keywords
// (lookups/keyword-search.ts). Each file loads the first time a search is a
// keyword.
import { shallowRef } from 'vue'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { loadPoe2ItemText, loadPoe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2ItemTextFile, Poe2UniqueFile } from '@/assets/data/poe2/wiki'
import { loadPoe2PassiveTreeFile } from '@/assets/data/poe2/passive-tree'
import { gameKeywords } from '../../ui/tooltip/keywords'
import { gearData } from '../lookups/gear-data'
import { keywordLookup } from '../lookups/keyword-search'
import type { KeywordThing } from '../lookups/keyword-search'
import { commonSources } from '../lookups/keyword-sources'
import { poe2Passives } from '../lookups/tree'
import type { Passive } from '../lookups/tree'
import type { Lookup } from '../lookups/types'
import { uniqueLines } from './cards'
import { withVaries } from '../../ui/tooltip/poe2/varies'
import type { Poe2SearchProvider } from './registry'

interface Loaded { uniques: KeywordThing[], gems: KeywordThing[], items: KeywordThing[] }
const loaded = shallowRef<Loaded | null>(null)
const passives = shallowRef<Passive[] | null>(null)
let asked = false
let generation = 0
onSharedDataChange(() => { generation++; asked = false; loaded.value = null; passives.value = null })

export function poe2KeywordThings (uniques: Poe2UniqueFile, text: Poe2ItemTextFile): Loaded {
  return {
    uniques: Object.entries(uniques.uniques).map(([name, u]) => ({ name, lines: uniqueLines(u), item: true })),
    gems: Object.entries(text.gems).filter(([, g]) => g.text).map(([name, g]) => ({ name, lines: [g.text!], item: true })),
    items: Object.entries(text.stackables).map(([name, s]) => ({
      name,
      lines: [...s.text ? [s.text] : [], ...s.stats ?? [], ...s.augment?.stats ?? [], ...s.augment?.bonded ?? []].map(withVaries),
      item: true
    }))
  }
}

function load () {
  asked = true
  const mine = generation
  Promise.all([loadPoe2Uniques(), loadPoe2ItemText()])
    .then(([u, t]) => { if (mine === generation) loaded.value = poe2KeywordThings(u.file, t.file) })
    .catch(e => { if (mine === generation) asked = false; console.warn('[search] PoE 2 keyword sources', e) })
  loadPoe2PassiveTreeFile()
    .then(f => { if (mine === generation) passives.value = poe2Passives(f) })
    // No passives to list, rather than "Still loading" for good.
    .catch(e => { if (mine === generation) passives.value = []; console.warn('[search] PoE 2 passive tree for keywords', e) })
}

function makeLookup (): Lookup {
  const kw = gameKeywords()
  if (!kw) return () => []
  return keywordLookup(kw, () => {
    if (!asked) load()
    return [
      { label: 'Uniques', things: () => loaded.value?.uniques ?? null },
      { label: 'Gems', things: () => loaded.value?.gems ?? null },
      { label: 'Currency and runes', things: () => loaded.value?.items ?? null },
      ...commonSources(kw, () => gearData(), () => passives.value)
    ]
  }, true)
}

export const provider: Poe2SearchProvider = { id: 'keywords', order: 65, lookup: makeLookup }
