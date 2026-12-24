// A dock card as the native app draws it: what the page laid out, as a list of
// boxes, texts, signs and pictures with their places. The page isn't on screen
// while you play, so nothing here may wait for a drawn frame.

type Rect = [number, number, number, number]
export type CardPart =
  | { k: 'box', r: Rect, bg?: string, line?: [string, number, number, number, number], round?: number }
  | { k: 'text', r: Rect, t: string, f: 'num' | 'label' | 'body' | 'mono', s: number, c: string, b?: true, cut?: true, under?: true, through?: true }
  | { k: 'sign', r: Rect, t: string, s: number, c: string }
  | { k: 'img', r: Rect, src: string, o?: number }
  | { k: 'svg', r: Rect, src: string }
  // The mouse on it; `n` goes back with a click.
  // A box to type in: `u` names it, `on` has the keyboard.
  | { k: 'field', r: Rect, u: number, n: number, v: string, ph?: string, s: number, c: string, num?: true, right?: true, on?: true }
  | { k: 'hit', r: Rect, n: number, tip?: string, off?: true }
export interface CardPicture { w?: number, h: number, parts: CardPart[], rich?: true }

const round = (v: number) => Math.round(v * 10) / 10

/** "#rrggbbaa" of a computed colour, `null` when it can't be seen. */
export function hexOf (css: string, opacity = 1): string | null {
  let v: number[]
  const srgb = /^color\(srgb ([^)]*)\)$/.exec(css)
  if (srgb) {
    v = srgb[1].split(/[\s/]+/).filter(Boolean).map(Number)
    v = [v[0] * 255, v[1] * 255, v[2] * 255, v[3] ?? 1]
  } else {
    const m = /^rgba?\(([^)]*)\)$/.exec(css)
    if (!m) return null
    v = m[1].split(/[\s,/]+/).filter(Boolean).map(Number)
    v = [v[0], v[1], v[2], v[3] ?? 1]
  }
  const a = v[3] * opacity
  if (!(a > 0.004)) return null
  return '#' + [v[0], v[1], v[2], a * 255].map(n => Math.min(255, Math.max(0, Math.round(n))).toString(16).padStart(2, '0')).join('')
}

function fontOf (family: string): 'num' | 'label' | 'body' | 'mono' {
  const first = family.split(',')[0].replace(/["']/g, '').trim()
  if (/mono|consol/i.test(first)) return 'mono'
  if (first === 'FontinSmallCaps') return 'label'
  return first === 'Fontin' ? 'body' : 'num'
}

/** The lines a text was broken into, with each one's place. */
function linesOf (node: Text): Array<{ t: string, r: DOMRect }> {
  const text = node.data
  const range = document.createRange()
  range.selectNodeContents(node)
  const rects = range.getClientRects()
  if (rects.length <= 1) return rects.length ? [{ t: text.replace(/\s+/g, ' '), r: rects[0] }] : []
  const out: Array<{ t: string, r: DOMRect }> = []
  for (const m of text.matchAll(/\S+\s*/g)) {
    range.setStart(node, m.index)
    range.setEnd(node, m.index + m[0].trimEnd().length)
    const r = range.getBoundingClientRect()
    const last = out[out.length - 1]
    if (last && Math.abs(last.r.top - r.top) < 2) {
      last.t += m[0].replace(/\s+/g, ' ')
      last.r = new DOMRect(last.r.left, last.r.top, r.right - last.r.left, last.r.height)
    } else out.push({ t: m[0].replace(/\s+/g, ' '), r })
  }
  return out
}

/** A box's own number, for as long as the page keeps it. */
const numbers = new WeakMap<HTMLElement, number>()
let last = 0
export function numberOf (el: HTMLElement): number {
  let n = numbers.get(el)
  if (n == null) numbers.set(el, n = ++last)
  return n
}
export const isTextBox = (el: Element): el is HTMLInputElement => el instanceof HTMLInputElement && ['text', 'number', 'search', ''].includes(el.type)

const CLICKS = 'button, a[href], [role="button"], [role="switch"], [role="checkbox"], [role="menuitem"], input[type="checkbox"], label, summary'

export function pictureOf (root: HTMLElement): { picture: CardPicture, hits: HTMLElement[] } {
  const at = root.getBoundingClientRect()
  const parts: CardPart[] = []
  const hits: HTMLElement[] = []
  const place = (r: { left: number, top: number, width: number, height: number }): Rect => [round(r.left - at.left), round(r.top - at.top), round(r.width), round(r.height)]
  let rich = false

  function text (node: Text, style: CSSStyleDeclaration, opacity: number, clip: DOMRect | null) {
    if (!node.data.trim()) return
    const c = hexOf(style.color, opacity)
    if (!c) return
    for (const l of linesOf(node)) {
      if (!l.t.trim()) continue
      const upper = style.textTransform === 'uppercase'
      const cut = clip != null && l.r.right > clip.right + 0.5
      if (clip && (l.r.left >= clip.right || l.r.top >= clip.bottom - 1 || l.r.bottom <= clip.top + 1)) continue
      const width = cut ? clip!.right - l.r.left : l.r.width
      const line = style.textDecorationLine
      parts.push({
        k: 'text',
        r: place({ left: l.r.left, top: l.r.top, width, height: l.r.height }),
        t: (upper ? l.t.toUpperCase() : l.t).trim(),
        f: fontOf(style.fontFamily),
        s: round(parseFloat(style.fontSize)),
        c,
        ...(Number(style.fontWeight) >= 600 && { b: true as const }),
        ...(cut && { cut: true as const }),
        ...(line.includes('underline') && { under: true as const }),
        ...(line.includes('line-through') && { through: true as const })
      })
    }
  }

  function walk (el: Element, opacity: number, clip: DOMRect | null) {
    const style = getComputedStyle(el)
    if (style.display === 'none' || style.visibility === 'hidden') return
    opacity *= Number(style.opacity)
    if (opacity < 0.01) return
    const r = el.getBoundingClientRect()
    // A picture half scrolled away can't be cut: it's there once most of it is.
    const half = !clip || el.childElementCount > 0 || (within(r, clip).width * within(r, clip).height >= r.width * r.height / 2)
    const seen = r.width > 0 && r.height > 0 && !(clip && (r.top >= clip.bottom || r.bottom <= clip.top || r.left >= clip.right))
    if (seen) {
      if (!half && el.matches('svg, img, canvas')) return
      if (el instanceof SVGSVGElement) { parts.push({ k: 'svg', r: place(r), src: svgOf(el) }); return }
      if (el instanceof HTMLImageElement) {
        if (el.getAttribute('src')) parts.push({ k: 'img', r: place(r), src: el.getAttribute('src')!, ...(opacity < 0.99 && { o: round(opacity) }) })
        return
      }
      if (el instanceof HTMLCanvasElement) { parts.push({ k: 'img', r: place(r), src: el.toDataURL() }); return }
      box(style, clip ? within(r, clip) : r, opacity)
      if (isTextBox(el)) {
        parts.push({
          k: 'field',
          r: place(r),
          u: numberOf(el),
          n: hits.length,
          v: el.value,
          s: round(parseFloat(style.fontSize)),
          c: hexOf(style.color, opacity) ?? '#ffffffff',
          ...(el.placeholder && { ph: el.placeholder }),
          ...(el.type === 'number' && { num: true as const }),
          ...(['right', 'end'].includes(style.textAlign) && { right: true as const }),
          ...(document.activeElement === el && { on: true as const })
        })
        hits.push(el)
        return
      }
      if (el.matches('input:not([type="checkbox"]):not([type="hidden"]), select, textarea')) rich = true
      const url = /^url\("?([^")]+)"?\)/.exec(style.backgroundImage)?.[1]
      if (url) parts.push({ k: 'img', r: place(r), src: url, ...(opacity < 0.99 && { o: round(opacity) }) })
      if (el.matches(CLICKS) || (style.cursor === 'pointer' && getComputedStyle(el.parentElement!).cursor !== 'pointer')) {
        const tip = el.getAttribute('title') || el.getAttribute('data-title') || el.getAttribute('aria-label')
        parts.push({ k: 'hit', r: place(r), n: hits.length, ...(tip && { tip }), ...((el as HTMLButtonElement).disabled === true && { off: true as const }) })
        hits.push(el as HTMLElement)
      }
      for (const which of ['::before', '::after']) sign(el, which, r, opacity)
    }
    const inner = style.overflowX !== 'visible' || style.overflowY !== 'visible' ? within(r, clip) : clip
    for (const child of el.childNodes) {
      if (child instanceof Text) { if (seen) text(child, style, opacity, inner) } else if (child instanceof Element) walk(child, opacity, inner)
    }
  }
  function box (style: CSSStyleDeclaration, r: DOMRect, opacity: number) {
    const bg = hexOf(style.backgroundColor, opacity)
    const w = [style.borderTopWidth, style.borderRightWidth, style.borderBottomWidth, style.borderLeftWidth].map(parseFloat)
    const colours = [style.borderTopColor, style.borderRightColor, style.borderBottomColor, style.borderLeftColor]
    const on = w.findIndex(v => v > 0)
    const line = on >= 0 ? hexOf(colours[on], opacity) : null
    if (!bg && !line) return
    const radius = Math.min(parseFloat(style.borderTopLeftRadius) || 0, r.height / 2)
    parts.push({ k: 'box', r: place(r), ...(bg && { bg }), ...(line && { line: [line, w[0], w[1], w[2], w[3]] as [string, number, number, number, number] }), ...(radius > 0 && { round: round(radius) }) })
  }
  // Font Awesome draws its signs with ::before, and so do a few marks of ours.
  function sign (el: Element, which: string, r: DOMRect, opacity: number) {
    const s = getComputedStyle(el, which)
    if (s.content === 'none' || s.content === 'normal' || s.display === 'none') return
    const t = /^"([\s\S]*)"$/.exec(s.content)?.[1]
    const c = hexOf(s.color, opacity * (Number(s.opacity) || 0))
    if (!t || !c) return
    if (/Font Awesome/i.test(s.fontFamily)) { parts.push({ k: 'sign', r: place(r), t, s: round(parseFloat(s.fontSize)), c }) }
  }
  walk(root, 1, null)
  return { picture: { h: round(at.height), parts, ...((rich as boolean) && { rich: true as const }) }, hits }
}

function within (r: DOMRect, clip: DOMRect | null): DOMRect {
  if (!clip) return r
  const [l, t, right, b] = [Math.max(r.left, clip.left), Math.max(r.top, clip.top), Math.min(r.right, clip.right), Math.min(r.bottom, clip.bottom)]
  return new DOMRect(l, t, Math.max(0, right - l), Math.max(0, b - t))
}

// On its own a drawing has no style sheet: its colours and widths go along.
const DRAWN = ['fill', 'fill-opacity', 'stroke', 'stroke-width', 'stroke-opacity', 'stroke-dasharray', 'stroke-dashoffset', 'stroke-linecap', 'stroke-linejoin', 'opacity', 'font-size', 'font-family', 'text-anchor']
function svgOf (el: SVGSVGElement): string {
  const copy = el.cloneNode(true) as SVGSVGElement
  const from = [el, ...el.querySelectorAll('*')]
  const to = [copy, ...copy.querySelectorAll('*')]
  from.forEach((f, i) => {
    const s = getComputedStyle(f)
    to[i].removeAttribute('class')
    to[i].setAttribute('style', DRAWN.map(p => `${p}:${s.getPropertyValue(p)}`).join(';'))
  })
  const r = el.getBoundingClientRect()
  copy.setAttribute('xmlns', 'http://www.w3.org/2000/svg')
  copy.setAttribute('width', String(r.width))
  copy.setAttribute('height', String(r.height))
  return copy.outerHTML
}
