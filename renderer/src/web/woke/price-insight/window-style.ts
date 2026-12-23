import { markRaw, shallowRef } from 'vue'
import { uiTrace } from '@/web/woke/app/ui-trace'

// The price check draws its filters as the game's tooltip lines (poe-mode.css,
// FilterLinePoe.vue). That code is its own chunk (poe-kit.ts), loaded when a price
// check opens; the look follows the theme.
export type PoeKit = typeof import('./poe-kit')
export const poeKit = shallowRef<PoeKit | null>(null)
// The chunk failed to load (a dev server mid-rebuild, a broken install): the window
// says so instead of staying blank, and the load is tried again.
export const poeKitFailed = shallowRef(false)
const RETRY_MS = [2000, 10_000, 30_000]
type Importer = () => Promise<PoeKit>
let importKit: Importer = () => import('./poe-kit')
let loading: Promise<void> | null = null
let tries = 0
export function loadPoeKit (): Promise<void> {
  loading ??= importKit().then(kit => {
    poeKit.value = markRaw(kit)
    poeKitFailed.value = false
  }, (err: unknown) => {
    loading = null
    poeKitFailed.value = true
    uiTrace(`price check: tooltip lines code failed to load (${err instanceof Error ? err.message : String(err)})${RETRY_MS[tries] != null ? '; trying again' : ''}`)
    const wait = RETRY_MS[tries++]
    if (wait != null) setTimeout(() => { loadPoeKit().catch(() => {}) }, wait)
    throw err
  })
  return loading
}
/** Tests: load from `importer` instead, starting over. */
export function resetPoeKitForTest (importer: Importer) {
  importKit = importer
  loading = null
  tries = 0
  poeKit.value = null
  poeKitFailed.value = false
}
