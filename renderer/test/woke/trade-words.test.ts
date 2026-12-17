// Ctrl+Space's trade search from words (lookups/trade-words.ts), with each game's real stat data.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { readTradeWords, tradeQueryOf, tradeWordsLookup } from '@/web/woke/search/lookups/trade-words'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = path.join(__dirname, '../../public/data')
function stats (file: string) {
  const by = new Map<string, string>()
  for (const l of fs.readFileSync(path.join(DATA, file), 'utf8').split('\n')) {
    if (!l) continue
    const s = JSON.parse(l) as { ref: string, trade?: { ids?: { explicit?: string[] } } }
    const id = s.trade?.ids?.explicit?.[0]
    if (id && !by.has(s.ref)) by.set(s.ref, id)
  }
  return (ref: string) => by.get(ref)
}
const p2 = stats('poe2/en/stats.ndjson')
const p1 = stats('en/stats.ndjson')
const named = (t: string) => ({ 'headhunter': { name: 'Headhunter', unique: true }, 'gold ring': { name: 'Gold Ring', unique: false } } as Record<string, { name: string, unique: boolean }>)[t] ?? null
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: { name: 'Standard', startedAt: null } }

describe('trade from words', () => {
  it('PoE 2: "ring 70 life 30 fire res" is a ring search with two stat minimums', () => {
    const w = readTradeWords('ring 70 life 30 fire res', p2, named)
    expect(w.item).toEqual({ category: 'accessory.ring', label: 'Rings' })
    expect(w.stats).toEqual([
      { id: p2('# to maximum Life'), min: 70, label: 'maximum Life' },
      { id: p2('#% to Fire Resistance'), min: 30, label: 'Fire Resistance' }
    ])
    expect(w.unknown).toEqual([])
  })
  it('PoE 2: crit is "Critical Hit Chance"; PoE 1 finds its own wording', () => {
    expect(readTradeWords('crossbow 30 crit', p2, named).stats[0].id).toBe(p2('#% increased Critical Hit Chance'))
    expect(readTradeWords('bow 30 crit', p1, named).stats[0].id).toBeTruthy()
  })
  it('PoE 1: "boots 25 ms 40 cold res", a unique by name, and a base', () => {
    const w = readTradeWords('boots 25 ms 40 cold res', p1, named)
    expect(w.item?.category).toBe('armour.boots')
    expect(w.stats.map(s => s.label)).toEqual(['Movement Speed', 'Cold Resistance'])
    expect(readTradeWords('headhunter', p1, named).item).toEqual({ name: 'Headhunter', label: 'Headhunter' })
    expect(readTradeWords('gold ring 30 life', p1, named).item).toEqual({ type: 'Gold Ring', label: 'Gold Ring' })
  })
  it('words it can\'t read are named on the card, not guessed', () => {
    const [card] = tradeWordsLookup(p2, named, () => 'https://x')('trade ring 70 life 5 zorp', ctx)
    expect(card.sections.some(s => s.text?.[0].includes('5 zorp'))).toBe(true)
    expect(card.actions[0]).toEqual({ label: 'Open in trade', url: 'https://x' })
  })
  it('the query carries the category and the stat filters', () => {
    const q = tradeQueryOf(readTradeWords('ring 70 life', p2, named))
    expect(q).toEqual({ filters: { type_filters: { filters: { category: { option: 'accessory.ring' } } } }, stats: [{ type: 'and', filters: [{ id: p2('# to maximum Life'), value: { min: 70 } }] }] })
  })
  it('only "trade ..." searches', () => {
    expect(tradeWordsLookup(p2, named, () => null)('ring 70 life', ctx)).toEqual([])
  })
})
