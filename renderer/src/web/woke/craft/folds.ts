// Which of Craft's sections are folded, by key (the keys: focus.ts); kept while the app runs.
import { reactive } from 'vue'

export const shut = reactive<Record<string, boolean>>({})
// The extra sources (essences, bones, rune pools, Bloodforged, enchantments) start folded.
const foldedFirst = (k: string) => /^(?:x\||b\||p\||imp\|ench$|log$|r\|craftonly$)/.test(k)
export const isShut = (k: string) => shut[k] ?? foldedFirst(k)
export function flip (k: string) { shut[k] = !isShut(k) }
