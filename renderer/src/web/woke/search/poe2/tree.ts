// PoE 2's passive tree answers (WOKEPOET-801), a Ctrl+Space provider
// (registry.ts): keystones, notables and ascendancy notables from PoE 2's own
// tree, by name or by what they do, with their anoints and granted skills.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { loadPoe2PassiveTreeFile } from '@/assets/data/poe2/passive-tree'
import { poe2Passives, treeLookup } from '../lookups/tree'
import { passiveListLookup } from '../lookups/passive-lists'
import type { Passive } from '../lookups/tree'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const passives = shallowRef<Passive[] | null>(null)
// Each class's named ascendancies, for "witch ascendancies".
let classes: Array<{ name: string, ascendancies: string[] }> = []
let loading = false
let generation = 0
onSharedDataChange(() => { generation++; loading = false; passives.value = null })

function load () {
  loading = true
  const mine = generation
  loadPoe2PassiveTreeFile()
    .then(file => {
      if (mine !== generation) return
      classes = file.classes.map(c => ({ name: c.name, ascendancies: c.ascendancies.map(a => a.name).filter((n): n is string => !!n) }))
      passives.value = poe2Passives(file)
    })
    // The next search tries again.
    .catch(e => { if (mine === generation) loading = false; console.warn('[search] PoE 2 passive tree did not load', e) })
}

function makeLookup (): Lookup {
  // Read here, so the results come in once the tree has loaded.
  const list = passives.value
  const inner = treeLookup(list)
  const lists = passiveListLookup(list, classes)
  return (query, ctx) => {
    if (!list && !loading) load()
    // "keystones" is the list alone: the tree's own cards would name single
    // nodes (Magnum Opus) that read as a PoE 1 unique's name.
    const listed = lists(query, ctx)
    return listed.length ? listed : inner(query, ctx)
  }
}

export const provider: Poe2SearchProvider = { id: 'tree', order: 70, lookup: makeLookup }
