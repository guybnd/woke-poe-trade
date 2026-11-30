// PoE 2's passive tree answers (WOKEPOET-801), a Ctrl+Space provider
// (registry.ts): keystones, notables and ascendancy notables from PoE 2's own
// tree, by name or by what they do, with their anoints and granted skills.
import { shallowRef } from 'vue'
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { poe2Passives, treeLookup } from '../lookups/tree'
import type { Passive } from '../lookups/tree'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const passives = shallowRef<Passive[] | null>(null)
let loading = false

function load () {
  loading = true
  loadPoe2PassiveTree()
    .then(tree => {
      passives.value = poe2Passives({ nodes: tree.file.nodes, classes: tree.classes, overrides: tree.file.overrides })
    })
    // The next search tries again.
    .catch(e => { loading = false; console.warn('[search] PoE 2 passive tree did not load', e) })
}

function makeLookup (): Lookup {
  // Read here, so the results come in once the tree has loaded.
  const list = passives.value
  const inner = treeLookup(list)
  return (query, ctx) => {
    if (!list && !loading) load()
    return inner(query, ctx)
  }
}

export const provider: Poe2SearchProvider = { id: 'tree', lookup: makeLookup }
