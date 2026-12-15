import { computed, markRaw, shallowRef } from 'vue'
import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import { uiTrace } from '@/web/woke/app/ui-trace'

// Settings > Price check > Filter layout. Tooltip lines ('poe', the default) draws
// the filters as the game's tooltip lines (poe-mode.css, FilterLinePoe.vue); Rows
// ('standard') is the window's rows as they always were. Layout only: the look
// follows the theme. Only a pick is saved, so no stored value means Tooltip lines.
export const poeMode = computed(() =>
  AppConfig<PriceCheckWidget>('price-check')?.wokeWindowStyle !== 'standard')

// PoE mode's code is its own chunk (poe-kit.ts), loaded when a price check opens.
export type PoeKit = typeof import('./poe-kit')
export const poeKit = shallowRef<PoeKit | null>(null)
// The chunk failed to load (a dev server mid-rebuild, a broken install): the window
// draws as Rows meanwhile instead of staying blank, and the load is tried again.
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
    uiTrace(`price check: Tooltip lines code failed to load (${err instanceof Error ? err.message : String(err)}), showing Rows${RETRY_MS[tries] != null ? '; trying again' : ''}`)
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

/** PoE mode is picked and its code has arrived: what the window draws by. */
export const poeOn = computed(() => poeMode.value && poeKit.value != null)
