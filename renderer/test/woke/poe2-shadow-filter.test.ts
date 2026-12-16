// Our own PoE 2 filter in shadow mode (WOKEPOET-853): built from PoE 2's item
// data and poe.ninja PoE 2 prices, judged beside NeverSink's real PoE 2 filter
// (testing/fixtures/filters/neversink2, all seven levels) over every PoE 2 item.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { readSections } from '@/web/woke/loot-filter/poe2/sections'
import { nsRanks } from '@/web/woke/loot-filter/poe2/gear2'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { BASE_RANKS2, FLOOR, ownFilter2Text, priceSteps } from '@/web/woke/loot-filter/poe2/shadow/own2'
import { bandOf, judge2 } from '@/web/woke/loot-filter/poe2/shadow/judge'
import { facts2, foldSweep, sweepSamples } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { liveKey } from '@/web/woke/loot-filter/poe2/shadow/keys'
import { checklist, defaultShadow, normalizeShadow, recordLive, setMark } from '@/web/woke/loot-filter/poe2/shadow/log'
import { fixture } from '../helpers/game-data'

const FIX = path.join(__dirname, '../../../testing/fixtures')
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const ns = (i: number) => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `filters/neversink2/${LEVELS[i]}.filter.gz`))).toString('utf8'))

const items = fs.readFileSync(path.join(__dirname, '../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)

// poe.ninja's PoE 2 exchange replies price in divines: a divine is 1.
const prices = new Map<string, number>()
for (const f of ['Currency', 'Runes']) {
  const j = JSON.parse(fixture(`poe2-ninja/${f}.json`)) as { items: Array<{ id: string, name: string }>, lines: Array<{ id: string, primaryValue: number }> }
  for (const it of j.items) {
    const line = j.lines.find(l => l.id === it.id)
    if (line) prices.set(it.name, line.primaryValue)
  }
}
const price = (n: string) => prices.get(n) ?? null
const own = (level: number) => parseFilter(ownFilter2Text({ level, lists, price, divine: 1 }))

const currency = (name: string, area = 80) => ({ ...itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'].join('\n'), null), areaLevel: area })

describe('PoE 2 shadow filter: lists from the game data', () => {
  it('reads PoE 2 items into groups', () => {
    expect(lists.currency).toContain('Divine Orb')
    expect(lists.currency).not.toContain('Breach Splinter')
    expect(lists.splinters).toContain('Breach Splinter')
    expect(lists.omens.length).toBeGreaterThan(20)
    expect(lists.lineage).toContain("Ailith's Chimes")
    expect(lists.uncut).toContain('Uncut Skill Gem')
    expect(lists.uncut.some(n => /Level/.test(n))).toBe(false)
    expect(lists.waystoneTiers).toEqual(Array.from({ length: 16 }, (_, i) => i + 1))
    expect(lists.gear.get('Body Armours')?.length).toBeGreaterThan(50)
    expect(lists.uniquesOn.get('Grand Cuisses')).toContain('Ab Aeterno')
  })
})

describe('PoE 2 shadow filter: our own filter', () => {
  it('parses at every strictness, tagged so the Loot tab reads it', () => {
    for (let l = 0; l < 7; l++) {
      const doc = own(l)
      expect(doc.blocks.length).toBeGreaterThan(30)
      expect(doc.blocks.every(b => b.type && b.tier)).toBe(true)
      const secs = readSections(doc)
      expect(secs.find(s => s.type === 'currency')?.steps.length).toBeGreaterThan(2)
    }
  })

  it('steps currency by price, Divine Orb loudest', () => {
    const m = matchItem2(own(3), currency('Divine Orb'))
    expect(m.final?.block.type).toBe('currency')
    expect(m.final?.block.tier).toBe('s')
    expect(bandOf(m)).toBe('big')
  })

  it('never hides an unpriced item, hides cheap priced ones from Semi-strict', () => {
    const { unpriced, hide } = priceSteps(['Nothing Known', 'Cheap'], n => n === 'Cheap' ? 0.0001 : null, 1, FLOOR[3])
    expect(unpriced).toEqual(['Nothing Known'])
    expect(hide).toEqual(['Cheap'])
    expect(priceSteps(['Cheap'], () => 0.0001, 1, FLOOR[1]).hide).toEqual([])
  })

  it('beams an unpriced item (a price we lack might be a good one)', () => {
    // No price in the fixture for this omen: NeverSink beams it too.
    const omen = { ...itemFacts2(['Item Class: Omen', 'Rarity: Currency', 'Omen of Dextral Coronation', '--------', 'Stack Size: 1/10'].join('\n'), null), areaLevel: 80 }
    expect(price('Omen of Dextral Coronation')).toBeNull()
    for (const l of [0, 3, 6]) {
      const m = matchItem2(own(l), omen)
      expect(m.final?.block.tier).toBe('restex')
      expect(bandOf(m)).toBe('big')
    }
  })

  it('keeps the rank steps a strictness turns off in the file, so pages still read each base rank', () => {
    const ranks = nsRanks(own(6))
    expect(ranks.get(BASE_RANKS2.r4[0])).toBe(4)
    expect(ranks.get(BASE_RANKS2.r2[0])).toBe(2)
    expect(ranks.get(BASE_RANKS2.j2[0])).toBe(2)
  })

  it('shows exotic bases at any rarity in maps, as NeverSink does', () => {
    const base = (rarity: string, name: string, ilvl = 80) => ({ ...facts2({ name, baseType: name, itemClass: 'Amulets', rarity: rarity as 'Normal', itemLevel: ilvl, identified: true, corrupted: false }), areaLevel: 80 })
    for (const l of [0, 3, 6]) {
      for (const r of ['Normal', 'Magic', 'Rare']) {
        const facts = base(r, 'Dusk Amulet')
        expect(bandOf(matchItem2(own(l), facts)), `${l} ${r}`).toBe('big')
        expect(bandOf(matchItem2(ns(l), facts)), `${l} ${r} ns`).toBe('big')
      }
    }
    // A plain amulet base still hides in maps.
    expect(matchItem2(own(3), base('Magic', 'Amber Amulet')).visibility).toBe('Hide')
  })

  it('shows rares by base rank: better bases keep showing as strictness rises (real PoE 2 rares)', () => {
    const rare = (file: string) => ({ ...itemFacts2(fixture(`poe2/${file}`), null), areaLevel: 80 })
    // Spiked Spear, rank 2, item level 81: up to Strict.
    const spear = rare('RareSpear.txt')
    expect(matchItem2(own(3), spear).visibility).toBe('Show')
    expect(matchItem2(own(4), spear).visibility).toBe('Hide')
    // Ornate Buckler, rank 3, item level 82: up to Strict.
    const buckler = rare('RareBuckler.txt')
    expect(matchItem2(own(3), buckler).visibility).toBe('Show')
    expect(matchItem2(own(4), buckler).visibility).toBe('Hide')
    // Gold Ring, jewellery rank 1 (Guy 2026-12-17: rings are worth their
    // mods; NeverSink 2 has it rank 2), item level 81: beams at every
    // strictness, where NeverSink hides it at the strictest.
    const ring = rare('RareRingResLife.txt')
    expect(bandOf(matchItem2(own(5), ring))).toBe('big')
    expect(bandOf(matchItem2(own(6), ring))).toBe('big')
    expect(matchItem2(ns(6), ring).visibility).toBe('Hide')
    for (const [l, f] of [[3, spear], [4, spear], [3, buckler], [4, buckler], [5, ring]] as const) {
      expect(bandOf(matchItem2(own(l), f)), `level ${l} ${f.baseType}`).toBe(bandOf(matchItem2(ns(l), f)))
    }
  })

  it("ranks only bases the PoE 2 data or the game's own base list knows", () => {
    // The game refuses a filter naming a base it doesn't have; its own list
    // (filter-names.json) has a few the item data lacks (Ancient Gauntlets).
    const game = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/poe2/filter-names.json'), 'utf8')) as { bases: string[] }
    const known = new Set([...items.map(i => i.name), ...game.bases])
    for (const [k, list] of Object.entries(BASE_RANKS2)) {
      if (!Array.isArray(list)) continue
      for (const n of list) expect(known.has(n), `${k}: ${n}`).toBe(true)
    }
  })

  it('takes your PoE 2 changes as NeverSink does (same tags)', () => {
    const s = { ...defaultPoe2Loot(), vis: { 'currency|s': 'Hide' as const } }
    const m = matchItem2(applyEdits2(own(3), s), currency('Divine Orb'))
    expect(m.visibility).toBe('Hide')
  })

  // From Uber strict since the tuning against NeverSink 2 (2026-12-02).
  it('waystones well below your map hide from Uber strict, never at Very strict', () => {
    const w = (t: number, area: number) => ({ ...itemFacts2(['Item Class: Waystones', 'Rarity: Normal', `Waystone (Tier ${t})`, '--------', `Waystone Tier: ${t}`, '--------', 'Item Level: 80'].join('\n'), null), areaLevel: area })
    expect(matchItem2(own(5), w(2, 80)).visibility).toBe('Hide')
    expect(matchItem2(own(5), w(14, 80)).visibility).toBe('Show')
    expect(matchItem2(own(4), w(2, 80)).visibility).toBe('Show')
  })

  it('shows uniques at every strictness', () => {
    const u = { ...itemFacts2(['Item Class: Body Armours', 'Rarity: Unique', 'Garment', '--------', 'Item Level: 80', '--------', 'Unidentified'].join('\n'), null), areaLevel: 80 }
    for (let l = 0; l < 7; l++) expect(matchItem2(own(l), u).visibility).toBe('Show')
  })

  it('judges a real PoE 2 item with both filters', () => {
    const text = fixture('poe2/NormalItem.txt')
    const facts = { ...itemFacts2(text, null), areaLevel: 80 }
    const v = judge2(matchItem2(ns(3), facts), matchItem2(own(3), facts))
    expect(v.ns).toBeTruthy()
    expect(v.own).toBeTruthy()
  })
})

describe('PoE 2 shadow filter: sweep against NeverSink', () => {
  const samples = sweepSamples(lists)

  it('samples every group', () => {
    expect(samples.length).toBeGreaterThan(5000)
    for (const g of ['Currency', 'Omens', 'Uniques', 'Waystones', 'Uncut gems', 'Gold', 'Body Armours']) {
      expect(samples.some(s => s.group === g)).toBe(true)
    }
  })

  it('agrees with NeverSink on most items, and on the top currency', { timeout: 60_000 }, () => {
    const report: string[] = []
    for (const l of [1, 3, 5]) {
      const a = ns(l)
      const b = own(l)
      const judged = samples.map(sample => {
        const facts = { ...sample.facts, areaLevel: 80 }
        return { sample, verdict: judge2(matchItem2(a, facts), matchItem2(b, facts)) }
      })
      const same = judged.filter(j => !j.verdict.diff).length
      const rows = foldSweep(judged)
      const byKind: Record<string, number> = {}
      for (const r of rows) byKind[r.diff] = (byKind[r.diff] ?? 0) + 1
      report.push(`${LEVELS[l]}: ${same}/${judged.length} agree, rows ${JSON.stringify(byKind)}`)
      for (const name of ['Divine Orb', 'Mirror of Kalandra']) {
        const j = judged.find(x => x.sample.key === `item|${name}`)!
        expect(j.verdict.own).toBe('big')
        expect(j.verdict.ns).toBe('big')
      }
      expect(same / judged.length).toBeGreaterThan(0.5)
    }
    if (process.env.WOKE_SHADOW_REPORT) console.log(report.join('\n'))
  })
})

describe('PoE 2 shadow filter: live keys match the sweep', () => {
  it('gives a checked item the key its sweep sample has', () => {
    const keys = new Set(sweepSamples(lists).map(s => s.key))
    const check = (f: Parameters<typeof liveKey>[0]) => expect(keys.has(liveKey(f).key)).toBe(true)
    check(currency('Divine Orb'))
    check({ ...itemFacts2(['Item Class: Waystones', 'Rarity: Normal', 'Waystone (Tier 15)', '--------', 'Waystone Tier: 15'].join('\n'), null) })
    check(facts2({ name: 'Gold', baseType: 'Gold', rarity: 'Normal', stackSize: 1200 }))
    check(facts2({ name: 'Garment', baseType: 'Garment', rarity: 'Unique', itemClass: 'Body Armours' }))
    check(facts2({ name: 'Uncut Skill Gem', baseType: 'Uncut Skill Gem', rarity: 'Normal', gemLevel: 19 }))
    expect(liveKey(facts2({ name: 'x', baseType: 'Expert Plate', itemClass: 'Body Armours', rarity: 'Rare', itemLevel: 82 })).key).toBe('gear|Expert Plate|Rare|82')
  })
})

describe('PoE 2 shadow filter: the record', () => {
  const j = (key: string, diff: 'oursHides' | null) => ({ key, label: key, item: { name: key }, group: 'Currency', ns: 'small' as const, own: diff ? 'hidden' as const : 'small' as const, nsStep: 'currency|e', ownStep: 'currency|exhide', diff })

  it('counts each item once a minute, and the days played', () => {
    const s = defaultShadow()
    const t = Date.UTC(2026, 11, 1, 12)
    recordLive(s, j('Orb of Transmutation', 'oursHides'), 0.5, t)
    recordLive(s, j('Orb of Transmutation', 'oursHides'), 0.5, t + 1000)
    recordLive(s, j('Divine Orb', null), 100, t + 2000)
    expect(s.judged).toBe(2)
    expect(s.agreed).toBe(1)
    expect(s.live[0].key).toBe('Divine Orb')
    expect(s.days.length).toBe(1)
    expect(normalizeShadow(JSON.parse(JSON.stringify(s)))).toEqual(s)
  })

  it('unlocks Switch only after 7 days, nothing valuable hidden and no NeverSink-right row open', () => {
    const s = defaultShadow()
    const day = 24 * 60 * 60 * 1000
    for (let i = 0; i < 7; i++) recordLive(s, j(`Item ${i}`, null), null, Date.UTC(2026, 11, 1 + i, 12))
    expect(checklist(s, 1, () => false).ready).toBe(true)
    recordLive(s, j('Exalted Orb', 'oursHides'), 2, Date.UTC(2026, 11, 8, 12) + day)
    expect(checklist(s, 1, () => false).valuableHidden.count).toBe(1)
    setMark(s, 'Exalted Orb', 'ours')
    expect(checklist(s, 1, () => false).ready).toBe(true)
    setMark(s, 'Exalted Orb', 'ns')
    expect(checklist(s, 1, k => k === 'Exalted Orb').nsRightOpen.count).toBe(1)
    expect(checklist(s, 1, () => false).nsRightOpen.count).toBe(0)
  })
})
