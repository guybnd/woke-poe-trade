// The Jewel searcher's Pale Sovereign tab (PoE 2): the Affinity list built
// from the game's files, its grouping by tag, and the trade2 search.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { PALE_NAME, affinityRef, groupByTag, paleQuery, paleSummary, parseKey, pickKey, searchAffinities, tagCounts, unlockSteps } from '@/web/woke/megalo/pale/affinities'
import type { AffinityFile } from '@/web/woke/megalo/pale/affinities'
import { poe2TradeUrl } from '@/web/woke/megalo/poe2/pool'

const file = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/affinities.json'), 'utf8')) as AffinityFile

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('the search box', () => {
  it('finds Affinities by name or by a line, across tags', () => {
    const ambush = searchAffinities(file.list, 'ambush')
    expect(ambush.list.map(a => a.name)).toContain('Skulking')
    expect(searchAffinities(file.list, 'SKULK').list.every(a => a.name === 'Skulking')).toBe(true)
    expect(searchAffinities(file.list, 'crit ambush').tags).toEqual(['Critical'])
    expect(searchAffinities(file.list, 'zzz').list).toEqual([])
  })
})

describe('a row opened: each line with the items it needs', () => {
  it("Moderate Skulking's 5 lines unlock with 1 to 5 Critical items, in the game's order", () => {
    const a = file.list.find(x => x.tier === 'Moderate' && x.name === 'Skulking')!
    expect(a.tag).toBe('Critical')
    expect(unlockSteps(a)).toEqual([
      { items: 1, line: '15% increased Critical Damage Bonus with Ambushing Skills' },
      { items: 2, line: 'Hits against you have 20% reduced Critical Damage Bonus' },
      { items: 3, line: '15% increased Critical Hit chance with Ambushing Skills' },
      { items: 4, line: '12% increased Critical Damage Bonus' },
      { items: 5, line: '+2% to Critical Hit chance with Ambushing Skills' }
    ])
  })

  it('every Affinity steps 1 item at a time up to its tier: Lesser 3, Moderate 5, Greater 7', () => {
    for (const a of file.list) expect(unlockSteps(a).map(s => s.items), `${a.tier} ${a.name}`).toEqual(Array.from({ length: { Lesser: 3, Moderate: 5, Greater: 7 }[a.tier] }, (_, i) => i + 1))
  })
})

describe('the Affinity list (data/poe2/affinities.json)', () => {
  it('has every Affinity the jewel rolls: 19 Lesser, 59 Moderate, 19 Greater, with their lines', () => {
    expect(file.list).toHaveLength(97)
    const n = (t: string) => file.list.filter(a => a.tier === t).length
    expect([n('Lesser'), n('Moderate'), n('Greater')]).toEqual([19, 59, 19])
    for (const a of file.list) expect(a.lines.length, `${a.tier} ${a.name}`).toBe({ Lesser: 3, Moderate: 5, Greater: 7 }[a.tier])
    expect(tagCounts(file.list).size).toBe(19)
    // The game's markup ("[Fire]") is gone.
    expect(file.list.flatMap(a => a.lines).filter(l => /[[\]]/.test(l))).toEqual([])
  })

  it("names each one as Guy's copy shows it, and each has a trade stat", () => {
    const crushing = file.list.find(a => a.tier === 'Moderate' && a.name === 'Crushing')!
    expect(crushing.tag).toBe('Physical')
    expect(crushing.lines[1]).toBe('12% increased Global Physical Damage')
    for (const a of file.list) {
      const s = Data.STAT_BY_REF_V2(affinityRef(a.tier, a.name))
      expect(s && 'trade' in s ? s.trade.ids.explicit?.[0] : null, affinityRef(a.tier, a.name)).toMatch(/^explicit\.stat_\d+\|\d+$/)
    }
  })
})

describe('groupByTag', () => {
  it('one row per name under each picked tag, with the tiers it comes in', () => {
    const groups = groupByTag(file.list, ['Physical', 'Attack'])
    // The tool's tag order, not the order picked.
    expect(groups.map(g => g.tag)).toEqual(['Attack', 'Physical'])
    const attack = groups[0].rows
    expect(attack[0].name).toBe('Assault')
    expect(Object.keys(attack[0].tiers).sort()).toEqual(['Greater', 'Lesser'])
    expect(attack.find(r => r.name === 'Bastion')!.tiers.Moderate).toBeTruthy()
    expect(groups[1].rows.map(r => r.name)).toContain('Crushing')
  })
})

describe('paleQuery', () => {
  const id = (tier: 'Lesser' | 'Moderate' | 'Greater', name: string) => {
    const s = Data.STAT_BY_REF_V2(affinityRef(tier, name))
    return { tier, statId: s && 'trade' in s ? s.trade.ids.explicit![0] : '' }
  }

  it('one per tier: a "count, at least 1" group for each tier ticked', () => {
    const picks = [id('Moderate', 'Crushing'), id('Moderate', 'Subdual'), id('Greater', 'Assault')]
    const q = paleQuery(picks, { mode: 'tier', need: 2, maxDiv: 20 })
    expect(q.name).toBe(PALE_NAME)
    expect(q.type).toBe('Diamond')
    expect(q.stats).toEqual([
      { type: 'count', value: { min: 1 }, filters: [{ id: picks[0].statId, disabled: false }, { id: picks[1].statId, disabled: false }] },
      { type: 'count', value: { min: 1 }, filters: [{ id: picks[2].statId, disabled: false }] }
    ])
    expect(q.filters).toEqual({ trade_filters: { filters: { price: { max: 20, option: 'divine' } } } })
    // The ids reach the trade2 link as they are (an option id, "…|N").
    expect(decodeURIComponent(poe2TradeUrl('Standard', q))).toContain(picks[2].statId)
  })

  it('any: one count group, at least N, never more than 3 (a jewel has 3 at most)', () => {
    const picks = [id('Lesser', 'Assault'), id('Moderate', 'Crushing'), id('Greater', 'Assault'), id('Greater', 'Impact')]
    expect(paleQuery(picks, { mode: 'any', need: 2, maxDiv: null }).stats).toEqual([{ type: 'count', value: { min: 2 }, filters: picks.map(p => ({ id: p.statId, disabled: false })) }])
    expect(paleQuery(picks, { mode: 'any', need: 5, maxDiv: null }).stats[0].value.min).toBe(3)
    expect(paleQuery([], { mode: 'any', need: 2, maxDiv: null }).stats).toEqual([])
  })

  it('says what it searches', () => {
    expect(paleSummary([{ tier: 'Moderate', name: 'Crushing' }, { tier: 'Moderate', name: 'Subdual' }, { tier: 'Greater', name: 'Assault' }], 'tier', 2))
      .toBe('Jewels with Crushing or Subdual (Moderate) and Assault (Greater).')
    expect(paleSummary([], 'tier', 2)).toBe('Tick at least one Affinity to search.')
  })

  it('keys a pick by tier and name', () => {
    expect(parseKey(pickKey('Greater', 'Assault'))).toEqual({ tier: 'Greater', name: 'Assault' })
    expect(parseKey('Huge|Assault')).toBeNull()
  })
})
