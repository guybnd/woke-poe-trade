// A tool window opens at the height it last had (Guy's pick B, 22 Dec).
// Opening a tool, or switching its tab, used to make the window change size
// over and over as each part drew in (up to 1.7 s after a tab switch), so its
// bottom edge and whatever sat under it jumped. Now the window keeps the
// height it had last time for that tool and tab while it fills, the empty
// part shows faint placeholder rows (Guy's note: so it doesn't look
// unfinished), and once its content stops changing it fits it exactly.
//
// Only for windows that size themselves: one the player resized keeps that
// size anyway. Styles are set on the elements directly, before the browser
// paints, so the first frame is already at the held height.
import { onBeforeUnmount, onMounted, watch } from 'vue'
import type { Ref } from 'vue'
import { motionOff } from './motion'

const STORE = 'woke.panel-heights'
const MAX_KEYS = 300
// Content unchanged this long: it has filled.
const SETTLE_MS = 350
// Never held longer than this.
const MAX_HOLD_MS = 2000
const GAP_CLASS = 'w-hold-gap'

let heights: Record<string, number> | null = null
function store (): Record<string, number> {
  if (heights) return heights
  try { heights = JSON.parse(localStorage.getItem(STORE) ?? '{}') ?? {} } catch { heights = {} }
  return heights!
}
function remember (key: string, h: number) {
  const all = store()
  if (all[key] === h) return
  // Newest last, so the oldest go first past MAX_KEYS.
  const rest = Object.entries(all).filter(([k]) => k !== key)
  heights = Object.fromEntries([...rest.slice(Math.max(0, rest.length - MAX_KEYS + 1)), [key, h]])
  try { localStorage.setItem(STORE, JSON.stringify(heights)) } catch {}
}

/** For tests: forget every held height. */
export function forgetPanelHeights () { heights = {} }

export function usePanelHold (opts: {
  root: Ref<HTMLElement | null>
  body: Ref<HTMLElement | null>
  // The window and tab: null when this window doesn't hold (resized, minimized, not a tool).
  key: () => string | null
  // A body whose content stretches to fill it (WPanel fill): held, but no
  // placeholder rows, which would squeeze the content instead.
  fill?: () => boolean
}) {
  let heldKey: string | null = null
  let settleTimer = 0
  let capTimer = 0
  let lastNatural = -1
  let shown = false
  let sizes: ResizeObserver | null = null
  // The height last measured, and for which window and tab. Measured where
  // the layout is fresh anyway (the resize callbacks), so a tab switch needn't
  // lay out the page it's leaving: that cost the loot filter's Gear page up to
  // 70 ms a switch (2026-12-23).
  let seen: { key: string, h: number } | null = null

  // The window's height without the hold: its content's bottom, plus what
  // comes after the body (footer, frame).
  function natural (): number | null {
    const root = opts.root.value
    const body = opts.body.value
    if (!root || !body || !root.offsetHeight) return null
    let bottom = body.offsetTop
    for (const kid of body.children) {
      const el = kid as HTMLElement
      if (el.offsetParent !== root || !el.offsetHeight) continue
      bottom = Math.max(bottom, el.offsetTop + el.offsetHeight)
    }
    const pad = parseFloat(getComputedStyle(body).paddingBottom) || 0
    // Children's offsets ignore scrolling, so a scrolling body's content
    // counts in full (the window's max-height caps the hold anyway). Never
    // scrollHeight: that counts the placeholder rows too.
    const after = root.offsetHeight - (body.offsetTop + body.offsetHeight)
    return Math.ceil(bottom + pad + after)
  }

  function clear () {
    clearTimeout(settleTimer)
    clearTimeout(capTimer)
    const root = opts.root.value
    const body = opts.body.value
    root?.style.removeProperty('min-height')
    if (body) { body.classList.remove(GAP_CLASS); body.style.removeProperty('--w-hold-gap') }
  }

  function release () {
    const key = heldKey
    heldKey = null
    clear()
    const h = natural()
    if (key && h) remember(key, h)
  }
  // Leaving a tab: keep what it last measured, without measuring it again.
  function leave (key: string | null) {
    heldKey = null
    clear()
    if (key && seen?.key === key) remember(key, seen.h)
  }

  // Placeholder rows fill what the content doesn't, and the hold ends once
  // the content has stopped changing.
  function track () {
    if (!heldKey) return
    const body = opts.body.value
    const root = opts.root.value
    const h = natural()
    if (!body || !root || h == null) return
    seen = { key: heldKey, h }
    const held = parseFloat(root.style.minHeight) || 0
    const gap = Math.max(0, Math.floor(held - h))
    if (gap > 8 && !opts.fill?.()) {
      body.style.setProperty('--w-hold-gap', `${gap}px`)
      body.classList.add(GAP_CLASS)
    } else {
      body.classList.remove(GAP_CLASS)
    }
    if (h !== lastNatural) {
      lastNatural = h
      clearTimeout(settleTimer)
      settleTimer = window.setTimeout(release, SETTLE_MS)
    }
  }

  function hold () {
    if (heldKey) release()
    const key = opts.key()
    const root = opts.root.value
    if (!key || !root || motionOff()) return
    const h = store()[key]
    heldKey = key
    lastNatural = -1
    if (h) {
      const cap = parseFloat(getComputedStyle(root).maxHeight)
      root.style.minHeight = `${Number.isFinite(cap) ? Math.min(h, cap) : h}px`
    }
    // Measured once the new page is in (next frame, or when the body's child
    // list or a size changes): measuring here would lay out the page being left.
    requestAnimationFrame(track)
    capTimer = window.setTimeout(release, MAX_HOLD_MS)
  }

  // A size change while not holding (a fold, a live list): kept once it rests,
  // not measured and saved every frame.
  let noteTimer = 0
  function noteLater () {
    clearTimeout(noteTimer)
    noteTimer = window.setTimeout(() => {
      if (heldKey || !shown) return
      const key = opts.key()
      const h = natural()
      if (key && h) { seen = { key, h }; remember(key, h) }
    }, SETTLE_MS)
  }

  // A tab switch: what the old tab measured is kept, then the new one holds.
  watch(() => opts.key(), (key, was) => {
    if (key === was) return
    clearTimeout(noteTimer)
    if (heldKey || (was && shown)) leave(was ?? null)
    if (key && shown) hold()
  }, { flush: 'pre' })

  onMounted(() => {
    const root = opts.root.value
    if (!root) return
    // Opening: the window goes from no size (hidden) to a size.
    sizes = new ResizeObserver(() => {
      const visible = !!root.offsetHeight
      if (visible && !shown) { shown = true; hold(); return }
      if (!visible && shown) {
        shown = false
        if (heldKey) { heldKey = null; clear() }
        return
      }
      if (heldKey) track()
      else if (visible) {
        const key = opts.key()
        const h = natural()
        if (key && h) seen = { key, h }
        noteLater()
      }
    })
    sizes.observe(root)
    // Content swapped inside the body (a tab's page) is watched too.
    const kids = new MutationObserver(() => {
      for (const kid of opts.body.value?.children ?? []) sizes?.observe(kid)
      if (heldKey) track()
    })
    // The body comes with the window's first opening (WPanel).
    const watchBody = (body: HTMLElement | null) => {
      if (!body) return
      sizes?.observe(body)
      for (const kid of body.children) sizes?.observe(kid)
      kids.observe(body, { childList: true })
    }
    watchBody(opts.body.value)
    const stopBody = watch(opts.body, watchBody, { flush: 'post' })
    onBeforeUnmount(() => stopBody())
    onBeforeUnmount(() => kids.disconnect())
    if (root.offsetHeight) { shown = true; hold() }
  })
  onBeforeUnmount(() => {
    clearTimeout(noteTimer)
    sizes?.disconnect()
    if (heldKey) release()
  })
}
