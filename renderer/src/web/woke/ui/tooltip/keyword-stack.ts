// The keyword tooltips open over a pinned tooltip (KeywordTips.vue): hovering
// an underlined word opens its keyword's, and a keyword's own underlined words
// open the next, as in the game. Level 0 is a keyword of the pinned tooltip.
import { shallowRef } from 'vue'

export interface OpenKeyword {
  id: string
  // The underlined word that opened it, to place it beside and to keep it
  // open while the pointer is on it.
  from: HTMLElement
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

export function closeKeywords (from = 0) {
  if (keywordStack.value.length > from) keywordStack.value = keywordStack.value.slice(0, from)
}
