// Guy's Boss runs polish picks (2026-12-20), PoE 1 and PoE 2 (here in poe2/
// so it may read PoE 2's boss table): the Drops tab's notes as chips
// (b1), a glyph per chance source (b2), the Luck check bar (b3), the
// settable Run time / Fragments a kill steps (b4) and kill icons (b5).
import { describe, expect, it } from 'vitest'
import { BOSSES } from '@/web/woke/boss-runs/bosses'
import { OWN_RATE_KILLS, evaluateBoss, priceResolver } from '@/web/woke/boss-runs/calc'
import type { BossResult } from '@/web/woke/boss-runs/calc'
import { dropNotes, killIcons, luckBar, rateCue, stepFrags, stepRunTime, SWINGY_AT } from '@/web/woke/boss-runs/notes'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { Poe2Uniques } from '@/assets/data/poe2/wiki'
import type { Poe2UniqueFile } from '@/assets/data/poe2/wiki'
import { buildPoe2Bosses } from '@/web/woke/boss-runs/poe2/bosses'
import { emptyBossPrefs } from '@/web/woke/boss-runs/game-prefs'

// PoE 2's real pinnacle table, from the shipped wiki data.
const POE2_BOSSES = buildPoe2Bosses(new Poe2Uniques(JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/uniques.json'), 'utf8')) as Poe2UniqueFile))

const result = (over: Partial<BossResult> = {}, boss = BOSSES.find(b => b.source)!): BossResult => ({
  boss,
  entry: 100,
  entryMissing: [],
  loot: 200,
  profit: 100,
  perHour: 1000,
  runSeconds: 220,
  drops: [],
  unpriced: 0,
  varies: [],
  unrated: 0,
  estimated: 0,
  hasRates: true,
  ready: true,
  kills: 4,
  myLoot: null,
  excluded: 0,
  ...over
})
const opts = { poe2: false, plannedRuns: 0, estimateLabel: "estimated from the uber's pool" }

describe('drop notes as chips (b1)', () => {
  it('shows only the rates chip when nothing else applies', () => {
    const n = dropNotes(result(), opts)
    expect(n.map(x => x.key)).toEqual(['rates'])
    expect(n[0].text).toBe(`community · 4/${OWN_RATE_KILLS} mine`)
    expect(n[0].tip).toContain(`after ${OWN_RATE_KILLS} logged kills`)
  })

  it('turns every sentence into a short chip, the sentence in its tip', () => {
    const n = dropNotes(result({ estimated: 1, excluded: 1, unpriced: 1, varies: ['Dawnbreaker'], unrated: 2, entryMissing: ['Some Fragment'] }), { ...opts, plannedRuns: 50 })
    expect(n.map(x => x.key)).toEqual(['rates', 'estimate', 'out', 'unrated', 'unpriced', 'varies', 'entry'])
    const by = Object.fromEntries(n.map(x => [x.key, x]))
    expect(by.estimate.text).toBe('1 estimate')
    expect(by.estimate.tip).toContain('~ is an estimated chance')
    expect(by.out.tip).toBe('1 drop left out of the loot (rarer than 1 in 50 runs, or switched off).')
    expect(by.unpriced.tip).toBe('1 drop has no price yet and counts as 0.')
    expect(by.varies.tip).toContain('Unidentified Dawnbreaker')
    expect(by.varies.act?.id).toBe('checkTrade')
    expect(by.entry.act?.id).toBe('freeEntry')
    for (const x of n) {
      // Short chips, hover text within the help-format limit, no em dashes.
      expect(x.text.length).toBeLessThanOrEqual(24)
      expect(x.tip.length).toBeLessThanOrEqual(150)
      expect(x.tip).not.toContain('\u2014')
      expect(x.text).not.toContain('Dawnbreaker')
    }
  })

  it('says your own rates once you have enough kills', () => {
    const n = dropNotes(result({ kills: OWN_RATE_KILLS }), opts)
    expect(n[0]).toMatchObject({ key: 'rates', icon: 'fas fa-user' })
  })

  it('PoE 2: a real pinnacle boss gets the same chips, never Check on trade', () => {
    const boss = POE2_BOSSES.find(b => b.drops.length && b.estimates)!
    const r = evaluateBoss(boss, emptyBossPrefs(), priceResolver([]))
    const n = dropNotes(r, { ...opts, poe2: true, estimateLabel: boss.estimateSource!.label })
    const keys = n.map(x => x.key)
    expect(keys).toContain('rates')
    expect(keys).toContain('estimate')
    expect(n.find(x => x.key === 'rates')!.tip).toContain('poe2wiki')
    for (const x of n) expect(x.tip.length).toBeLessThanOrEqual(150)
    const varies = dropNotes({ ...r, varies: [boss.drops[0].name] }, { ...opts, poe2: true }).find(x => x.key === 'varies')!
    expect(varies.act).toBeUndefined()
    expect(dropNotes({ ...r, unpriced: 2 }, opts).find(x => x.key === 'unpriced')!.tip).toBe('2 drops have no price yet and count as 0.')
  })

  it('clips a long list of names in the tip', () => {
    const many = Array.from({ length: 12 }, (_, i) => `Unique Number ${i}`)
    const tip = dropNotes(result({ varies: many }), opts).find(x => x.key === 'varies')!.tip
    expect(tip.length).toBeLessThanOrEqual(150)
  })
})

describe('chance source glyphs (b2)', () => {
  it('gives each source its glyph, colour and words', () => {
    expect(rateCue('custom')).toMatchObject({ icon: 'fas fa-user', tone: 'gold' })
    expect(rateCue('community')).toMatchObject({ icon: 'fas fa-users', tone: 'dim' })
    expect(rateCue('estimate')).toMatchObject({ glyph: '~', tone: 'warn' })
    expect(rateCue('none')).toMatchObject({ glyph: '?', tone: 'faint' })
    expect(rateCue('mine').words).toContain('logged kills')
  })
})

describe('luck bar (b3)', () => {
  it('is Swingy from 40% up, Steady below, the advice in the tip', () => {
    expect(SWINGY_AT).toBe(0.4)
    const hot = luckBar(0.62)
    expect(hot).toMatchObject({ swingy: true, word: 'Swingy' })
    expect(hot.tip).toBe('Swingy: 62% of the value is one drop. Plan for many runs.')
    const calm = luckBar(0.2)
    expect(calm).toMatchObject({ swingy: false, word: 'Steady' })
    expect(luckBar(1.4).share).toBe(1)
    expect(luckBar(-1).share).toBe(0)
  })
})

describe('settable hero cells (b4)', () => {
  it('steps the run time by 10 seconds, never under 10', () => {
    expect(stepRunTime(220, 1)).toBe(230)
    expect(stepRunTime(220, -1)).toBe(210)
    expect(stepRunTime(225, 1)).toBe(230)
    expect(stepRunTime(225, -1)).toBe(220)
    expect(stepRunTime(10, -1)).toBe(10)
  })
  it('steps fragments a kill by half, 0.5 to 20', () => {
    expect(stepFrags(3, 1)).toBe(3.5)
    expect(stepFrags(3.2, -1)).toBe(2.7)
    expect(stepFrags(0.5, -1)).toBe(0.5)
    expect(stepFrags(20, 1)).toBe(20)
  })
})

describe('kill icons (b5)', () => {
  it('one icon per drop with its count, PoE 1 and PoE 2 drops alike', () => {
    expect(killIcons({ ts: 1, drops: [{ name: 'Forbidden Flame', qty: 1 }, { name: 'Dawnbreaker', qty: 2 }] }))
      .toEqual([{ name: 'Forbidden Flame', variant: undefined, qty: 1 }, { name: 'Dawnbreaker', variant: undefined, qty: 2 }])
    expect(killIcons({ ts: 1, drops: [{ name: 'Devouring Fragment', qty: 1 }, { name: 'Devouring Fragment', qty: 2 }] }))
      .toEqual([{ name: 'Devouring Fragment', variant: undefined, qty: 3 }])
    const poe2 = POE2_BOSSES.find(b => b.drops.length)!
    const name = poe2.drops[0].name
    expect(killIcons({ ts: 1, drops: [{ name, qty: 1 }] })).toEqual([{ name, variant: undefined, qty: 1 }])
    expect(killIcons({ ts: 1, drops: [] })).toEqual([])
  })
})
