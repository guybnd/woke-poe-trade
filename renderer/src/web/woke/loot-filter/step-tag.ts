// A step's drop look as a small label on the Prices tab (Guy's pick label=A,
// 2026-12-15, WOKEPOET-1002): the step's own background, border and text at
// full strength. Where the filter draws pale text on a pale box (Big, Tink),
// the text takes the border's colour, or black or white, so it reads.
import type { Colour } from './edits'
import { DEFAULT_BG, DEFAULT_TEXT } from './edits'

const solid = (c: Colour): Colour => [c[0], c[1], c[2], 255]
const css = (c: Colour) => `rgb(${c[0]}, ${c[1]}, ${c[2]})`
function lum (c: Colour): number {
  const f = (v: number) => { const s = v / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4 }
  return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
// WCAG contrast of two colours, 1 to 21.
export function contrast (a: Colour, b: Colour): number {
  const x = lum(a); const y = lum(b)
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)
}
// 13px small caps in a box: 3 is enough for a word this short.
export const TAG_CONTRAST = 3

export function readableTag (look: { text?: Colour, background?: Colour, border?: Colour | null }): { color: string, background: string, borderColor: string } {
  const bg = solid(look.background ?? DEFAULT_BG)
  let text = solid(look.text ?? DEFAULT_TEXT)
  const border = look.border ? solid(look.border) : null
  if (contrast(text, bg) < TAG_CONTRAST) {
    if (border && contrast(border, bg) >= TAG_CONTRAST) text = border
    else text = lum(bg) > 0.18 ? [20, 14, 8, 255] : [255, 255, 255, 255]
  }
  return { color: css(text), background: css(bg), borderColor: border ? css(border) : 'transparent' }
}
