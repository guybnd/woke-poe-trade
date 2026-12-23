// Which of Craft's sections are folded, by key (the keys: focus.ts); kept while the app runs.
import { reactive } from 'vue'

export const shut = reactive<Record<string, boolean>>({})
// The extra sources (essences, bones, rune pools, Bloodforged, the runes under the two boxes) start folded.
const foldedFirst = (k: string) => /^(?:x\||b\||p\||sockbox$|log$|r\|craftonly$)/.test(k)
export const isShut = (k: string) => shut[k] ?? foldedFirst(k)
export function flip (k: string) { shut[k] = !isShut(k) }
