// The native app's page script (spike/native/crates/pages/src/shim.js) finds a
// window that came up with nothing in it. This tells it what can be known of
// that, for the log, and puts the window up again. Today's app has no use for it.
import { shallowReactive } from 'vue'
import type { ComponentPublicInstance } from 'vue'
import type { Widget } from '@/web/overlay/interfaces'
import { inNativeApp } from './native'

// ---- a tool's code (lazy-widget.ts) ----

const code = new Map<string, string>()
const failed = new Map<string, () => void>()
export function codeIs (wmType: string, state: string, retry?: () => void): void {
  code.set(wmType, state)
  if (retry) failed.set(wmType, retry)
  else failed.delete(wmType)
}

// ---- errors while one draws ----

interface Wrong { text: string, at: number }
const wrong = new Map<string, Wrong[]>()
const KEPT = 3
/** What Vue caught, for the window it was in: also from before that was opened. */
export function noteDrawError (text: string, instance: ComponentPublicInstance | null): void {
  if (!inNativeApp()) return
  let wmType = ''
  for (let i = instance; i; i = i.$parent) {
    const config = (i.$props as { config?: Partial<Widget> } | undefined)?.config
    if (typeof config?.wmType === 'string') wmType = config.wmType
  }
  wrong.set(wmType, [...wrong.get(wmType) ?? [], { text: text.split('\n').slice(0, 3).map(l => l.trim()).join(' '), at: performance.now() }].slice(-KEPT))
}

// ---- for the page script ----

const mounted = shallowReactive(new Map<number, number>())
/** The key a window is mounted under: another one mounts it anew. */
export const windowKey = (wmId: number) => mounted.has(wmId) ? `${wmId}/${mounted.get(wmId)}` : wmId

// Open with nothing in the window: an icon and its card only, or a card that waits for an item.
const CAN_BE_EMPTY = new Set(['woke-campaign', 'woke-run-timer', 'woke-mechanics', 'woke-map-check', 'woke-search', 'item-check', 'price-check', 'menu'])

export interface WindowState {
  // It should be on screen now.
  wanted: boolean
  // That it's empty can't be right.
  sure: boolean
  code: string
  // Its place on the page: none, held back (Widget.vue `opened`), or there.
  contents: string
  errors: string[]
  // The names of its settings, never what is in them.
  has: string[]
}

export function followWindows (widgets: () => Widget[], isVisible: (wmId: number) => boolean): void {
  const open = (kind: string) => widgets().filter(w => w.wmType === kind && isVisible(w.wmId))
  ;(window as unknown as { wokeWindows?: object }).wokeWindows = {
    open: () => [...new Set(widgets().filter(w => isVisible(w.wmId)).map(w => w.wmType))],
    look (kind: string): WindowState {
      const w = open(kind).at(0)
      const el = w && document.getElementById(`widget-${w.wmId}`)
      const held = !!el && [...el.querySelectorAll('[data-w-panel]')].some(p => !p.childElementCount)
      const errors = [...wrong.get(kind) ?? [], ...wrong.get('') ?? []].map(e => `${e.text} (${Math.round((performance.now() - e.at) / 100) / 10} s ago)`)
      const its = code.get(kind) ?? 'part of the page'
      return {
        wanted: !!w,
        sure: !CAN_BE_EMPTY.has(kind) || !!wrong.get(kind)?.length || held || failed.has(kind),
        code: its,
        contents: !w ? 'not open' : !el ? 'not mounted' : held ? 'held back' : `${el.childElementCount} inside`,
        errors,
        has: w ? Object.entries(w).filter(([, v]) => v != null).map(([k]) => k) : []
      }
    },
    again (kind: string): boolean {
      const all = open(kind)
      wrong.delete(kind)
      failed.get(kind)?.()
      for (const w of all) mounted.set(w.wmId, (mounted.get(w.wmId) ?? 0) + 1)
      return all.length > 0
    }
  }
}
