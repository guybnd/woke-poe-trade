// "regex movement speed 25" in Ctrl+Space (Guy's picks, 17 Dec): a stash or
// vendor search string for a stat, at or above a number, ready to copy (the
// game's search box takes up to 50 characters). PoE 1 and PoE 2, each in its
// own words; PoE 2's strings carry no "+" (the Regex library's starters'
// rule). Plain functions, so they test without the palette.
import type { Lookup } from './types'

export type RegexGame = 'poe1' | 'poe2'

interface RegexStat {
  label: string
  words: string[]
  // The line's text after the number, lower case and as short as stays unique.
  after: string | Record<RegexGame, string>
  // `pct`: the number has a "%" after it.
  pct?: boolean
  // No number: the text alone ("level of all").
  bare?: true
  game?: RegexGame
}

export const REGEX_STATS: RegexStat[] = [
  { label: 'Movement speed', words: ['movement speed', 'ms', 'move speed', 'movespeed'], after: ' increased mov', pct: true },
  { label: 'Maximum life', words: ['life', 'max life', 'maximum life'], after: ' to maximum life' },
  { label: 'Maximum mana', words: ['mana', 'max mana'], after: ' to maximum mana' },
  { label: 'Energy shield', words: ['es', 'energy shield'], after: ' to maximum energy' },
  { label: 'Fire resistance', words: ['fire res', 'fire resistance'], after: ' to fire res', pct: true },
  { label: 'Cold resistance', words: ['cold res', 'cold resistance'], after: ' to cold res', pct: true },
  { label: 'Lightning resistance', words: ['lightning res', 'light res', 'lightning resistance'], after: ' to lightning res', pct: true },
  { label: 'Chaos resistance', words: ['chaos res', 'chaos resistance'], after: ' to chaos res', pct: true },
  { label: 'All elemental resistances', words: ['all res', 'ele res', 'all resistances'], after: ' to all ele', pct: true },
  { label: 'Item rarity', words: ['rarity', 'item rarity', 'iir'], after: ' increased rarity', pct: true },
  { label: 'Attack speed', words: ['attack speed'], after: ' increased attack speed', pct: true },
  { label: 'Cast speed', words: ['cast speed'], after: ' increased cast speed', pct: true },
  { label: 'Critical chance', words: ['crit', 'crit chance'], after: { poe1: ' increased global crit', poe2: ' increased critical hit chance' }, pct: true },
  { label: 'Spirit', words: ['spirit'], after: ' to spirit', game: 'poe2' },
  { label: 'Item level', words: ['ilvl', 'item level'], after: '' },
  { label: 'Skill levels', words: ['skill levels', '+skills', 'level of all', 'skill level'], after: 'level of all', bare: true }
]

/** A pattern for a whole number at or above `n` (up to 999). */
export function atLeast (n: number): string {
  n = Math.max(0, Math.floor(n))
  if (n >= 100) {
    const s = String(n)
    if (n >= 999) return '999'
    const [a, b] = [Number(s[0]), Number(s[1])]
    const parts = [`${a}${b}[${s[2]}-9]`.replace(/\[9-9\]/, '9')]
    if (b < 9) parts.push(`${a}[${b + 1}-9]\\d`.replace(/\[9-9\]/, '9'))
    if (a < 9) parts.push(`[${a + 1}-9]\\d\\d`.replace(/\[9-9\]/, '9'))
    return `(${parts.join('|')})`
  }
  if (n >= 10) {
    const a = Math.floor(n / 10)
    const b = n % 10
    const parts = b === 0 ? [`[${a}-9]\\d`] : [`${a}[${b}-9]`, ...a < 9 ? [`[${a + 1}-9]\\d`] : []]
    return `(${[...parts.map(p => p.replace(/\[9-9\]/, '9')), '\\d{3}'].join('|')})`
  }
  // One digit: any bigger number has more digits, so [n-9] or two or more.
  return n === 0 ? '\\d+' : `([${n}-9]|\\d\\d+)`
}

export interface RegexAnswer { label: string, text: string, min: number | null }

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')

/** "movement speed 25", "25% ms", "spirit" -> the search string, or null. */
export function readRegexWords (words: string, game: RegexGame): RegexAnswer | null {
  const t = norm(words)
  const num = /(?:^| )(\d{1,3})%?\+?(?: |$)/.exec(t)
  const rest = (num ? t.replace(num[0], ' ') : t).trim().replace(/ ?(\+|or more|and up|min|at least)$/, '').trim()
  const stat = REGEX_STATS.find(s => (!s.game || s.game === game) && s.words.includes(rest))
  if (!stat) return null
  const after = typeof stat.after === 'string' ? stat.after : stat.after[game]
  const min = num ? Number(num[1]) : null
  let text: string
  if (stat.bare) text = after
  else if (stat.label === 'Item level') text = `m level: ${atLeast(min ?? 82)}`
  else text = min != null ? `${atLeast(min)}${stat.pct ? '%' : ''}${after}` : after.trim()
  return { label: stat.label, text: `"${text}"`, min: stat.label === 'Item level' ? min ?? 82 : min }
}

export const SEARCH_LIMIT = 50

export function regexWordsLookup (game: RegexGame): Lookup {
  return (query) => {
    const m = /^(?:regex|stash search|search string) (.+)$/.exec(norm(query))
    if (!m) return []
    const a = readRegexWords(m[1], game)
    if (!a) return []
    const long = a.text.length > SEARCH_LIMIT
    return [{
      id: `regex:${a.text}`,
      group: 'Answer',
      name: `Regex: ${a.label.toLowerCase()}${a.min != null ? ` ${a.min}+` : ''}`,
      sub: 'Enter copies',
      icon: 'fas fa-magnifying-glass',
      sections: [
        { rows: [{ label: a.text, value: `${a.text.length} characters` }] },
        { text: [long ? `Longer than the game's ${SEARCH_LIMIT}-character limit.` : 'Paste it into the stash or a vendor\'s search box (Ctrl+F).'] }
      ],
      actions: [{ label: 'Copy', copy: a.text }]
    }]
  }
}
