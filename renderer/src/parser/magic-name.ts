import { ITEM_BY_TRANSLATED } from '@/assets/data'

// A magic item's one name line is its base with a prefix before it and a suffix
// after ("Seething Divine Life Flask of Staunching"). The base is the longest
// run of words that names one.
export function magicBasetype (name: string): string | undefined {
  // Chinese and Japanese names have no spaces: any run of characters.
  const gap = name.includes(' ') ? ' ' : ''
  const words = name.split(gap)

  const runs: string[] = []
  for (let from = 0; from < words.length; from += 1) {
    for (let to = from + 1; to <= words.length; to += 1) runs.push(words.slice(from, to).join(gap))
  }
  return runs
    .sort((a, b) => b.length - a.length)
    .find(run => ITEM_BY_TRANSLATED('ITEM', run)?.[0]?.craftable)
}
