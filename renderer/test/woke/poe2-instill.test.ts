import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { poe2Passives } from '@/web/woke/search/lookups/tree'
import { recipeCost } from '@/web/woke/search/lookups/anoint-list'
import { instillLookup, readAnoints, shortEmotion } from '@/web/woke/search/poe2/instill'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const tree = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/passive-tree.json'), 'utf8'))
const anoints = readAnoints(poe2Passives(tree))
const PRICES: Record<string, number> = {}
for (const a of anoints) for (const e of a.emotions) PRICES[e] = e.startsWith('Diluted') ? 1 : e.startsWith('Liquid') ? 3 : e.startsWith('Concentrated') ? 10 : 30
const ctx: LookupContext = { price: n => PRICES[n] ?? null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const look = instillLookup(anoints)

describe('PoE 2 instilling', () => {
  it('reads every anointable notable once, three emotions each', () => {
    expect(anoints.length).toBeGreaterThan(400)
    expect(anoints.filter(a => a.name === 'Strike True')).toHaveLength(2)
    expect(anoints.every(a => a.emotions.length === 3)).toBe(true)
    expect(anoints.find(a => a.name === "Kaom's Blessing")?.anointOnly).toBe(true)
  })
  it('shortens an emotion and adds up a recipe', () => {
    expect(shortEmotion('Concentrated Liquid Isolation')).toBe('Isolation (Concentrated)')
    expect(shortEmotion('Ancient Potent Liquid Contempt')).toBe('Contempt (Ancient Potent)')
    expect(shortEmotion('Liquid Envy')).toBe('Envy')
    const k = anoints.find(a => a.name === "Kaom's Blessing")!
    expect(recipeCost(k.emotions, ctx.price)).toBe(30 + 10 + 10)
    expect(recipeCost(k.emotions, () => null)).toBeNull()
  })
  it('"instill" lists the cheapest anoints and every emotion, each emotion row the item', () => {
    const [card] = look('instill', ctx)
    expect(card.name).toBe('Instilling: cheapest anoints')
    const rows = card.sections[1].table!.rows
    expect(rows[0].chaos).toBe(3)
    expect(rows.every((r, i) => i === 0 || (r.chaos ?? Infinity) >= (rows[i - 1].chaos ?? Infinity))).toBe(true)
    const emotions = card.sections.find(s => s.label === 'Distilled Emotions')!.rows!
    expect(emotions.every(r => r.item?.name === r.label)).toBe(true)
    expect(look('anoint', ctx)[0].name).toBe('Instilling: cheapest anoints')
  })
  it('"anoint <words>" lists the notables that do it, cheapest first', () => {
    const [card] = look('anoint maximum life', ctx)
    expect(card.name).toBe('Anoints: maximum life')
    const rows = card.sections[0].table!.rows
    expect(rows.length).toBeGreaterThan(0)
    expect(rows.every(r => typeof r.cells[0] === 'object' && /maximum life/i.test(`${r.cells[0].text} ${r.cells[0].sub}`))).toBe(true)
  })
  it('stays quiet unless asked', () => {
    expect(look('maximum life', ctx)).toEqual([])
    expect(look('anoint zzzzqq', ctx)).toEqual([])
    expect(look('ano', ctx)).toEqual([])
    expect(look('anoint es', ctx)[0].name).toBe('Anoints: energy shield')
  })
})
