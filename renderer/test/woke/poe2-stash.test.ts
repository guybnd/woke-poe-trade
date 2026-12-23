// PoE 2 Net worth's stash view (net-worth/poe2-stash.ts): tabs and their value
// at poe.ninja prices, the progress lines, Sync now's cooldown label.
import { describe, expect, it } from 'vitest'
import { asSale, excludedLine, groupTabs, restLine, resumeLine, syncLine, syncNowLabel } from '@/web/woke/net-worth/poe2-stash'
import type { Poe2StashItem } from '@/web/woke/net-worth/poe2-stash'

const item = (id: string, tab: string, typeLine: string, stack = 1, x = 0, y = 0): Poe2StashItem => ({
  id, tab, x, y, ask: null, indexed: 1, readAt: 1, name: '', typeLine, baseType: typeLine, frameType: 5, icon: '', stack
} as Poe2StashItem)

// Chaos each, as poe.ninja's PoE 2 prices would give.
const PRICES: Record<string, number> = { 'Divine Orb': 200, 'Exalted Orb': 1, 'Uncut Skill Gem (Level 14)': 30 }
const each = (i: Poe2StashItem) => PRICES[i.typeLine] ?? null

describe('groupTabs', () => {
  it('sums each public tab, stacks times each, richest tab first', () => {
    const g = groupTabs([
      item('a', 'currency', 'Exalted Orb', 40),
      item('b', 'currency', 'Divine Orb', 2),
      item('c', 'gem', 'Uncut Skill Gem (Level 14)'),
      item('d', 'gem', 'Inscribed Ultimatum')
    ], each)
    expect(g.tabs.map(t => [t.name, t.value, t.count, t.unpriced])).toEqual([['currency', 440, 2, 0], ['gem', 30, 2, 1]])
    expect(g.total).toBe(470)
    expect(g.unpriced).toBe(1)
    // Dearest line first; unpriced last.
    expect(g.tabs[0].lines.map(l => l.item.id)).toEqual(['b', 'a'])
    expect(g.tabs[1].lines.map(l => l.value)).toEqual([30, null])
  })

  it('names a tab without a name', () => {
    expect(groupTabs([item('a', '', 'Exalted Orb')], each).tabs[0].name).toBe('Unnamed tab')
  })

  it("gives the item tooltip a sale's shape", () => {
    const s = asSale({ ...item('a', 'gem', 'Uncut Skill Gem (Level 14)', 1, 3, 4), ask: { amount: 2, currency: 'exalted' } })
    expect(s).toMatchObject({ typeLine: 'Uncut Skill Gem (Level 14)', price: { amount: 2, currency: 'exalted' }, tab: { name: 'gem', x: 3, y: 4 } })
  })
})

describe('lines', () => {
  it('shows progress while a sync runs', () => {
    expect(syncLine({ running: false, phase: null, progress: null })).toBe('')
    expect(resumeLine({ running: true, resumeAt: 211_000 }, 1_500)).toBe('Carries on in 3:30')
    expect(resumeLine({ running: true, resumeAt: 1_000 }, 5_000)).toBe('Carries on in 0:00')
    expect(resumeLine({ running: true, resumeAt: null }, 0)).toBe('')
    expect(resumeLine({ running: false, resumeAt: 211_000 }, 0)).toBe('')
    expect(syncLine({ running: true, phase: 'reading', progress: { done: 40, total: 120 } })).toBe('Reading items 40 of 120…')
    expect(syncLine({ running: true, phase: 'listing', progress: { done: 3, total: 11 } })).toBe('Listing your tabs (3 searches)…')
  })

  it('says what is left for the next sync', () => {
    const items = Array.from({ length: 1000 }, (_, i) => item(String(i), 't', 'x'))
    expect(restLine({ items, waiting: 588, unseen: 0 })).toBe('1,000 of 1,588 read, the rest on the next sync')
    expect(restLine({ items: [], waiting: 0, unseen: 0 })).toBe('')
  })

  it("Sync now says when it's allowed again (15-minute cooldown)", () => {
    const now = 1_800_000_000_000
    expect(syncNowLabel(null, now)).toBe('Sync now')
    expect(syncNowLabel(now - 1, now)).toBe('Sync now')
    expect(syncNowLabel(now + 12 * 60_000, now)).toBe('Sync now in 12 min')
    expect(syncNowLabel(now + 11 * 60_000 + 5_000, now)).toBe('Sync now in 12 min')
    expect(syncNowLabel(now + 10_000, now)).toBe('Sync now in 1 min')
  })

  it('names the left-out categories', () => {
    const labels = { gem: 'Gems', currency: 'Currency', map: 'Waystones and fragments' }
    expect(excludedLine([], labels)).toBe('')
    expect(excludedLine(['gem'], labels)).toBe('Gems not counted (left out in Settings)')
    expect(excludedLine(['gem', 'currency', 'map'], labels)).toBe('Gems, Currency and Waystones and fragments not counted (left out in Settings)')
  })
})
