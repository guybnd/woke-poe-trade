// PoE 1's passive tree in Ctrl+Space, all from one read of the PoB tool's tree:
// keystones and notables, a class's, amulet and ring anoints, Forbidden Flame
// and Flesh pairs, and Watcher's Eye's mods.
import { shallowRef } from 'vue'
import { STATS_ITERATOR, STAT_BY_REF_V2 } from '@/assets/data'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { notableOils, oilNames } from '@/web/price-check/filters/pseudo/anointments'
import { forbiddenNotables } from '../../forbidden/notables'
import type { ForbiddenNotable } from '../../forbidden/notables'
import { loadPassiveTree, passiveTreeClusters } from '../../pob-builds/passive-tree'
import { loadTipUniques } from '../../ui/tooltip/item-tip'
import { WATCHERS_EYE, weMods } from '../../watchers-eye/mods'
import type { WeMod } from '../../watchers-eye/mods'
import { poe1AnointLookup } from '../lookups/anoint-list'
import { forbiddenLookup } from '../lookups/forbidden'
import { passiveListLookup, POE1_CLASSES } from '../lookups/passive-lists'
import { ringAnointLookup, ringAnoints } from '../lookups/rings'
import { keystoneUniques, passiveList, treeLookup, withOils } from '../lookups/tree'
import type { Passive } from '../lookups/tree'
import { watchersEyeLookup } from '../lookups/watchers-eye'
import { madeOnce } from '../provider'
import type { SearchProvider } from '../provider'

const passives = shallowRef<Passive[] | null>(null)
const failed = shallowRef(false)
const grants = shallowRef<ReadonlyMap<string, string[]>>(new Map())
// The notables a Forbidden Flame and Flesh pair can give, from the stat data and the tree.
const pairs = shallowRef<ForbiddenNotable[] | null>(null)
// Watcher's Eye's aura mods, from the unique data.
const eyeMods = shallowRef<WeMod[] | null>(null)
let loads = 0
onSharedDataChange(() => {
  passives.value = pairs.value = eyeMods.value = null
  failed.value = false
  loads++
})

/** The passives, for the keyword search: a tree that failed to load has none
 *  to list, rather than "Still loading". */
export const treePassives = () => passives.value ?? (failed.value ? [] : null)

function load () {
  if (passives.value) return
  // A read started before a data update is dropped.
  const mine = ++loads
  // Without the tree data too: they're the unique data's own lines.
  loadTipUniques().then((uniques) => {
    if (mine === loads && uniques) eyeMods.value = weMods(uniques[WATCHERS_EYE]?.v.flatMap(v => v.e ?? []) ?? [])
  }).catch(() => {})
  Promise.all([loadPassiveTree(), loadTipUniques().catch(() => null)]).then(([nodes, uniques]) => {
    if (mine !== loads) return
    const list = passiveList(nodes.values(), passiveTreeClusters()?.named ?? null)
    grants.value = uniques ? keystoneUniques(uniques, list.filter(p => p.kind === 'Keystone').map(p => p.name)) : new Map()
    passives.value = withOils(list, name => notableOils(name, STAT_BY_REF_V2))
    pairs.value = forbiddenNotables(STATS_ITERATOR('matching modifier on Forbidden'), id => nodes.get(id))
  }).catch(() => { if (mine === loads) failed.value = true })
}

export const passiveLists: SearchProvider = { id: 'passive-lists', lookup: () => passiveListLookup(passives.value, POE1_CLASSES) }
export const passiveTree: SearchProvider = { id: 'passive-tree', lookup: () => treeLookup(passives.value, grants.value), open: load }
export const anoints: SearchProvider = { id: 'anoints', lookup: () => poe1AnointLookup(passives.value) }
export const forbiddenPairs: SearchProvider = { id: 'forbidden', lookup: () => forbiddenLookup(pairs.value) }
export const watchersEye: SearchProvider = { id: 'watchers-eye', lookup: () => watchersEyeLookup(eyeMods.value) }

// Blight ring anoints, from the stat data. Read again when the data's
// language changes.
const rings = madeOnce((stats: typeof STATS_ITERATOR) => ringAnoints(stats('"anointments"'), oilNames))
export const ringAnointList: SearchProvider = { id: 'ring-anoints', lookup: () => (q, ctx) => ringAnointLookup(rings(STATS_ITERATOR))(q, ctx) }
