// The loot filter's own base ranks (base-ranks.json, NeverSink retirement
// M2): exotic x1/x2 and rare crafting ranks r1-r3, ours, seeded from
// NeverSink 8.21.1; Rare gear and Base ranks read them.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { baseRanks } from '@/web/woke/loot-filter/weights'
import { defaultGear, exoticBases, rankLists } from '@/web/woke/loot-filter/gear'
import table from '@/web/woke/loot-filter/base-ranks.json'

describe('own base ranks', () => {
  it('lists each base once, in every list', () => {
    const r = baseRanks()
    const all = [...r.x1, ...r.x2, ...r.r1, ...r.r2, ...r.r3]
    expect(new Set(all).size).toBe(all.length)
    for (const k of ['x1', 'x2', 'r1', 'r2', 'r3'] as const) expect(r[k].length).toBeGreaterThan(20)
    expect(r.x1).toContain('Simplex Amulet')
  })

  it('fills Base ranks (Guy 2026-11-28)', () => {
    const lists = rankLists(defaultGear())
    expect(lists.r1).toEqual(table.r1)
    expect(lists.r2.length).toBeGreaterThan(20)
    const ex = exoticBases()
    expect(ex.get('Simplex Amulet')).toEqual(['exotic_valuable'])
    expect(ex.size).toBe(new Set([...table.x1, ...table.x2]).size)
  })

  it('ranks every talisman exotic, never trash (Guy 2026-11-28)', () => {
    const exotic = new Set([...table.x1, ...table.x2])
    const talismans = fs.readFileSync(path.resolve(__dirname, '../../public/data/en/items.ndjson'), 'utf8').split('\n')
      .filter(l => l.includes('"namespace":"ITEM"')).map(l => (JSON.parse(l) as { name: string }).name).filter(n => / Talisman$/.test(n))
    expect(talismans.length).toBeGreaterThan(60)
    expect(talismans.filter(n => !exotic.has(n))).toEqual([])
  })
})
