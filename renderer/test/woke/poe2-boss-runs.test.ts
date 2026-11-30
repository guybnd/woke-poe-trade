// Boss runs in PoE 2 (WOKEPOET-729 brief 20): the pinnacle table built from
// PoE 2's real wiki and area data, its prices, profit, and Ctrl+Space cards.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { Poe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2BossFile, Poe2ItemTextFile, Poe2UniqueFile } from '@/assets/data/poe2/wiki'
import type { Poe2AreaFile } from '@/assets/data/poe2/areas'
import { POE2_PINNACLES, buildPoe2Bosses, poe2ArenaIndex, uniquesFrom } from '@/web/woke/boss-runs/poe2/bosses'
import { poe2Prices } from '@/web/woke/boss-runs/poe2/runtime'
import { poe2BossLookup, poe2EntryCost, poe2LootPerKill } from '@/web/woke/boss-runs/poe2/boss-cards'
import { evaluateBoss, UNKNOWN_ENTRY } from '@/web/woke/boss-runs/calc'
import { emptyBossPrefs, gamePrefs } from '@/web/woke/boss-runs/game-prefs'
import type { BossRunsWidget } from '@/web/woke/boss-runs/widget'
import { POE2_PROVIDERS } from '@/web/woke/search/poe2/registry'

const data = (f: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2', f), 'utf8'))
const uniques = new Poe2Uniques(data('uniques.json') as Poe2UniqueFile)
const bossFile = data('bosses.json') as Poe2BossFile
const areaFile = data('areas.json') as Poe2AreaFile
const itemText = data('item-text.json') as Poe2ItemTextFile
const BOSSES = buildPoe2Bosses(uniques)
const byId = (id: string) => BOSSES.find(b => b.id === id)!

describe('PoE 2 pinnacle table', () => {
  it('names every boss as the wiki does, in a boss arena of the area table', () => {
    for (const spec of POE2_PINNACLES) {
      expect(bossFile.bosses[spec.name], spec.name).toBeDefined()
      for (const a of spec.areas) {
        expect(['boss', 'pinnacle'], `${spec.name} ${a}`).toContain(areaFile.areas[a]?.kind)
        if (spec.wikiArena !== false) expect(bossFile.areas[a]?.bosses ?? [], a).toContain(spec.name)
      }
    }
  })
  it('enters with items PoE 2 has', () => {
    for (const spec of POE2_PINNACLES) {
      for (const e of spec.entry ?? []) expect(itemText.stackables[e.name], e.name).toBeDefined()
      for (const x of spec.extra ?? []) expect(itemText.stackables[x], x).toBeDefined()
    }
  })
  it('lists each boss its wiki uniques, one unique a kill spread evenly as the estimate', () => {
    const ash = byId('poe2-arbiter-of-ash')
    const names = uniquesFrom(uniques, 'The Arbiter of Ash')
    expect(names).toContain('Morior Invictus')
    expect(ash.drops.map(d => d.name)).toEqual([...names, "The Arbiter's Reliquary Key"])
    const total = Object.values(ash.estimates!).reduce((a, b) => a + b, 0)
    expect(total).toBeCloseTo(100)
    expect(ash.estimates!["The Arbiter's Reliquary Key"]).toBeUndefined()
    expect(ash.drops.every(d => d.chance == null)).toBe(true)
    // Every boss has a drop list.
    for (const b of BOSSES) expect(b.drops.length, b.name).toBeGreaterThan(0)
  })
  it('indexes bosses by arena id', () => {
    const idx = poe2ArenaIndex()
    expect(idx.get('BreachDomain_01')).toEqual(['poe2-xesht'])
    expect(idx.get('G1_12')).toBeUndefined()
    expect(idx.get('MapUberBoss_Delirium')).toEqual(['poe2-raven-trickster'])
  })
})

const PRICES: Record<string, Record<string, number>> = {
  ITEM: { 'Breachstone': 50, 'Ancient Crisis Fragment': 10, 'Faded Crisis Fragment': 20, 'Weathered Crisis Fragment': 30 },
  UNIQUE: { 'Morior Invictus': 600, 'Xoph\'s Blood': 400 }
}
// Uniques come by base (the uniques PR's rows): the cheapest counts.
const px = poe2Prices({
  findPriceByQuery: q => q.ns === 'ITEM' && PRICES.ITEM[q.name] != null ? { chaos: PRICES.ITEM[q.name] } : null,
  findPricesByName: (ns, name) => ns === 'UNIQUE' && PRICES.UNIQUE[name] != null ? [{ chaos: PRICES.UNIQUE[name] * 3 }, { chaos: PRICES.UNIQUE[name] }] : []
})

describe('PoE 2 prices and profit', () => {
  it('prices from exchange rows, then uniques', () => {
    expect(px.price('Breachstone')).toBe(50)
    expect(px.price('Morior Invictus')).toBe(600)
    expect(px.price('Chaos Orb')).toBe(1)
    expect(px.price('Nothing')).toBeNull()
    expect(px.thin('Breachstone')).toBeNull()
  })
  it('works out entry, estimated loot and profit a kill', () => {
    const prefs = emptyBossPrefs()
    const r = evaluateBoss(byId('poe2-arbiter-of-ash'), prefs, px)
    expect(r.entry).toBe(60)
    expect(r.estimated).toBeGreaterThan(0)
    const n = uniquesFrom(uniques, 'The Arbiter of Ash').length
    expect(r.loot).toBeCloseTo(600 / n)
    expect(r.ready).toBe(true)
    expect(r.profit).toBeCloseTo(600 / n - 60)
  })
  it('hides profit while the entry is unknown, until it counts as free', () => {
    const boss = byId('poe2-bodach')
    expect(boss.entryUnknown).toBe(true)
    const prefs = emptyBossPrefs()
    expect(evaluateBoss(boss, prefs, px).entryMissing).toEqual([UNKNOWN_ENTRY])
    prefs.ownEntry = true
    expect(evaluateBoss(boss, prefs, px).entryMissing).toEqual([])
  })
})

describe('PoE 2 settings stay apart from PoE 1', () => {
  const widget = () => ({ ...emptyBossPrefs(), selected: 'uber-maven', kills: { 'uber-maven': [] } }) as unknown as BossRunsWidget
  it('PoE 1 reads the widget itself', () => {
    const w = widget()
    expect(gamePrefs(w, false)).toBe(w)
    expect(w.poe2).toBeUndefined()
  })
  it('PoE 2 gets its own, made once', () => {
    const w = widget()
    const p = gamePrefs(w, true)
    expect(p).not.toBe(w)
    expect(p.kills).toEqual({})
    p.kills['poe2-xesht'] = [{ ts: 1, drops: [] }]
    expect(gamePrefs(w, true).kills['poe2-xesht']).toHaveLength(1)
    expect(w.kills).toEqual({ 'uber-maven': [] })
  })
  it('fills fields an older PoE 2 copy lacks', () => {
    const w = widget()
    w.poe2 = { selected: 'poe2-xesht', kills: {} } as never
    const p = gamePrefs(w, true)
    expect(p.selected).toBe('poe2-xesht')
    expect(p.dropToggles).toEqual({})
    expect(p.plannedRuns).toBe(0)
  })
})

describe('Ctrl+Space in PoE 2', () => {
  const look = poe2BossLookup(BOSSES, px.price)
  const ctx = { tools: new Set<string>() } as never
  it('finds a boss by name or its entry, with entry and profit', () => {
    const [card] = look('xesht', ctx)
    expect(card.name).toBe('Xesht, We That Are One')
    expect(card.sections[0].rows![0]).toMatchObject({ label: '1 × Breachstone', chaos: 50 })
    expect(look('breachstone', ctx)[0].name).toBe('Xesht, We That Are One')
    expect(poe2EntryCost(byId('poe2-xesht'), px.price)).toBe(50)
    expect(poe2LootPerKill(byId('poe2-xesht'), px.price)).toBeGreaterThan(0)
  })
  it('says where a unique drops', () => {
    const card = look('morior invictus', ctx).find(c => c.group === 'Where it drops')!
    expect(card.name).toBe('Morior Invictus drops from The Arbiter of Ash')
  })
  it('is a registered provider', () => {
    expect(POE2_PROVIDERS.length).toBeGreaterThanOrEqual(3)
  })
})
