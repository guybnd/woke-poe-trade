// The card providers of the game the overlay is for. PoE 2's are their own
// chunks (poe2/registry.ts), loaded when the palette opens or searches in
// PoE 2: PoE 1 never loads them.
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { whenIdle } from '../shared/when-idle'
import { EXAMPLES, placeholderFor } from './lookups/examples'
import { POE1_PROVIDERS } from './poe1/registry'
import type { SearchProvider } from './provider'
import { calc, currency, keys, saved } from './shared-providers'

const poe2 = shallowRef<typeof import('./poe2/registry') | null>(null)
let loading = false
function loadPoe2 () {
  if (poe2.value || loading) return
  loading = true
  import('./poe2/registry')
    .then(m => { poe2.value = m; m.poe2Providers() })
    .catch(e => { loading = false; console.warn('[search] could not load PoE 2 answers', e) })
}

/** In the order their cards show; PoE 2's own join once they're in. */
export function gameProviders (): readonly SearchProvider[] {
  if (!isPoe2Data()) return POE1_PROVIDERS
  loadPoe2()
  return [calc, currency, ...poe2.value?.poe2Providers() ?? [], saved, keys]
}

/** What the providers read as the palette opens, each when the overlay is idle. */
export function openProviders (isOpen: () => boolean) {
  // woke: PoE 2's load now, so the first search has them; each reads its files
  // on the first search.
  if (isPoe2Data()) { loadPoe2(); return }
  for (const p of POE1_PROVIDERS) if (p.open) whenIdle(() => { p.open!(isOpen) })
}

/** The game's things to try: none until PoE 2's are in. */
export const examplesNow = () => isPoe2Data() ? poe2.value?.POE2_EXAMPLES ?? [] : EXAMPLES
export const placeholderNow = (opens: number) => isPoe2Data() ? poe2.value?.poe2Placeholder(opens) ?? 'Search items' : placeholderFor(opens)
