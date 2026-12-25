import { watch } from 'vue'
import { configTaken } from './apply-config'
import type { Widget } from '@/web/overlay/widgets'
import type { WidgetManager } from '@/web/overlay/interfaces'

// One made from the tool list starts bare, and a config can lack fields added
// later: fill in whatever is missing, keeping what's there. `nullIsSet`: a null
// was put there on purpose (a hotkey cleared) and stays.
export function fillDefaults<W extends Widget> (config: W, init: (wmId: number) => W, opts: { nullIsSet?: boolean } = {}): void {
  const c = config as unknown as Record<string, unknown>
  const defaults = init(config.wmId) as unknown as Record<string, unknown>
  const fresh = !Array.isArray(c.wmFlags) || (c.wmFlags as string[]).includes('uninitialized')
  for (const [k, v] of Object.entries(defaults)) {
    if (k === 'wmId' || k === 'wmType' || k === 'wmWants' || k === 'wmZorder') continue
    const missing = opts.nullIsSet ? c[k] === undefined : c[k] == null
    if (missing || (fresh && (k === 'wmFlags' || k === 'wmTitle'))) c[k] = v
  }
}

// The same for a tool with a `fill` of its own, in its setup: now, and again
// with every config taken in. One sent by a page that never had this window up
// lacks what was filled in here, and the window would draw from nothing.
export function keepFilled (fill: () => void): void {
  fill()
  watch(configTaken, fill, { flush: 'sync' })
}

const BASICS = new Set(['wmId', 'wmType', 'wmTitle', 'wmWants', 'wmZorder', 'wmFlags', 'anchor'])

// `config` lacks some of what `init` sets: fill that in, and touch nothing that
// is there (a null too: a key cleared on purpose). A missing on/off switch is
// off, as an older config means it, unless nothing of the tool's own is there.
export function fillHalfSaved<W extends Widget> (config: W, init: (w: W) => void): void {
  const c = config as unknown as Record<string, unknown>
  const w = { wmId: config.wmId, wmType: config.wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] } as unknown as W
  init(w)
  const all = Object.entries(w).filter(([k]) => !BASICS.has(k) || k === 'anchor')
  const empty = !all.some(([k]) => k !== 'anchor' && c[k] !== undefined)
  for (const [k, v] of all) if (c[k] === undefined && (empty || typeof v !== 'boolean')) c[k] = v
}

// For a tool's setup. `init` sets everything a new one starts with. True: this
// is a new one, set up now. Any other gets what it lacks, and again when
// another page's save brings such an entry in.
export function fillTool<W extends Widget> (config: W, init: (w: W) => void): boolean {
  const isNew = config.wmFlags.includes('uninitialized')
  if (isNew) init(config)
  keepFilled(() => { fillHalfSaved(config, init) })
  return isNew
}

// Campaign and the run timer it brings along, on their first sight. The native
// app opens Campaign's page in Settings with the same click, and showing a
// window shuts Settings: then they wait behind it.
export function showNew (wm: WidgetManager, config: Widget): void {
  if (wm.widgets.value.some(w => w.wmId !== config.wmId && w.wmZorder === 'exclusive' && w.wmWants === 'show')) config.wmWants = 'show'
  else wm.show(config.wmId)
}
