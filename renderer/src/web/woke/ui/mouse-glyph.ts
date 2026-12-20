// A small mouse with its wheel lit, for "Wheel" key chips (Guy's tips
// review: the wheel peek should show the middle mouse). Plain SVG markup so
// the DOM-built wheel peek can use it too; it is our own constant, never data.
export const WHEEL_GLYPH = '<svg class="w-mouse-glyph" viewBox="0 0 10 14" width="9" height="12" aria-hidden="true" focusable="false">' +
  '<rect x="0.75" y="0.75" width="8.5" height="12.5" rx="4.25" fill="none" stroke="currentColor" stroke-width="1.2" opacity="0.75"/>' +
  '<rect x="4" y="2.6" width="2" height="3.6" rx="1" fill="var(--w-accent, currentColor)"/>' +
  '</svg>'

export const isWheelKey = (k: string): boolean => /^wheel$/i.test(k.trim())

// What a mouse gesture does, shown as a glyph and a word in the hover card
// (title-tip.ts, `data-tip-acts`): visual cues instead of "Click: open"
// sentences (shell polish pick 3).
export type MouseAct = 'click' | 'right' | 'wheel' | 'dbl' | 'drag'

const MOUSE = (lit: string) => '<svg class="w-mouse-glyph" viewBox="0 0 10 14" width="9" height="12" aria-hidden="true" focusable="false">' +
  '<rect x="0.75" y="0.75" width="8.5" height="12.5" rx="4.25" fill="none" stroke="currentColor" stroke-width="1.2" opacity="0.75"/>' +
  lit + '</svg>'
const LEFT = '<path d="M5 0.75V6.2H0.75V5A4.25 4.25 0 0 1 5 0.75z" fill="var(--w-accent, currentColor)"/>'
const RIGHT = '<path d="M5 0.75V6.2H9.25V5A4.25 4.25 0 0 0 5 0.75z" fill="var(--w-accent, currentColor)"/>'

export const MOUSE_GLYPHS: Record<MouseAct, string> = {
  click: MOUSE(LEFT),
  right: MOUSE(RIGHT),
  wheel: WHEEL_GLYPH,
  // The left button twice.
  dbl: MOUSE(LEFT) + MOUSE(LEFT),
  drag: '<svg class="w-mouse-glyph" viewBox="0 0 14 14" width="12" height="12" aria-hidden="true" focusable="false">' +
    '<path d="M7 1v12M1 7h12M7 1 5 3M7 1l2 2M7 13l-2-2M7 13l2-2M1 7l2-2M1 7l2 2M13 7l-2-2M13 7l-2 2" fill="none" stroke="var(--w-accent, currentColor)" stroke-width="1.3"/>' +
    '</svg>'
}

// "click:Open|right:Menu|wheel:Next number" → the gestures in order. A
// gesture with no word shows its glyph alone; unknown ones are dropped.
export function tipActs (spec: string | null | undefined): Array<{ act: MouseAct, label: string }> {
  const out: Array<{ act: MouseAct, label: string }> = []
  for (const part of (spec ?? '').split('|')) {
    const i = part.indexOf(':')
    const act = (i < 0 ? part : part.slice(0, i)).trim() as MouseAct
    if (!Object.prototype.hasOwnProperty.call(MOUSE_GLYPHS, act)) continue
    out.push({ act, label: i < 0 ? '' : part.slice(i + 1).trim() })
  }
  return out
}
