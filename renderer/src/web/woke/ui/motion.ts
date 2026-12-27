// Small motions from Guy's feel picks: tab pages slide in from the side of
// the tab picked, folds glide open and shut, numbers roll when they change.
// All are short, transform/opacity or one box's height, and every one is
// skipped when the system asks for less motion.
//
// The overlay draws without the GPU, so each animated frame is a repaint:
// keep them short, and never leave an animation holding its last frame
// (fill "both"/"forwards" keeps the element on its own layer for good).
import { nextTick } from 'vue'
import type { Directive } from 'vue'

export const EASE = 'cubic-bezier(0.2, 0.8, 0.2, 1)'
export const TAB_SLIDE_MS = 150
export const FOLD_MS = 130
export const ROLL_MS = 220
const MAX_SLIDE_NODES = 2500

let reduced: MediaQueryList | null = null
export function motionOff (): boolean {
  if (typeof window === 'undefined' || !window.matchMedia) return true
  // Settings › Look, "Animations" (motion-setting.ts).
  if (typeof document !== 'undefined' && document.documentElement.dataset.wokeMotion === 'off') return true
  reduced ??= window.matchMedia('(prefers-reduced-motion: reduce)')
  return reduced.matches
}

// Animations held by tests or a screenshot can turn this off.
function canAnimate (el: Element | null | undefined): el is HTMLElement {
  return !!el && el instanceof HTMLElement && typeof el.animate === 'function' && !motionOff() && el.isConnected
}

// ---- Tab pages ----

// A page slides in from the side of the tab that was picked: from the right
// for a tab further right. Only what comes after the tab bar moves (its
// following siblings, or its wrapper's when the bar sits alone in one), and
// each sibling marked data-tab-still stays put. The parent clips sideways for
// the slide, so no scrollbar flickers in.
export function slidePage (bar: HTMLElement, dir: number) {
  // Without the graphics card the page just shows (ui/draw-mode.ts).
  if (!canAnimate(bar) || !dir || document.documentElement.dataset.wokeDraw === 'cpu') return
  let from: Element = bar
  for (let up = 0; up < 3 && !from.nextElementSibling; up++) {
    const parent = from.parentElement
    if (!parent || parent.matches('[data-w-panel], .w-surface')) break
    from = parent
  }
  let pages: HTMLElement[] = []
  for (let el = from.nextElementSibling; el; el = el.nextElementSibling) {
    if (el instanceof HTMLElement && !el.hasAttribute('data-tab-still') && el.getClientRects().length) pages.push(el)
  }
  // In a window's tab row, only its body (data-tab-page) is the page: the
  // toolbar, footer and edges stay put.
  const marked = pages.filter(p => p.hasAttribute('data-tab-page'))
  if (marked.length) pages = marked
  // A huge page (the loot filter editor) costs too much to move without the
  // GPU: it just shows.
  let count = 0
  for (const p of pages) count += p.getElementsByTagName('*').length
  if (!pages.length || count > MAX_SLIDE_NODES) return
  const parent = pages[0].parentElement
  const clip = parent && parent.style.overflowX === '' ? parent : null
  if (clip) clip.style.overflowX = 'clip'
  let left = pages.length
  for (const page of pages) {
    const run = page.animate([
      { transform: `translateX(${dir * 28}px)`, opacity: 0 },
      { transform: 'none', opacity: 1 }
    ], { duration: TAB_SLIDE_MS, easing: EASE })
    const done = () => { if (--left === 0 && clip) clip.style.removeProperty('overflow-x') }
    run.onfinish = done
    run.oncancel = done
  }
}

// ---- Folds ----

// Called as a fold head is clicked, before its handler runs: notes the
// heights around it, and once the fold has opened or shut, glides the box
// that changed from its old height to its new one. Rows below move with it
// instead of jumping, and what the fold showed fades in.
const FOLD_LEVELS = 4
let pendingFold: AbortController | null = null
export function glideFold (head: Element, click?: Event) {
  // A click stopped before it reached the window never ran its listener: drop it.
  pendingFold?.abort()
  pendingFold = null
  if (!canAnimate(head)) return
  const chain: Array<{ el: HTMLElement, h: number, kids: Set<Element> }> = []
  let el = head.parentElement
  for (let i = 0; el && i < FOLD_LEVELS; i++, el = el.parentElement) {
    chain.push({ el, h: el.getBoundingClientRect().height, kids: new Set(el.children) })
    if (el.matches('[data-w-panel], .w-surface, .w-scroll, [data-w-window-sized]')) break
  }
  if (!chain.length) return
  // After the click's own handler (this runs last, on the window) and Vue's
  // update, before the browser paints the new layout.
  const own = new AbortController()
  pendingFold = own
  window.addEventListener('click', (e) => {
    own.abort()
    if (pendingFold === own) pendingFold = null
    if (click && e !== click) return
    nextTick(() => {
      for (const c of chain) {
        if (!c.el.isConnected) return
        const h = c.el.getBoundingClientRect().height
        if (Math.abs(h - c.h) < 1) continue
        // A box whose height its parent fixes (a scroller) doesn't change: go on up.
        glideHeight(c.el, c.h, h)
        if (h > c.h) {
          for (const kid of c.el.children) {
            if (!c.kids.has(kid) && kid instanceof HTMLElement) {
              kid.animate([{ opacity: 0 }, { opacity: 1 }], { duration: FOLD_MS, easing: 'linear' })
            }
          }
        }
        return
      }
    })
  }, { signal: own.signal })
}

// The overflow a box had before its first glide, and the glide running on it:
// a second click mid-glide takes over without keeping the clip for good.
const gliding = new WeakMap<HTMLElement, { overflow: string, run: Animation }>()
function glideHeight (el: HTMLElement, from: number, to: number) {
  // Measured in screen px, set in the box's own: the panel's zoom scales it again.
  const z = (el as HTMLElement & { currentCSSZoom?: number }).currentCSSZoom || 1
  const was = gliding.get(el)
  const overflow = was ? was.overflow : el.style.overflow
  if (was) { was.run.onfinish = null; was.run.oncancel = null; was.run.cancel() }
  el.style.overflow = 'clip'
  const run = el.animate([{ height: `${from / z}px` }, { height: `${to / z}px` }], { duration: FOLD_MS, easing: EASE })
  gliding.set(el, { overflow, run })
  const done = () => {
    if (gliding.get(el)?.run !== run) return
    gliding.delete(el)
    el.style.overflow = overflow
  }
  run.onfinish = done
  run.oncancel = done
}

// Fold heads anywhere: WFoldHead and every button that opens and shuts a
// section in place (aria-expanded, not a menu or a list that pops up).
let foldsOn = false
export function installFoldGlide () {
  if (foldsOn || typeof document === 'undefined') return
  foldsOn = true
  document.addEventListener('click', (e) => {
    if (e.button !== 0) return
    const head = (e.target as Element | null)?.closest?.('[aria-expanded]:not([aria-haspopup]):not([role="combobox"]), [data-fold-head]')
    if (!head || head.closest('[data-no-glide]')) return
    glideFold(head, e)
  }, true)
}

// ---- Numbers ----

// v-roll="value": when value changes (not on first show), the old figure
// rolls up and out as the new one rolls in. For headline figures only (a
// total, a verdict): a list where many change at once would be a slot machine.
interface RollState { last: unknown, ghost: HTMLElement | null }
const rolls = new WeakMap<HTMLElement, RollState>()
export const vRoll: Directive<HTMLElement, unknown> = {
  mounted (el, b) { rolls.set(el, { last: b.value, ghost: null }) },
  beforeUpdate (el, b) {
    const st = rolls.get(el)
    if (!st || Object.is(st.last, b.value) || !canAnimate(el) || !el.getClientRects().length) return
    // The old figure, frozen as it was drawn, over the new one.
    st.ghost?.remove()
    const ghost = el.cloneNode(true) as HTMLElement
    // A picture of the old figure: no ids, test hooks, titles or hover handlers.
    for (const n of [ghost, ...ghost.querySelectorAll('*')]) {
      for (const a of [...n.attributes]) {
        if (a.name === 'id' || a.name === 'title' || a.name.startsWith('data-') || a.name.startsWith('aria-')) n.removeAttribute(a.name)
      }
    }
    ghost.setAttribute('aria-hidden', 'true')
    ghost.setAttribute('inert', '')
    st.ghost = ghost
  },
  updated (el, b) {
    const st = rolls.get(el)
    if (!st) return
    const was = st.last
    st.last = b.value
    const ghost = st.ghost
    st.ghost = null
    if (!ghost || Object.is(was, b.value) || !canAnimate(el)) return
    const box = el.getBoundingClientRect()
    const host = el.offsetParent instanceof HTMLElement ? el.offsetParent : null
    if (!host) return
    const hostBox = host.getBoundingClientRect()
    const scale = box.width && el.offsetWidth ? box.width / el.offsetWidth : 1
    const look = getComputedStyle(el)
    Object.assign(ghost.style, {
      position: 'absolute',
      left: `${(box.left - hostBox.left) / scale - host.clientLeft + host.scrollLeft}px`,
      top: `${(box.top - hostBox.top) / scale - host.clientTop + host.scrollTop}px`,
      font: look.font,
      color: look.color,
      whiteSpace: 'nowrap',
      width: `${el.offsetWidth}px`,
      height: `${el.offsetHeight}px`,
      margin: '0',
      pointerEvents: 'none'
    })
    host.appendChild(ghost)
    const lift = Math.max(6, Math.round(el.offsetHeight * 0.7))
    const out = ghost.animate([{ transform: 'none', opacity: 1 }, { transform: `translateY(${-lift}px)`, opacity: 0 }], { duration: ROLL_MS, easing: EASE })
    out.onfinish = () => ghost.remove()
    out.oncancel = () => ghost.remove()
    el.animate([{ transform: `translateY(${lift}px)`, opacity: 0 }, { transform: 'none', opacity: 1 }], { duration: ROLL_MS, easing: EASE })
  },
  unmounted (el) { rolls.get(el)?.ghost?.remove(); rolls.delete(el) }
}

// ---- New rows ----

// Rows that weren't there a moment ago fade up into place (Ctrl+Space as you
// type, listings as they arrive). `seen` remembers the rows already shown, so
// a row Vue kept stays still. Only the first `cap` new rows move; `stagger`
// starts each one a little after the last.
export function settleRows (rows: Iterable<Element>, seen: WeakSet<Element>, opts: { ms?: number, stagger?: number, cap?: number, rise?: number } = {}) {
  const { ms = 110, stagger = 0, cap = 24, rise = 4 } = opts
  let n = 0
  for (const row of rows) {
    if (seen.has(row)) continue
    seen.add(row)
    if (n >= cap || !canAnimate(row)) continue
    row.animate([{ transform: `translateY(${rise}px)`, opacity: 0 }, { transform: 'none', opacity: 1 }],
      { duration: ms, delay: n * stagger, easing: EASE, fill: 'backwards' })
    n++
  }
}
