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
  // A picture as a ground, in CSS's own words: how big, where, and repeated how.
  | { k: 'back', r: Rect, src: string, size: string, at: string, rep: string }
  // A picture stretched between its two ends: `slice` of it is an end, drawn `end` wide.
  | { k: 'plate', r: Rect, src: string, slice: number, end: number }
  // A ground that fades from colour to colour, left to right or down.
  | { k: 'fade', r: Rect, stops: Array<[number, string]>, down?: true, round?: number }
  // A box to type in: `u` names it, `on` has the keyboard.
  | { k: 'field', r: Rect, u: number, n: number, v: string, ph?: string, s: number, c: string, num?: true, right?: true, on?: true }
  // The mouse on it: `n` goes back with a click. `over`: also when the mouse
  // comes and goes (an item's tooltip, a row's buttons). `still`: nothing to click.
  | { k: 'hit', r: Rect, n: number, tip?: string, acts?: string, keys?: string, off?: true, over?: true, still?: true, move?: true }
  // The wheel here is the icon's own, while the card has nothing to scroll.
  | { k: 'wheel', r: Rect }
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
  // The space before or after it is part of its place, not of its words.
  range.setStart(node, text.length - text.trimStart().length)
  range.setEnd(node, text.trimEnd().length)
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

/** An element's own number, for as long as the page keeps it. */
const numbers = new WeakMap<Node, number>()
let last = 0
export function numberOf (el: Node): number {
  let n = numbers.get(el)
  if (n == null) numbers.set(el, n = ++last)
  return n
}
export const isTextBox = (el: Element): el is HTMLInputElement => el instanceof HTMLInputElement && ['text', 'number', 'search', ''].includes(el.type)

const CLICKS = 'button, a[href], [role="button"], [role="switch"], [role="checkbox"], [role="menuitem"], input[type="checkbox"], label, summary'

// ---- grounds ----

/** Split at the commas that aren't inside brackets. */
export function layersOf (css: string): string[] {
  const out: string[] = []
  let depth = 0
  let from = 0
  for (let i = 0; i < css.length; i++) {
    if (css[i] === '(') depth++
    else if (css[i] === ')') depth--
    else if (css[i] === ',' && !depth) { out.push(css.slice(from, i).trim()); from = i + 1 }
  }
  return [...out, css.slice(from).trim()]
}

/** A straight fade's colours with their places (0 to 1), left to right or down. */
export function fadeOf (css: string, opacity = 1): { stops: Array<[number, string]>, down: boolean } | null {
  const inner = /^linear-gradient\((.*)\)$/s.exec(css)?.[1]
  if (inner == null) return null
  const args = layersOf(inner)
  const way = /^(-?[\d.]+)deg$/.exec(args[0])?.[1] ?? { 'to top': 0, 'to right': 90, 'to bottom': 180, 'to left': 270 }[args[0]]
  if (way != null) args.shift()
  // Slanted ones go the nearer way.
  const turn = ((Math.round(Number(way ?? 180) / 90) % 4) + 4) % 4
  const stops = args.map(a => {
    const m = /^(.*?)(?:\s+([\d.]+)%)?$/.exec(a)!
    return { at: m[2] == null ? null : Number(m[2]) / 100, c: hexOf(m[1], opacity), css: m[1] }
  })
  if (stops.length < 2 || stops.every(s => s.c == null)) return null
  stops[0].at ??= 0
  stops[stops.length - 1].at ??= 1
  stops.forEach((s, i) => {
    if (s.at != null) return
    const next = stops.findIndex((n, j) => j > i && n.at != null)
    s.at = stops[i - 1].at! + (stops[next].at! - stops[i - 1].at!) / (next - i + 1)
  })
  // Fading out keeps the colour it fades from.
  const out = stops.map((s, i): [number, string] => [round3(s.at!), s.c ?? (stops[i + 1]?.c ?? stops[i - 1]?.c ?? stops.find(o => o.c)!.c!).slice(0, 7) + '00'])
  if (turn === 0 || turn === 3) return { stops: out.map(([at, c]): [number, string] => [round3(1 - at), c]).reverse(), down: turn === 0 }
  return { stops: out, down: turn === 2 }
}
/** Upright stripes from a sharp repeating gradient, as a drawing. */
export function stripesOf (css: string, w: number, h: number, opacity = 1): string | null {
  const args = layersOf(/^repeating-linear-gradient\(90deg, (.*)\)$/s.exec(css)?.[1] ?? '')
  const stops = args.map(a => { const m = /^(.*\)) ([\d.]+)px$/.exec(a); return m && { c: hexOf(m[1], opacity), at: Number(m[2]) } })
  const period = stops[stops.length - 1]?.at
  if (!period || stops.length % 2 || !(w > 0 && h > 0)) return null
  let out = ''
  for (let i = 0; i < stops.length; i += 2) {
    const [a, b] = [stops[i], stops[i + 1]]
    if (!a || !b || a.c !== b.c) return null
    if (!a.c) continue
    let d = ''
    for (let x = a.at; x < w; x += period) d += `M${round(x)} 0H${round(Math.min(w, x + b.at - a.at))}V${round(h)}H${round(x)}Z`
    out += `<path d="${d}" fill="${a.c.slice(0, 7)}" fill-opacity="${round3(parseInt(a.c.slice(7), 16) / 255)}"/>`
  }
  return out && `<svg xmlns="http://www.w3.org/2000/svg" width="${round(w)}" height="${round(h)}">${out}</svg>`
}
/** The lines a box-shadow draws just inside its box: colour, then top, right, bottom, left. */
export function insetsOf (css: string, opacity = 1): Array<[string, number, number, number, number]> {
  return layersOf(css).reverse().flatMap((l): Array<[string, number, number, number, number]> => {
    const m = /^(.*\)) (-?[\d.]+)px (-?[\d.]+)px 0px ([\d.]+)px inset$/.exec(l)
    const c = m && hexOf(m[1], opacity)
    if (!c) return []
    const [x, y, all] = m.slice(2).map(Number)
    const sides = [y + all, all - x, all - y, x + all].map(v => Math.max(0, v))
    return sides.some(v => v > 0) ? [[c, sides[0], sides[1], sides[2], sides[3]]] : []
  })
}
/** The game's bars and buttons: a border picture with two ends and a stretched middle. */
export function plateOf (source: string, slice: string, width: string): { src: string, slice: number, end: number } | null {
  const src = /^url\("?([^")]+)"?\)$/.exec(source)?.[1]
  const cut = /^0 ([\d.]+)(?: 0(?: [\d.]+)?)? fill$/.exec(slice)?.[1]
  const end = /^0(?:px)? ([\d.]+)px/.exec(width)?.[1]
  if (!src || !cut || !end) return null
  const path = src.replace(/^https?:\/\/[^/]+/, '')
  return path.startsWith('/images/') ? { src: path, slice: Number(cut), end: Number(end) } : null
}
const round3 = (v: number) => Math.round(v * 1000) / 1000
/** A part of `whole`, in CSS's percent or pixels; `none` for "auto". */
const part = (css: string | undefined, whole: number, none: number) => css == null || css === 'auto' ? none : css.endsWith('%') ? parseFloat(css) / 100 * whole : parseFloat(css)

// ---- what only shows under the mouse ----

/** The page's `:hover` looks, for what the app says the mouse is on. */
export const HOVER = 'data-app-hover'
const known = new WeakSet<CSSStyleSheet>()
let reveals: string[] = []
let twins: HTMLStyleElement | null = null
export function hoverLooks () {
  const more: string[] = []
  const read = (rules: CSSRuleList) => {
    for (const rule of rules) {
      if (rule instanceof CSSMediaRule) { if (matchMedia(rule.conditionText).matches) read(rule.cssRules); continue }
      if (!(rule instanceof CSSStyleRule) || !rule.selectorText.includes(':hover')) continue
      const own = layersOf(rule.selectorText).filter(s => s.includes(':hover') && !/:not\([^)]*:hover/.test(s))
      if (!own.length) continue
      more.push(`${own.map(s => s.replaceAll(':hover', `[${HOVER}]`)).join(', ')} { ${rule.style.cssText} }`)
      // Something inside it comes up: the app has to say when the mouse is on it.
      if (['visibility', 'opacity', 'display', 'padding-right'].some(p => rule.style.getPropertyValue(p))) {
        reveals.push(...own.map(s => /^(.*?):hover[^ >+~]*[ >+~]+\S/.exec(s)?.[1]).filter(s => s != null).map(s => s.trim() === '' || /[ >+~]$/.test(s) ? `${s}*` : s))
      }
    }
  }
  for (const sheet of document.styleSheets) {
    if (known.has(sheet) || sheet.ownerNode === twins) continue
    known.add(sheet)
    try { read(sheet.cssRules) } catch { /* another site's */ }
  }
  if (!more.length) return
  reveals = [...new Set(reveals)]
  twins ??= document.head.appendChild(document.createElement('style'))
  twins.append(more.join('\n'))
}
/** What of the mouse Vue's handlers on it wait for: a chart follows it, a bar says what is under it.
 *  Vue keeps them under a symbol of its own (runtime-dom's events.ts). */
export function hearsMouse (el: Element): { over: boolean, move: boolean } {
  const key = Object.getOwnPropertySymbols(el).find(s => s.description === '_vei')
  const on = (key && (el as unknown as Record<symbol, Record<string, unknown>>)[key]) || {}
  const hears = (...names: string[]) => names.some(n => on[n] != null)
  const move = hears('onMousemove')
  return { over: move || hears('onMouseenter', 'onMouseover'), move }
}
const TIPPED = '[data-item-tip], [data-mod-tip]'
// These open something only in a tooltip held with Alt.
const WORDS = '[data-tip-pinned] [data-keyword]'

export function pictureOf (root: HTMLElement): { picture: CardPicture, hits: Map<number, HTMLElement> } {
  const at = root.getBoundingClientRect()
  const parts: CardPart[] = []
  const hits = new Map<number, HTMLElement>()
  const revealing = reveals.join(', ')
  const place = (r: { left: number, top: number, width: number, height: number }): Rect => [round(r.left - at.left), round(r.top - at.top), round(r.width), round(r.height)]
  let rich = false

  // CSS zoom is in the places already, and not in the sizes of letters.
  const zoom = (root as HTMLElement & { currentCSSZoom?: number }).currentCSSZoom ?? 1

  function text (node: Text, style: CSSStyleDeclaration, opacity: number, clip: DOMRect | null, line: string) {
    if (!node.data.trim()) return
    const c = hexOf(style.color, opacity)
    if (!c) return
    for (const l of linesOf(node)) {
      if (!l.t.trim()) continue
      const upper = style.textTransform === 'uppercase'
      const cut = clip != null && l.r.right > clip.right + 0.5
      if (clip && (l.r.left >= clip.right || l.r.top >= clip.bottom - 1 || l.r.bottom <= clip.top + 1)) continue
      const width = cut ? clip!.right - l.r.left : l.r.width
      parts.push({
        k: 'text',
        r: place({ left: l.r.left, top: l.r.top, width, height: l.r.height }),
        t: (upper ? l.t.toUpperCase() : l.t).trim(),
        f: fontOf(style.fontFamily),
        s: round(parseFloat(style.fontSize) * zoom),
        c,
        ...(Number(style.fontWeight) >= 600 && { b: true as const }),
        ...(cut && { cut: true as const }),
        ...(line.includes('underline') && { under: true as const }),
        ...(line.includes('line-through') && { through: true as const })
      })
      // Cut short: the whole of it on hover, as title-tip.ts does.
      const el = node.parentElement!
      if (cut && !el.closest(`${TIPPED}, [title]`)) hit(el, { left: l.r.left, top: l.r.top, width, height: l.r.height }, node, node.data.trim())
    }
  }

  // What lies over the rest (a chart's own card): drawn after it, the highest last.
  let over: Array<{ z: number, draw: () => void }> = []
  function layer (draw: () => void) {
    const outer = over
    over = []
    draw()
    const mine = over.sort((a, b) => a.z - b.z)
    over = outer
    for (const o of mine) layer(o.draw)
  }

  function walk (el: Element, opacity: number, clip: DOMRect | null, lines: string, top = false) {
    const style = getComputedStyle(el)
    if (!top && style.position !== 'static' && Number(style.zIndex) > 0) {
      over.push({ z: Number(style.zIndex), draw: () => { walk(el, opacity, clip, lines, true) } })
      return
    }
    if (style.display === 'none' || style.visibility === 'hidden') return
    opacity *= Number(style.opacity)
    if (opacity < 0.01) return
    // A line through or under an element goes through what flows in it too.
    if (style.display.startsWith('inline-') || ['absolute', 'fixed'].includes(style.position)) lines = ''
    lines += style.textDecorationLine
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
          n: numberOf(el),
          v: el.value,
          s: round(parseFloat(style.fontSize) * zoom),
          c: hexOf(style.color, opacity) ?? '#ffffffff',
          ...(el.placeholder && { ph: el.placeholder }),
          ...(el.type === 'number' && { num: true as const }),
          ...(['right', 'end'].includes(style.textAlign) && { right: true as const }),
          ...(document.activeElement === el && { on: true as const })
        })
        hits.set(numberOf(el), el)
        return
      }
      if (el.matches('input:not([type="checkbox"]):not([type="hidden"]), select, textarea')) rich = true
      ground(style, r, opacity)
      edges(style, r, opacity)
      const clicks = el.matches(CLICKS) || (style.cursor === 'pointer' && getComputedStyle(el.parentElement!).cursor !== 'pointer')
      if (el.hasAttribute('data-native-wheel')) parts.push({ k: 'wheel', r: place(r) })
      const word = el.matches(WORDS)
      const title = el.getAttribute('title')?.trim() || el.getAttribute('data-title')
      if (clicks || title || word || hearsMouse(el).over || el.matches(TIPPED) || (revealing && el.matches(revealing))) hit(el as HTMLElement, r, el, title || (clicks && !hearsMouse(el).over ? el.getAttribute('aria-label') : null))
      for (const which of ['::before', '::after']) sign(el, which, r, opacity, style)
    }
    const inner = style.overflowX !== 'visible' || style.overflowY !== 'visible' ? within(r, clip) : clip
    for (const child of el.childNodes) {
      if (child instanceof Text) { if (seen) text(child, style, opacity, inner, lines) } else if (child instanceof Element) walk(child, opacity, inner, lines)
    }
  }
  function box (style: CSSStyleDeclaration, r: DOMRect, opacity: number) {
    const bg = hexOf(style.backgroundColor, opacity)
    const w = [style.borderTopWidth, style.borderRightWidth, style.borderBottomWidth, style.borderLeftWidth].map(parseFloat)
    const colours = [style.borderTopColor, style.borderRightColor, style.borderBottomColor, style.borderLeftColor]
    const on = w.findIndex(v => v > 0)
    const line = on >= 0 ? hexOf(colours[on], opacity) : null
    if (!bg && !line) return
    // Stood on its corner.
    if (bg && /^matrix\(0\.7071\d*, 0\.7071/.test(style.transform)) {
      const [w, h] = [round(r.width), round(r.height)]
      parts.push({ k: 'svg', r: place(r), src: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><path d="M${w / 2} 0L${w} ${h / 2}L${w / 2} ${h}L0 ${h / 2}Z" fill="${bg.slice(0, 7)}" fill-opacity="${round(parseInt(bg.slice(7), 16) / 255)}"/></svg>` })
      return
    }
    const radius = Math.min(parseFloat(style.borderTopLeftRadius) || 0, r.height / 2)
    parts.push({ k: 'box', r: place(r), ...(bg && { bg }), ...(line && { line: [line, w[0], w[1], w[2], w[3]] as [string, number, number, number, number] }), ...(radius > 0 && { round: round(radius) }) })
  }
  function hit (el: HTMLElement, r: { left: number, top: number, width: number, height: number }, own: Node, words: string | null | undefined) {
    const n = numberOf(own)
    const tipped = el.closest(TIPPED) != null
    const mouse = hearsMouse(el)
    parts.push({
      k: 'hit',
      r: place(r),
      n,
      // Never over the item's own tooltip.
      ...(words && !tipped && { tip: words }),
      ...(words && !tipped && el.dataset.tipActs && { acts: el.dataset.tipActs }),
      ...(words && !tipped && el.dataset.tipKeys && { keys: el.dataset.tipKeys }),
      ...((el as HTMLButtonElement).disabled === true && { off: true as const }),
      ...((tipped || mouse.over || el.matches(WORDS) || (revealing && el.closest(revealing))) && { over: true as const }),
      ...(mouse.move && { move: true as const }),
      ...(!el.closest(CLICKS) && getComputedStyle(el).cursor !== 'pointer' && { still: true as const })
    })
    hits.set(n, el)
  }
  // Sharp lines inside an edge, as a picked row has them; glows are left out.
  function edges (style: CSSStyleDeclaration, r: DOMRect, opacity: number) {
    if (style.boxShadow !== 'none') for (const e of insetsOf(style.boxShadow, opacity)) parts.push({ k: 'box', r: place(r), line: e })
  }
  // The first layer is the top one.
  function ground (style: CSSStyleDeclaration, r: DOMRect, opacity: number) {
    const plate = plateOf(style.borderImageSource, style.borderImageSlice, style.borderImageWidth)
    if (plate) parts.push({ k: 'plate', r: place(r), src: plate.src, slice: plate.slice, end: round(plate.end * zoom) })
    if (style.backgroundImage === 'none') return
    const [images, sizes, spots, reps] = [style.backgroundImage, style.backgroundSize, style.backgroundPosition, style.backgroundRepeat].map(layersOf)
    for (let i = images.length - 1; i >= 0; i--) {
      const [size, at, rep] = [sizes, spots, reps].map(l => l[i % l.length])
      const url = /^url\("?([^")]+)"?\)$/.exec(images[i])?.[1]
      if (url) {
        if (url.startsWith('/images/') && !['contain', 'cover'].includes(size)) parts.push({ k: 'back', r: place(r), src: url, size, at, rep })
        else parts.push({ k: 'img', r: place(r), src: url, ...(opacity < 0.99 && { o: round(opacity) }) })
        continue
      }
      const stripes = stripesOf(images[i], r.width, r.height, opacity)
      if (stripes) { parts.push({ k: 'svg', r: place(r), src: stripes }); continue }
      const fade = fadeOf(images[i], opacity)
      if (!fade) continue
      const [w, h] = size.split(' ')
      const [x, y] = at.split(' ')
      const [width, height] = [part(w, r.width, r.width), part(h, r.height, r.height)]
      const radius = Math.min(parseFloat(style.borderTopLeftRadius) || 0, r.height / 2)
      parts.push({
        k: 'fade',
        r: place({ left: r.left + part(x, r.width - width, 0), top: r.top + part(y, r.height - height, 0), width, height }),
        stops: fade.stops,
        ...(fade.down && { down: true as const }),
        ...(radius > 0 && { round: round(radius) })
      })
    }
  }
  // Font Awesome draws its signs with ::before, and so do a few marks of ours.
  function sign (el: Element, which: string, r: DOMRect, opacity: number, own: CSSStyleDeclaration) {
    const s = getComputedStyle(el, which)
    if (s.content === 'none' || s.content === 'normal' || s.display === 'none') return
    const t = /^"([\s\S]*)"$/.exec(s.content)?.[1]
    if (t === '') {
      // Only a box, placed in its element: a line, a bar.
      if (s.position !== 'absolute' || own.position === 'static' || s.transform !== 'none') return
      const [x, y, w, h] = [s.left, s.top, s.width, s.height].map(v => parseFloat(v) * zoom)
      if (![x, y, w, h].every(Number.isFinite) || !w || !h) return
      const b = new DOMRect(r.left + parseFloat(own.borderLeftWidth) * zoom + x, r.top + parseFloat(own.borderTopWidth) * zoom + y, w, h)
      const see = opacity * (Number(s.opacity) || 0)
      box(s, b, see)
      ground(s, b, see)
      return
    }
    const c = hexOf(s.color, opacity * (Number(s.opacity) || 0))
    if (!t || !c) return
    if (/Font Awesome/i.test(s.fontFamily)) { parts.push({ k: 'sign', r: place(r), t, s: round(parseFloat(s.fontSize) * zoom), c }) }
  }
  layer(() => { walk(root, 1, null, '', true) })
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
