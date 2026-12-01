// Ctrl+Space in PoE 2: every tool's answers come in through here (WOKEPOET-803).
// PoE 1's palette is untouched; this is PoE 2's alone.
//
// To feed a PoE 2 tool's info into Ctrl+Space, put a module that exports
// `provider: Poe2SearchProvider` at `<tool>/poe2/search.ts`, or in this folder.
// It is found on its own (POE2_PROVIDERS below): no list to add it to, so PoE 2
// pull requests don't all edit one line. Its `order` places its results. Its `lookup()` returns a Lookup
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
export { POE2_EXAMPLES, poe2Placeholder } from './examples'

export interface Poe2SearchProvider {
  // Short and unique, for logs.
  id: string
  // 'items': its cards list every item, so the palette's plain "Other items"
  // list steps aside once it's in. Only the item answers set it.
  lists?: 'items'
  // Where its results come: lower first, then by id. Left out: after the rest (100).
  order?: number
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

type Loader = () => Promise<{ provider?: Poe2SearchProvider }>

// Every provider, found by file name: each tool's `poe2/search.ts`, and the
// modules in this folder (a module without a `provider` export is skipped).
// Each is its own chunk, loaded the first time the palette searches in PoE 2.
const FOUND = import.meta.glob<{ provider?: Poe2SearchProvider }>(['./*.ts', '!./registry.ts', '../../*/poe2/search.ts'])
export const POE2_PROVIDERS: Loader[] = Object.values(FOUND)
// Their files, for the test that every provider is found.
export const POE2_PROVIDER_FILES = Object.keys(FOUND)

const DEFAULT_ORDER = 100
export const byOrder = (a: Poe2SearchProvider, b: Poe2SearchProvider) =>
  (a.order ?? DEFAULT_ORDER) - (b.order ?? DEFAULT_ORDER) || a.id.localeCompare(b.id)

const loaded = shallowRef<readonly Poe2SearchProvider[] | null>(null)
let started = false

function load () {
  started = true
  Promise.all(POE2_PROVIDERS.map(l => l().then(m => m.provider).catch(e => {
    console.warn('[search] a PoE 2 provider did not load', e)
    return null
  }))).then(list => { loaded.value = list.filter((p): p is Poe2SearchProvider => p != null).sort(byOrder) })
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
