// The game's keywords (ui/tooltip/keywords.ts) from the real keyword files of
// both games (scripts/build-keywords.mjs), and the tooltip pin (tooltip.ts).
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it, beforeEach } from 'vitest'
import { keywordsFrom } from '@/web/woke/ui/tooltip/keywords'
import type { KeywordFile } from '@/web/woke/ui/tooltip/keywords'
import { keywordData, linksIn } from '../../scripts/build-keywords.mjs'

const read = (f: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', f), 'utf8')) as KeywordFile
const poe1 = keywordsFrom(read('tips/keywords.json'))
const poe2 = keywordsFrom(read('poe2/keywords.json'))
const linked = (k: typeof poe1, text: string) => k.split(text).filter(p => p.kw).map(p => `${p.text}>${p.kw}`)

describe('keywords: PoE 2', () => {
  // Earthshatter's lines, as the game's tooltip underlines them.
  it('underlines what the game links on a skill gem', () => {
    expect(linked(poe2, 'While Dual Wielding, 30% less attack speed and both weapons Hit separately')).toEqual(['Dual Wielding>DualWield', 'Hit>Hit'])
    expect(linked(poe2, '6% more Damage with Hits for each Earthen Pillar')).toEqual(['Hits>Hit', 'Earthen>Earthen'])
    expect(linked(poe2, 'Warcries performed near the Earthen pillar will cause it to shatter')).toEqual(['Warcries>Warcry', 'Earthen>Earthen'])
  })

  it('keeps the text whole, links and all', () => {
    const text = 'Adds 1 to 4 Physical Damage to Attacks; 25% increased Critical Hit Chance'
    expect(poe2.split(text).map(p => p.text).join('')).toBe(text)
  })

  it('prefers the longer phrase, and never a piece of a word', () => {
    expect(linked(poe2, '+20% to Critical Hit Chance')[0]).toMatch(/^Critical Hit Chance>/)
    expect(linked(poe2, 'Hit-based effects and Hitters')).toEqual([])
  })

  it('leaves words the game seldom links plain', () => {
    expect(linked(poe2, '+50 to maximum Life')).toEqual([])
    expect(linked(poe2, 'Item drops are Red')).toEqual([])
  })

  it('follows the game\'s own markup where the text kept it', () => {
    expect(poe2.split('Deals 8 to 12 [Fire] Damage to [Hit|Hits]')).toContainEqual({ text: 'Hits', kw: 'Hit' })
    // An unknown id shows its text, with no link.
    expect(poe2.split('[NotAKeyword|plain words]')).toEqual([{ text: 'plain words' }])
  })

  it('gives a keyword\'s term and definition, whose own links open more', () => {
    const hit = poe2.entry('Hit')
    expect(hit?.term).toMatch(/^Hit/)
    expect(hit?.definition.length).toBeGreaterThan(20)
    const fire = poe2.entry('Fire')!
    expect(poe2.split(fire.definition).some(p => p.kw)).toBe(true)
  })
})

describe('keywords: PoE 1', () => {
  it('underlines the few words PoE 1 links', () => {
    expect(linked(poe1, 'You have Onslaught while on Low Life')).toEqual(['Onslaught>Onslaught'])
    expect(linked(poe1, '25% chance to Blind Enemies on hit')).toEqual(['Blind>Blind'])
    expect(poe1.entry('Onslaught')?.definition).toMatch(/increased Attack, Cast, and Movement Speed/)
  })

  it('leaves ordinary PoE 1 mod lines alone', () => {
    expect(linked(poe1, '+92 to maximum Life')).toEqual([])
    expect(linked(poe1, 'Adds 10 to 20 Fire Damage to Attacks')).toEqual([])
  })
})

describe('build-keywords', () => {
  const rows = [
    { Id: 'Hit', Term: 'Hit', Definition: 'A [Hit] strikes. See [Crit|Critical Hits].' },
    { Id: 'Crit', Term: 'Critical Hit', Definition: 'More damage.' },
    { Id: 'Gain', Term: 'Gain', Definition: 'Get it.' },
    { Id: 'Unused', Term: 'Never linked', Definition: '' },
    { Id: 'Test', Term: 'Test', Definition: 'overwritten' }
  ]

  it('reads the game\'s links', () => {
    expect(linksIn('Deals [Fire] Damage on [Hit|Hits]')).toEqual([['Fire', 'Fire'], ['Hit', 'Hits']])
  })

  it('keeps phrases the game links, and the keywords they reach', () => {
    const texts = ['[Hit|Hits] deal damage', '[Hit|Hits] again', 'On [Hit]', 'Gain 5', 'Gain 6', 'Gain 7', 'Gain 8', '[Gain] once']
    const data = keywordData(rows, texts)
    expect(data.p).toContainEqual(['Hits', 'Hit'])
    // Linked once, written plain four times: left out.
    expect(data.p.find(p => p[0] === 'Gain')).toBeUndefined()
    // Crit comes in through Hit's definition.
    expect(Object.keys(data.k).sort()).toEqual(['Crit', 'Hit'])
  })
})

describe('tooltip pin', () => {
  let t: typeof import('@/web/woke/ui/tooltip/tooltip')
  const el = () => ({ getBoundingClientRect: () => ({ left: 0, top: 0, right: 10, bottom: 10, width: 10, height: 10 }), closest: () => null } as unknown as HTMLElement)
  const gem = (name: string) => ({ kind: 'gem' as const, name })
  beforeEach(async () => {
    t = await import('@/web/woke/ui/tooltip/tooltip')
    t.closeTip()
  })

  it('stays when pinned, until let go', () => {
    t.showTipAt(el(), gem('Earthshatter'))
    t.pinTip()
    expect(t.tipPinned.value).toBe(true)
    // Leaving the row, hovering another, scrolling: it stays.
    t.hideTip()
    t.showTipAt(el(), gem('Sunder'))
    t.hideTipOnScroll()
    expect(t.tip.value?.content).toEqual(gem('Earthshatter'))
    // Alt again lets go; the next leave hides it.
    t.pinTip()
    expect(t.tipPinned.value).toBe(false)
    t.hideTip()
    expect(t.tip.value).toBeNull()
  })

  it('closes outright on closeTip, and pins nothing with no tooltip', () => {
    t.showTipAt(el(), gem('Earthshatter'))
    t.pinTip(true)
    t.closeTip()
    expect(t.tip.value).toBeNull()
    expect(t.tipPinned.value).toBe(false)
    t.pinTip(true)
    expect(t.tipPinned.value).toBe(false)
  })
})
