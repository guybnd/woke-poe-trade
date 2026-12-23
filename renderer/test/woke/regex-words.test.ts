// Ctrl+Space's "regex ..." answers (lookups/regex-words.ts), each string run against real item lines.
import { describe, expect, it } from 'vitest'
import { atLeast, readRegexWords, regexWordsLookup } from '@/web/woke/search/lookups/regex-words'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }
// The game's search: case-insensitive, quotes group words.
const hits = (text: string, line: string) => new RegExp(text.replace(/^"|"$/g, ''), 'i').test(line)

describe('atLeast', () => {
  it('matches every number from n up, and none below', () => {
    for (const n of [0, 1, 5, 10, 25, 30, 59, 90, 99, 100, 105, 150, 250]) {
      const re = new RegExp(`^${atLeast(n)}$`)
      for (let k = 0; k < 400; k++) expect(re.test(String(k)), `${n}: ${k}`).toBe(k >= n)
    }
  })
})

describe('regex words', () => {
  it('PoE 1 "regex movement speed 25" finds 25% and 30% boots, not 20%', () => {
    const a = readRegexWords('movement speed 25', 'poe1')!
    expect(hits(a.text, '30% increased Movement Speed')).toBe(true)
    expect(hits(a.text, '25% increased Movement Speed')).toBe(true)
    expect(hits(a.text, '20% increased Movement Speed')).toBe(false)
  })
  it('PoE 2 "regex 70 life", "spirit", "crit 20" in its own wording, no "+"', () => {
    expect(hits(readRegexWords('70 life', 'poe2')!.text, '+85 to maximum Life')).toBe(true)
    expect(hits(readRegexWords('70 life', 'poe2')!.text, '+65 to maximum Life')).toBe(false)
    expect(hits(readRegexWords('spirit', 'poe2')!.text, '+30 to Spirit')).toBe(true)
    expect(hits(readRegexWords('crit 20', 'poe2')!.text, '24% increased Critical Hit Chance')).toBe(true)
    for (const w of ['70 life', 'spirit', 'ms 25', 'ilvl 82']) expect(readRegexWords(w, 'poe2')!.text).not.toContain('+')
    expect(readRegexWords('spirit', 'poe1')).toBeNull()
  })
  it('the card copies on Enter and stays under the game\'s 50 characters', () => {
    const [card] = regexWordsLookup('poe1')('regex fire res 40', ctx)
    expect(card.name).toBe('Regex: fire resistance 40+')
    const copy = card.actions[0] as { copy: string }
    expect(copy.copy.length).toBeLessThanOrEqual(50)
    expect(hits(copy.copy, '+45% to Fire Resistance')).toBe(true)
    expect(regexWordsLookup('poe1')('regex zorp', ctx)).toEqual([])
    expect(regexWordsLookup('poe1')('fire res 40', ctx)).toEqual([])
  })
})

describe('a number typed with a plus', () => {
  it.each(['poe1', 'poe2'] as const)('%s: "life 70+" and "25%%+ ms" read as "life 70" and "25%% ms"', game => {
    expect(readRegexWords('life 70+', game)).toEqual(readRegexWords('life 70', game))
    expect(readRegexWords('life 70+', game)?.min).toBe(70)
    expect(readRegexWords('25%+ ms', game)?.min).toBe(25)
  })
})
