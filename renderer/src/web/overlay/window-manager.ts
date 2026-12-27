// The windows on the overlay: which are shown, in what order they lie, and
// opening, closing, adding and removing them. Widgets reach it as inject('wm').
// Each window's state is in its settings entry, so it outlives a restart.
import { computed, readonly, shallowRef } from 'vue'
import { AppConfig } from '@/web/Config'
import { nextWidgetId } from './next-id'
import { Host } from '@/web/background/IPC'
import { requestRestore } from '@/web/woke/ui/window-anchor'
import { openNatively, windowIsAlone, windowIsNative } from '@/web/woke/shared/native'
import type { Widget, WidgetManager } from './interfaces'
import { keepZorderUnderCap } from './zorder'

// The game's side panels (stash, inventory) are this wide for the screen's height.
const PANEL_TO_HEIGHT = 986 / 1600

const isOpen = (w: Widget) => w.wmWants === 'show'
const has = (w: Widget, flag: Widget['wmFlags'][number]) => w.wmFlags.includes(flag)

export function createWindowManager () {
  // In a browser tab there is no game to be behind of.
  const active = shallowRef(!Host.isElectron)
  const uiHidden = shallowRef(false)
  const size = shallowRef({ width: window.innerWidth, height: window.innerHeight })
  window.addEventListener('resize', () => {
    size.value = { width: window.innerWidth, height: window.innerHeight }
  })

  const widgets = computed(() => AppConfig().widgets)
  const byId = (wmId: number) => widgets.value.find(w => w.wmId === wmId)!

  // One like Settings, that has the overlay to itself while it's open. One the native app draws
  // lies among its own, unless the app says it's alone.
  const exclusive = computed(() => widgets.value.find(w => isOpen(w) &&
    (windowIsNative(w.wmType) ? windowIsAlone(w.wmType) : w.wmZorder === 'exclusive')))
  // Always one: the menu has a place in the order.
  const highest = computed(() => widgets.value.reduce<Widget | undefined>((top, w) =>
    typeof w.wmZorder === 'number' && (!top || w.wmZorder > (top.wmZorder as number)) ? w : top, undefined)!)
  const front = computed(() => exclusive.value ?? highest.value)

  const visible = computed(() => {
    const inGame = !active.value
    const alone = exclusive.value && !(inGame && has(exclusive.value, 'invisible-on-blur')) ? exclusive.value : undefined
    const shown = widgets.value.filter(w => {
      if (!isOpen(w)) return false
      if (uiHidden.value) return !inGame && has(w, 'ignore-ui-visibility')
      if (inGame && has(w, 'invisible-on-blur')) return false
      return !alone || w === alone
    })
    return new Set(shown.map(w => w.wmId))
  })

  function show (wmId: number) {
    bringToTop(wmId)
    if (exclusive.value) hide(exclusive.value.wmId)
    const widget = byId(wmId)
    widget.wmWants = 'show'
    if (windowIsNative(widget.wmType)) openNatively(wmId, widget.wmType, settingsPlace(widget))
    requestRestore(wmId)
  }

  /** Where Settings is asked to open, by its flags (SettingsShell.vue), for the one the native app draws. */
  function settingsPlace (widget: Widget) {
    const place: Record<string, string | number> = {}
    for (const flag of widget.wmFlags) {
      const [, what, value] = /^settings::(page|find|widget)=(.*)$/.exec(flag) ?? []
      if (what) place[what] = what === 'widget' ? Number(value) : value
    }
    if (!Object.keys(place).length) return undefined
    widget.wmFlags = widget.wmFlags.filter(f => !f.startsWith('settings::'))
    return place
  }

  function hide (wmId: number) {
    byId(wmId).wmWants = 'hide'
  }

  function bringToTop (wmId: number) {
    const widget = byId(wmId)
    if (widget === highest.value || widget.wmZorder === 'exclusive') return
    widget.wmZorder = (highest.value.wmZorder as number) + 1
    // Past the cap a panel covers the item tooltip and pop-ups.
    keepZorderUnderCap(widgets.value)
  }

  function create (wmType: string) {
    widgets.value.push({
      wmId: nextWidgetId(widgets.value),
      wmType,
      wmTitle: '',
      wmWants: 'hide',
      wmZorder: null,
      // Its own component fills in the rest on first sight.
      wmFlags: ['uninitialized']
    })
  }

  function remove (wmId: number) {
    AppConfig().widgets = widgets.value.filter(w => w.wmId !== wmId)
  }

  function setFlag (wmId: number, flag: string, on: boolean) {
    const widget = byId(wmId)
    if (has(widget, flag) === on) return
    if (on) widget.wmFlags.push(flag)
    else widget.wmFlags = widget.wmFlags.filter(f => f !== flag)
  }

  /** The overlay came up over the game, or went away. */
  function setActive (on: boolean) {
    active.value = on
    if (on) return
    // The native app shuts its own: it says so here too while only a price check covers the page.
    for (const w of widgets.value) if (has(w, 'hide-on-blur') && !windowIsNative(w.wmType)) hide(w.wmId)
  }

  const wm: WidgetManager = {
    poePanelWidth: computed(() => Host.isElectron ? size.value.height * PANEL_TO_HEIGHT : 0),
    size: readonly(size),
    active,
    widgets,
    show,
    hide,
    remove,
    bringToTop,
    create,
    setFlag
  }
  return {
    wm,
    front,
    setActive,
    setUiHidden: (hidden: boolean) => { uiHidden.value = hidden },
    isVisible: (wmId: number) => visible.value.has(wmId)
  }
}
