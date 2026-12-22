// The picker's Add box: what a typed query lists. Names first (every word in
// the name or its group), then options whose effect has the words, each with
// the line that matched (Guy, 22 Dec 2026: "if i write attack speed give me
// all the notables that have that ... with name match at the top"). Effect
// text matches as Ctrl+Space's passive and unique mod search does (mod-words.ts):
// each word starts a word of one line, in any order.
import { modQueryWords, normText, startsWords, wordsOf } from '@/web/woke/search/mod-words'
import type { PickOption } from './options'

export interface PickMatch { option: PickOption, line?: string }

export function matchOptions (options: readonly PickOption[], query: string): PickMatch[] {
  // A query of only symbols ("%") matches names as typed.
  const words = wordsOf(normText(query)).length ? wordsOf(normText(query)) : query.toLowerCase().split(/\s+/).filter(Boolean)
  const byName: PickMatch[] = []
  const byLine: PickMatch[] = []
  const modWords = modQueryWords(query)
  for (const option of options) {
    const name = `${normText(option.label)} ${option.label.toLowerCase()}`
    const group = option.group ? `${normText(option.group)} ${option.group.toLowerCase()}` : ''
    if (words.every(w => name.includes(w) || group.includes(w))) {
      byName.push({ option })
      continue
    }
    if (!modWords.length || !option.lines) continue
    const line = option.lines.find(l => startsWords(wordsOf(normText(l)), modWords))
    if (line) byLine.push({ option, line })
  }
  return [...byName, ...byLine]
}
