// The keyword tooltips open over a pinned tooltip (KeywordTips.vue): hovering
// an underlined word shows its keyword's tooltip while the pointer stays on the
// word or the tooltip, while Alt is held. Alt+click on it (or its word) keeps
// it (held): it stays, where it was, after Alt is let go and the tooltip it came
// from closes, until its X. Only a held one's own underlined words open the next. Level 0 is a keyword of
// the pinned tooltip.
import { shallowRef } from 'vue'

export interface OpenKeyword {
  id: string
  // The underlined word that opened it, to place it beside and to keep it
  // open while the pointer is on it.
  from: HTMLElement
  // Alt+clicked: it stays when the pointer leaves, and its own words open the next keyword.
  held?: boolean
  // Where a held one was drawn (px, and the zoom it was drawn at): it stays
  // there once the word it came from is gone.
  pos?: { left: number, top: number, zoom: number }
}

export const keywordStack = shallowRef<OpenKeyword[]>([])

/** The word `from`, in the tooltip at `level` (0: the pinned one), opens keyword `id`. */
export function openKeyword (level: number, id: string, from: HTMLElement) {
  const now = keywordStack.value
  if (now[level]?.id === id && now[level].from === from) {
    if (now.length > level + 1) keywordStack.value = now.slice(0, level + 1)
    return
  }
  keywordStack.value = [...now.slice(0, level), { id, from }]
}

/** Alt+click on the keyword tooltip at `level` (or its word): it stays open. */
export function holdKeyword (level: number) {
  const now = keywordStack.value
  const k = now[level]
  if (!k || k.held) return
  keywordStack.value = [...now.slice(0, level), { ...k, held: true }, ...now.slice(level + 1)]
}

/** Whether the keyword tooltip at `level` is kept, so its words are live. */
export function keywordHeld (level: number): boolean {
  return !!keywordStack.value[level]?.held
}

/** How many from the bottom are held: those stay when the rest close. */
export function heldCount (): number {
  const n = keywordStack.value.findIndex(k => !k.held)
  return n < 0 ? keywordStack.value.length : n
}

/** Closes all but the held ones at the bottom. */
export function closeUnheld () { closeKeywords(heldCount()) }

/** Remembers where the held one at `level` is drawn. */
export function placeHeld (level: number, pos: { left: number, top: number, zoom: number }) {
  const now = keywordStack.value
  if (!now[level]?.held || now[level].pos) return
  keywordStack.value = [...now.slice(0, level), { ...now[level], pos }, ...now.slice(level + 1)]
}

export function closeKeywords (from = 0) {
  if (keywordStack.value.length > from) keywordStack.value = keywordStack.value.slice(0, from)
}
