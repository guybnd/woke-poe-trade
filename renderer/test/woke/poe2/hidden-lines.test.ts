// Stats the wiki marks "(Hidden)": read without the word, and left out of an
// item's copy. Every PoE 2 unique, and PoE 1's tooltip files (its build drops them).
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { Poe2Uniques } from '@/assets/data/poe2/wiki'
import { poe2UniqueTip } from '@/web/woke/ui/tooltip/poe2/tip'
import { buildPoe2Index, poe2Card, uniqueLines } from '@/web/woke/search/poe2/cards'
import type { Poe2Deps, Poe2Item } from '@/web/woke/search/poe2/cards'
import { compareData } from '@/web/woke/search/lookups/price-compare'
import { copiedLines, shownLines } from '@/web/woke/ui/tooltip/poe2/hidden-lines'

const DATA = path.join(__dirname, '../../../public/data')
const file = JSON.parse(fs.readFileSync(path.join(DATA, 'poe2/uniques.json'), 'utf8'))
const uniques = new Poe2Uniques(file)
const items: Poe2Item[] = fs.readFileSync(path.join(DATA, 'poe2/en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const index = buildPoe2Index(items)
const deps = {
  tradeUrl: () => null,
  price: () => null,
  prices: 'loaded',
  canPrice: () => true,
  divine: 100,
  wiki: { unique: (n: string) => uniques.get(n), gem: () => undefined, stackable: () => undefined }
} as unknown as Poe2Deps
const names = Object.keys(file.uniques)
const tip = (n: string) => poe2UniqueTip(n, uniques.get(n)!).sections.flat().map(l => l.map(p => p.text).join(''))
const card = (n: string) => poe2Card(index.entries.find(e => e.kind === 'unique' && e.name === n)!, index, deps).sections.flatMap(s => s.text ?? [])

describe('the wiki\'s "(Hidden)" lines', () => {
  it('the word shows nowhere: tooltip, search card, mod search, compare', () => {
    const compare = compareData(null, file.uniques, shownLines)
    const cards = new Set(index.entries.filter(e => e.kind === 'unique').map(e => e.name))
    const bad = names.filter(n => [...tip(n), ...uniqueLines(uniques.get(n)!), ...compare.facts(n)?.lines ?? [], ...cards.has(n) ? card(n) : []].some(l => /hidden\)/i.test(l)))
    expect(bad).toEqual([])
  })
  it('the stat itself stays, and the level is said once', () => {
    expect(tip("Runeseeker's Call")).toContain('Has 5 Augment Sockets')
    expect(card('Tabula Rasa')).toContain('Has 6 Jewel Sockets')
    for (const lines of [tip('Echo of Kalandra'), card('Echo of Kalandra')]) {
      expect(lines.some(l => l.includes('Level Requirement'))).toBe(false)
      expect(lines).toContain('Can only be wielded in the Main Hand')
    }
    expect(tip('Echo of Kalandra').some(l => l.startsWith('Requires: Level 90'))).toBe(true)
  })
  it("an item's copy leaves them out", () => {
    expect(copiedLines(uniques.get('Echo of Kalandra')!.explicit)).toHaveLength(uniques.get('Echo of Kalandra')!.explicit!.length - 1)
  })
  it("PoE 1's tooltip files have none", () => {
    const tips = path.join(DATA, 'tips')
    for (const f of fs.readdirSync(tips).filter(f => f.endsWith('.json'))) expect(fs.readFileSync(path.join(tips, f), 'utf8').includes('(Hidden)'), f).toBe(false)
  })
})
