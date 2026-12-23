// The Jewel searcher (it was the Megalomaniac searcher): a tab per jewel in
// each game, and the palette cards that open it. PoE 1 and PoE 2.
import { describe, expect, it } from 'vitest'
import { initMegaloWidget, jewelTabs } from '@/web/woke/megalo/widget'
import { megaloLookupFor } from '@/web/woke/search/lookups/megalo'
import { MODULES, isRetiredWidgetType } from '@/web/woke/modules'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const ctx: LookupContext = { price: () => null, items: [], tools: new Set(['woke-megalo']), divine: 200, now: 0, league: null }

describe('Jewel searcher tabs', () => {
  it('PoE 1: Megalomaniac, Forbidden Flame and Flesh, Rare jewels, Timeless; PoE 2: Megalomaniac, Pale Sovereign, Rare jewels', () => {
    expect(jewelTabs(false)).toEqual(['megalo', 'forbidden', 'rare', 'timeless'])
    expect(jewelTabs(true)).toEqual(['megalo', 'pale', 'rare'])
  })

  it('a new window starts on Megalomaniac with an empty Pale Sovereign tab', () => {
    const w = initMegaloWidget(1)
    expect(w.wmTitle).toBe('Jewel searcher')
    expect(w.tab).toBe('megalo')
    expect(w.pale).toEqual({ tags: [], picks: [], mode: 'tier', need: 2, maxDiv: null })
  })

  it('is one tool in All tools; the old Forbidden window is never mounted', () => {
    expect(MODULES.find(m => m.id === 'megalo')!.name).toBe('Jewel searcher')
    expect(MODULES.some(m => m.id === 'forbidden')).toBe(false)
    expect(isRetiredWidgetType('woke-forbidden')).toBe(true)
  })
})

describe('Jewel searcher palette card', () => {
  it('PoE 2: "pale sovereign" opens the Pale Sovereign tab', () => {
    const [card] = megaloLookupFor(true)('pale sovereign', ctx)
    expect(card.name).toBe('Jewel searcher: Pale Sovereign')
    expect(card.actions[0]).toEqual({ label: 'Open the searcher', open: { tool: 'woke-megalo', id: 'pale' } })
  })

  it('PoE 1: no Pale Sovereign card; "megalo" opens the Megalomaniac tab', () => {
    expect(megaloLookupFor(false)('pale sovereign', ctx)).toEqual([])
    const [card] = megaloLookupFor(false)('megalo search', ctx)
    expect(card.actions[0]).toEqual({ label: 'Open the searcher', open: { tool: 'woke-megalo', id: 'megalo' } })
    expect(card.sections[1].rows?.map(r => r.label)).toEqual(['Megalomaniac', 'Forbidden Flame', 'Forbidden Flesh'])
  })

  it('PoE 1: "timeless" and "seed finder" open the Timeless tab; PoE 2 has no such card', () => {
    for (const q of ['timeless seeds', 'seed finder']) {
      expect(megaloLookupFor(false)(q, ctx)[0].actions[0]).toEqual({ label: 'Open the searcher', open: { tool: 'woke-megalo', id: 'timeless' } })
      expect(megaloLookupFor(true)(q, ctx)).toEqual([])
    }
    // The whole searcher keeps its own words.
    for (const q of ['jewel', 'jewel searcher']) expect(megaloLookupFor(false)(q, ctx).map(c => c.id)).toEqual(['megalo-searcher'])
    expect(megaloLookupFor(false)('finder', ctx)).toEqual([])
  })

  it('nothing with the tool off', () => {
    expect(megaloLookupFor(true)('pale sovereign', { ...ctx, tools: new Set() })).toEqual([])
  })
})
