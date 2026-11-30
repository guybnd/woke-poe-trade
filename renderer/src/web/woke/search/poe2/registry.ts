// Ctrl+Space in PoE 2: every tool's answers come in through here (WOKEPOET-803).
// PoE 1's palette is untouched; this is PoE 2's alone.
//
// To feed a PoE 2 tool's info into Ctrl+Space, add one loader line to
// POE2_PROVIDERS below, pointing at a module that exports
// `provider: Poe2SearchProvider`. Its `lookup()` returns a Lookup
// (lookups/types.ts): the query in, cards out. Each card is a result row
// (`name`, `sub`, `icon`, `tip` for the item tooltip) under its `group`
// heading, and its detail panel (`sections`: rows with prices and item
// tooltips, text, tables; `actions`: buttons, Enter does the first).
//
// Every provider loads as its own chunk the first time the palette searches in
// PoE 2, side by side, so startup JS doesn't grow and PoE 1 never loads them.
// One that fails to load is skipped. `lookup()` runs inside the palette's
// computed results: read the refs it depends on (prices, league, your tool's
// store) there, and the results follow them. Keep it fast: it runs per key.
import { shallowRef } from 'vue'
import type { Lookup } from '../lookups/types'

export interface Poe2SearchProvider {
  // Short and unique, for logs.
  id: string
  // 'items': its cards list every item, so the palette's plain "Other items"
  // list steps aside once it's in. Only the item answers set it.
  lists?: 'items'
  lookup: () => Lookup
  // "Do it now" rows: what a PoE 2 tool does on a hotkey (`target`: the
  // widget-action its hotkey sends), listed under Do it now as PoE 1's are.
  commands?: () => Poe2Command[]
}

export interface Poe2Command {
  name: string
  // The hotkey shown on the row, if one is set.
  keys: string | null
  target: string
}

type Loader = () => Promise<{ provider: Poe2SearchProvider }>

// One line per provider, in the order their results come.
export const POE2_PROVIDERS: Loader[] = [
  () => import('./items'),
  () => import('./mod-tiers'),
  () => import('./market'),
  () => import('./session-story'),
  () => import('./session-profit'),
  () => import('@/web/woke/item-lookup/poe2/search'),
  () => import('./answers'),
  () => import('./sales'),
  () => import('../../death-recap/poe2/search'),
  // Map mods: waystone and precursor tablet mods.
  () => import('../../map-mods/poe2/search'),
  // The passive tree: keystones, notables, ascendancy notables.
  () => import('./tree'),
  () => import('./megalo'),
  // Campaign zones: act, level, suggested levels, the route's steps there.
  () => import('./campaign'),
  // Loot filter: which step shows or hides an item.
  () => import('../../loot-filter/poe2/search'),
  () => import('@/web/woke/boss-runs/poe2/search'),
  // Your PoB builds and their skills.
  () => import('./builds')
]

const loaded = shallowRef<readonly Poe2SearchProvider[] | null>(null)
let started = false

function load () {
  started = true
  Promise.all(POE2_PROVIDERS.map(l => l().then(m => m.provider).catch(e => {
    console.warn('[search] a PoE 2 provider did not load', e)
    return null
  }))).then(list => { loaded.value = list.filter((p): p is Poe2SearchProvider => p != null) })
}

// Every provider's answers, as one lookup; none until they're in.
export function poe2Lookups (): Lookup[] {
  const list = loaded.value
  if (!list) {
    if (!started) load()
    return []
  }
  return list.map(p => {
    try {
      return p.lookup()
    } catch (e) {
      console.warn(`[search] PoE 2 provider ${p.id}`, e)
      return () => []
    }
  })
}

export const poe2ItemsListed = () => !!loaded.value?.some(p => p.lists === 'items')

// Every provider's "Do it now" rows; none until they're in.
export function poe2Commands (): Poe2Command[] {
  return (loaded.value ?? []).flatMap(p => {
    try {
      return p.commands?.() ?? []
    } catch (e) {
      console.warn(`[search] PoE 2 provider ${p.id}`, e)
      return []
    }
  })
}
