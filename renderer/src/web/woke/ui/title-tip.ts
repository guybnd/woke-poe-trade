// Every `title` hover in the overlay shows in the app's own card, the same look
// as the WInfo card (HelpCard.vue), not the browser's grey tooltip. One listener
// for the whole page, so a plain `title="…"` anywhere just works.
//
// The browser draws its tooltip from the attribute, so while the pointer is on
// the element the title is taken off it, and put back when the pointer leaves.
// A press hides the card until the pointer leaves, with the title still off (put
// back, the browser would show it on the next nudge). A title that changes while
// hovered (Vue updating `:title`) is taken again and the card follows.
//
// Installed by page-hooks.ts, outside startup JS. The card draws itself (no
// Vue) and never covers a WInfo card or the item tooltip (v-item-tip).
//
// `data-tip-keys="Ctrl + Enter"` on the element adds its shortcut under the
// text as boxed keys, like WKbd. `data-tip-acts="click:Open|right:Menu"` adds
// what each mouse gesture does as a glyph and a word (mouse-glyph.ts), instead
// of a "Click: open" sentence. `data-tip-now` shows the card with no wait.
//
// Text cut short with "…" (text-overflow: ellipsis, as `.w-trunc` and
// Tailwind's `truncate` do) and no title of its own shows its whole text the
// same way, so a cut name or mod can always be read.
//
// An SVG shape's <title> child (a chart's patch mark, its last-league line, a
// point) shows in the same card, not the browser's grey box.
//
// Opt out with `data-native-title` on the element or a parent. The e2e harness
// turns it off (window.__wokeNativeTitles) so getByTitle finds hovered elements.
import { watch } from 'vue'
import { helpTip } from './help-tip'
import { tip as gameTip } from './tooltip/tooltip'
import { hotkeyParts, keyCap } from './key-label'
import { MOUSE_GLYPHS, tipActs } from './mouse-glyph'
import { tipZoom } from './popup-zoom'

const COLD_MS = 450
const SVG_NS = 'http://www.w3.org/2000/svg'
// Moving from one title straight to the next shows it at once, like the system tooltip.
const WARM_MS = 600

const CARD_STYLE = [
  'position:fixed', 'z-index:1002', 'left:0', 'top:0',
  'width:max-content', 'max-width:300px', 'padding:8px 10px', 'pointer-events:none',
  'background:var(--w-tip-bg)', 'border:1px solid var(--w-tip-line)', 'border-radius:var(--w-r-sm)',
  'box-shadow:var(--w-tip-shadow)', 'color:var(--w-fg)', 'font-size:var(--w-fs-sm)', 'font-weight:400',
  'line-height:1.45', 'white-space:pre-line', 'text-align:left', 'overflow-wrap:anywhere'
].join(';')
const KEYS_STYLE = 'display:flex;gap:3px;margin-top:5px'
const ACTS_STYLE = 'display:flex;flex-wrap:wrap;gap:4px 10px;margin-top:4px;color:var(--w-dim);font-size:var(--w-fs-xs)'
const ACT_STYLE = 'display:inline-flex;align-items:center;gap:4px;white-space:nowrap'
const KBD_STYLE = [
  'font-family:var(--w-num)', 'font-size:var(--w-fs-xs)', 'line-height:calc(14px * var(--w-text-scale, 1))', 'padding:0 5px',
  'border:1px solid var(--w-line-strong)', 'border-bottom-width:2px', 'border-radius:var(--w-r-sm)', 'color:var(--w-fg)'
].join(';')

// The card's content: the text, then the shortcut's keys if the element names
// one, then what its mouse gestures do.
export function fillTipCard (card: HTMLElement, text: string, keys: string | null, acts: string | null = null) {
  card.textContent = text.trim()
  const gestures = tipActs(acts)
  if (gestures.length) {
    const row = card.ownerDocument.createElement('div')
    row.setAttribute('style', ACTS_STYLE)
    for (const g of gestures) {
      const act = card.ownerDocument.createElement('span')
      act.setAttribute('style', ACT_STYLE)
      act.setAttribute('data-tip-act', g.act)
      // Our own constant markup, then the word as text.
      act.innerHTML = MOUSE_GLYPHS[g.act]
      if (g.label) act.appendChild(card.ownerDocument.createTextNode(g.label))
      row.appendChild(act)
    }
    card.appendChild(row)
  }
  const parts = hotkeyParts(keys)
  if (!parts.length) return
  const row = card.ownerDocument.createElement('div')
  row.setAttribute('style', KEYS_STYLE)
  for (const k of parts) {
    const kbd = card.ownerDocument.createElement('kbd')
    kbd.setAttribute('style', KBD_STYLE)
    kbd.textContent = keyCap(k)
    row.appendChild(kbd)
  }
  card.appendChild(row)
}

export function installTitleTips (doc: Document = document): () => void {
  const win = doc.defaultView
  if (!win || (win as unknown as { __wokeNativeTitles?: boolean }).__wokeNativeTitles) return () => {}
  let card: HTMLElement | null = null
  let held: Element | null = null
  // The title taken off `held`; null once Vue cleared it, so it isn't put back.
  let text: string | null = null
  let at = { x: 0, y: 0 }
  let timer: ReturnType<typeof setTimeout> | undefined
  let lastShown = 0
  // No card for `held` until the pointer leaves it (pressed, or cancelled).
  let muted = false
  // `held` is cut-off text with no title: nothing to take off or put back.
  let cut = false
  // `held` is an SVG shape titled by a <title> child (a chart's patch mark, a
  // line): the <title> is taken out of the shape while held, so the browser has
  // nothing to draw, and put back when the pointer leaves. Vue keeps the node and
  // patches it out there (svgWatch follows), so what goes back is Vue's latest,
  // an empty title too.
  let svgTitle: Element | null = null
  const svgWatch = new MutationObserver(() => {
    if (!svgTitle) return
    text = svgTitle.textContent || null
    if (!text?.trim()) hide()
    else if (card) show()
  })

  const observer = new MutationObserver(() => {
    if (!held) return
    const now = held.getAttribute('title')
    if (now != null) take(held)
    text = now
    if (!now?.trim()) hide()
    else if (card) show()
  })

  function take (el: Element) {
    el.removeAttribute('title')
    observer.takeRecords()
  }

  function show () {
    if (!held || muted || !text?.trim() || !held.isConnected) return
    // Never over a WInfo card or the item tooltip.
    if (helpTip.value || gameTip.value) return
    lastShown = Date.now()
    if (!card) {
      card = doc.createElement('div')
      card.setAttribute('role', 'tooltip')
      card.setAttribute('data-w-popup', '')
      // The game look frames it like a panel: bronze line and lit corners (game-look.css).
      card.className = 'w-tip-card w-corners'
      card.setAttribute('style', CARD_STYLE + ';visibility:hidden')
      doc.body.appendChild(card)
    }
    fillTipCard(card, text, held.getAttribute('data-tip-keys'), held.getAttribute('data-tip-acts'))
    // As big as the window the title is in (popup-zoom.ts). With CSS zoom,
    // left and top are in zoomed units.
    const scale = tipZoom(held)
    card.style.zoom = String(scale)
    const r = card.getBoundingClientRect()
    const p = placeAtPointer(at, r, { width: win!.innerWidth, height: win!.innerHeight })
    card.style.left = `${p.left / scale}px`
    card.style.top = `${p.top / scale}px`
    card.style.visibility = 'visible'
  }

  function hide () {
    clearTimeout(timer)
    timer = undefined
    if (card) {
      lastShown = Date.now()
      card.remove()
      card = null
    }
  }

  function release () {
    hide()
    if (!held) return
    observer.disconnect()
    if (svgTitle) {
      svgWatch.disconnect()
      if (held.isConnected && !svgTitle.parentNode) held.append(svgTitle)
    } else if (!cut && text != null && !held.hasAttribute('title')) held.setAttribute('title', text)
    svgTitle = null
    cut = false
    held = null
    text = null
    muted = false
  }

  // An SVG element's own <title> child, which the browser shows as its tooltip.
  function svgTitleOf (node: Element): Element | null {
    if (node.namespaceURI !== SVG_NS) return null
    for (const c of node.children) if (c.localName === 'title' && c.namespaceURI === SVG_NS) return c
    return null
  }

  // The element whose title the browser would show for this target, unless it
  // or a parent opts out with `data-native-title`.
  function titled (target: EventTarget | null): Element | null {
    const found = titledNode(target)
    return found?.closest('[data-native-title]') ? null : found
  }
  function titledNode (target: EventTarget | null): Element | null {
    let node = target instanceof Element ? target : null
    while (node && node !== doc.documentElement) {
      if (node.hasAttribute('data-native-title')) return null
      // The held SVG shape: its <title> is out while held, but it's still the one.
      if (node === held && svgTitle) return node
      if (svgTitleOf(node)?.textContent?.trim()) return node
      const t = node.getAttribute('title')
      if (t?.trim()) return node instanceof HTMLElement && !(node instanceof HTMLIFrameElement) ? node : null
      // title="" (WInfo) silences any title further up, as in the browser.
      if (t != null) return null
      node = node.parentElement
    }
    return null
  }

  // Text ending in "…" under the pointer (the target or a parent close by),
  // when nothing above it has a title or the item tooltip.
  function cutShort (target: EventTarget | null): HTMLElement | null {
    // An icon (svg) inside a cut label counts as the label.
    let node: HTMLElement | null = target instanceof HTMLElement ? target : (target instanceof Element ? target.parentElement : null)
    // Inside the titled element already showing (its title is off while held): that title wins.
    if (held && !cut && node && held.contains(node)) return null
    for (let i = 0; node && i < 3; i++) {
      const el: HTMLElement = node
      node = el.parentElement
      if (el.scrollWidth <= el.clientWidth + 1) continue
      if (win!.getComputedStyle(el).textOverflow !== 'ellipsis') continue
      if (el.closest('[title], [data-native-title], [data-item-tip]')) return null
      return el.textContent?.trim() ? el : null
    }
    return null
  }

  function onOver (e: MouseEvent) {
    at = { x: e.clientX, y: e.clientY }
    // Dragging (a number, a pin, the rail grip): no tooltips, as in the browser.
    if (e.buttons !== 0 && !held) return
    let found = titled(e.target)
    const short = found ? null : cutShort(e.target)
    if (short) found = short
    // Moving within the titled element that's showing: its title is off, so titled() can't see it.
    else if (!found && held && !cut && e.target instanceof Node && held.contains(e.target)) found = held
    if (found !== held) {
      release()
      if (!found || e.buttons !== 0) return
      held = found
      if (short) {
        cut = true
        text = short.textContent!.replace(/\s+/g, ' ')
      } else if ((svgTitle = svgTitleOf(held))) {
        text = svgTitle.textContent
        svgTitle.remove()
        svgWatch.observe(svgTitle, { childList: true, characterData: true, subtree: true })
        // A chart inside an item row (a Market line's patch mark): the item
        // tooltip skips a `data-tip-now` part (item-tip.ts), and this listener
        // runs first (capture), so the mark's own card shows, not the item's.
        held.setAttribute('data-tip-now', '')
      } else {
        text = held.getAttribute('title')
        take(held)
        observer.observe(held, { attributes: true, attributeFilter: ['title'] })
      }
    }
    if (muted || card || timer) return
    // `data-tip-now` (a stack bar piece, Guy 2026-11-30): no wait, it's a quick read.
    if (Date.now() - lastShown < WARM_MS || held?.closest('[data-tip-now]')) show()
    else timer = setTimeout(() => { timer = undefined; show() }, COLD_MS)
  }

  // Installed mid-hover: the pointer's element had its mouseover before this ran.
  let primed = false
  function onMove (e: MouseEvent) {
    if (!primed) {
      primed = true
      onOver(e)
    }
    at = { x: e.clientX, y: e.clientY }
    // Removed from under the pointer (v-if, a list re-render): no mouseout comes.
    if (held && !held.isConnected) release()
  }

  function onOut (e: MouseEvent) {
    const to = e.relatedTarget as Node | null
    if (!held || (to && held.contains(to))) return
    release()
  }

  // A drag ended over a title: no mouseover comes until the pointer moves on.
  function onUp (e: PointerEvent) {
    if (!held) onOver(e)
  }

  // Pressed, focus to the game, a scroll or a drag: no card, and none pending,
  // until the pointer leaves.
  function cancel () {
    if (!held) return
    muted = true
    hide()
  }

  // A WInfo card or the item tooltip came up (the item's data loads on first hover).
  const stopWatch = watch([helpTip, gameTip], ([h, g]) => { if (h || g) hide() })

  const listen: Array<[EventTarget, string, EventListener, AddEventListenerOptions | boolean]> = [
    [doc, 'mouseover', onOver as EventListener, true],
    [doc, 'mousemove', onMove as EventListener, { capture: true, passive: true }],
    [doc, 'mouseout', onOut as EventListener, true],
    [doc, 'pointerdown', cancel, true],
    [doc, 'pointerup', onUp as EventListener, true],
    [win, 'blur', cancel, false],
    [win, 'scroll', cancel, true],
    [win, 'dragstart', cancel, true]
  ]
  for (const [t, type, fn, opts] of listen) t.addEventListener(type, fn, opts)
  return () => {
    release()
    stopWatch()
    for (const [t, type, fn, opts] of listen) t.removeEventListener(type, fn, opts)
  }
}

// Under the pointer, the way the system tooltip sits; above it when there's no
// room below. Kept inside the window.
export function placeAtPointer (
  at: { x: number, y: number },
  card: { width: number, height: number },
  screen: { width: number, height: number }
): { left: number, top: number } {
  const GAP = 8
  const left = Math.max(GAP, Math.min(at.x - 8, screen.width - card.width - GAP))
  const below = at.y + 20
  const top = below + card.height <= screen.height - GAP
    ? below
    : Math.max(GAP, at.y - 8 - card.height)
  return { left, top }
}
