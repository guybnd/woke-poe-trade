// The trade site stores a stat's number the way its own wording shows it: "#% reduced
// Effect of Shock on you" is 40, never -40, in both games (checked on the live sites
// 2026-12-23). `inverted` in stats.ndjson says that wording is the game's negated one,
// and an added mod, whose text is the site's wording, is sent as typed.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import type { ShippedStat, Stat, StatOrGroup } from '@/assets/data'
import { FIXTURES, fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest, type TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { addedModFrom, buildAddIndex } from '@/web/woke/price-insight/add-mod-search'
import { listingStatValue, pickAddedColumns } from '@/web/woke/price-insight/stat-columns'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
import { BETTER, describe as describeStat, storedInverted } from '../../../scripts/poe2-stat-build.mjs'
import { currentStat, forReleasedApps } from '../../../scripts/released-apps.mjs'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 0, useEn: false }
const ROOT = path.join(FIXTURES, '../..')
const json = (p: string) => JSON.parse(fs.readFileSync(path.join(ROOT, p), 'utf8'))
// The lines as older apps read them, and with this app's values.
const asShipped = (p: string): ShippedStat[] => fs.readFileSync(path.join(ROOT, 'renderer/public/data', p), 'utf8').split(/\r?\n/).filter(Boolean)
  .flatMap(l => { const s = JSON.parse(l) as StatOrGroup; return 'stats' in s ? s.stats : [s] })
const shipped = (p: string): Stat[] => asShipped(p).map(s => currentStat(s))

// Stats whose flag isn't what the site's wording says.
function wrongFlags (stats: Stat[], trade: Map<string, string>): string[] {
  const out = new Set<string>()
  for (const s of stats) {
    for (const id of Object.values(s.trade.ids).flat()) {
      const text = trade.get(id)?.replace(/\[(?:[^\]|]*\|)?([^\]]*)\]/g, '$1')
      if (!text || !s.matchers.some(m => m.string.replace(/\+#/g, '#').toLowerCase() === text.replace(/\+#/g, '#').toLowerCase())) continue
      if (storedInverted(s.matchers, text) !== Boolean(s.trade.inverted)) out.add(s.ref)
    }
  }
  return [...out].sort()
}

// What a search of the copy sends for this trade id: its own row, and an added mod with the same words.
function both (text: string, ref: string, id: string, n: number, wrap: (r: TradeRequest) => TradeRequest = r => r) {
  const out = createPresets(parseItem(text), OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  const read = (filters: ItemFilters, stats: FilterOrGroup[]) => wrap(createTradeRequest(filters, stats)).query.stats
    .flatMap(g => g.filters).filter(f => f.id === id)
    .map(f => ({ min: f.value?.min, max: f.value?.max }))[0]
  const rows = preset.stats.filter((s): s is StatFilter => !s.group).map(s => ({ ...s, disabled: false }))
  const own = read(preset.filters, rows)
  const mod = addedModFrom(buildAddIndex(Data.STATS_ITERATOR('')).find(e => e.ref === ref)!, 'explicit')
  mod.min = n
  return { own: own.min ?? own.max, added: read({ ...preset.filters, addedMods: [mod] }, []) }
}

function rowOf (text: string, id: string): StatFilter {
  const out = createPresets(parseItem(text), OPTS)
  return out.presets.find(p => p.id === out.active)!.stats.filter((s): s is StatFilter => !s.group).find(s => s.tradeId.includes(id))!
}

// The ends a check of the copy fills in for this trade id before anything is typed.
function defaults (text: string, id: string) {
  const row = rowOf(text, id)
  return { min: row.roll!.min, max: row.roll!.max }
}

// The range a check sends for this trade id with the default 10% slack.
function sent (text: string, id: string, wrap: (r: TradeRequest) => TradeRequest = r => r) {
  const out = createPresets(parseItem(text), { ...OPTS, searchStatRange: 10 })
  const preset = out.presets.find(p => p.id === out.active)!
  const row = preset.stats.filter((s): s is StatFilter => !s.group).find(s => s.tradeId.includes(id))!
  return wrap(createTradeRequest(preset.filters, [{ ...row, disabled: false }])).query.stats.flatMap(g => g.filters).find(f => f.id === id)!.value!
}
const letsIn = (v: { min?: number, max?: number }, n: number) => (v.min != null || v.max != null) && n >= (v.min ?? -Infinity) && n <= (v.max ?? Infinity)

// The added mod's column on a listing, and "yours".
function column (text: string, ref: string, listing: ListingItem) {
  const item = parseItem(text)
  const mod = addedModFrom(buildAddIndex(Data.STATS_ITERATOR('')).find(e => e.ref === ref)!, 'explicit')
  const col = pickAddedColumns({ addedMods: [mod] }, [], item)[0]
  return { yours: col.yours, listing: listingStatValue(listing, col, item.category) }
}

// A real listing's jewel, its mods under their headers as an advanced copy has them.
const CATACLYSM_EYE = 'Item Class: Jewels\nRarity: Rare\nCataclysm Eye\nViridian Jewel\n--------\nItem Level: 72\n--------\n{ Prefix Modifier "Evasive" (Tier: 1) }\n14(14-18)% increased Evasion Rating\n{ Suffix Modifier "of Venom" (Tier: 1) }\n18(16-20)% increased Damage with Poison\n{ Suffix Modifier "of the Stormdweller" (Tier: 1) }\n30(30-35)% reduced Effect of Shock on you\n--------\nPlace into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.\n'
const boots = (mod: string) => `Item Class: Boots\nRarity: Rare\nWoe Loop\nTwo-Toned Boots\n--------\nItem Level: 84\n--------\n{ Suffix Modifier "of Testing" (Tier: 1) }\n${mod}\n`

// Apps up to 1.330.46 download these files too, and turn an added mod's number round
// when its stat is flagged. A stat that wasn't flagged when they were released stays
// as it was for them, with this app's values under `now`.
describe('stats older apps read', () => {
  it.each([
    ['en/stats.ndjson', 54, () => new Map((json('scripts/trade-baseline/stats.json') as Array<{ id: string, text: string }>).map(e => [e.id, e.text] as const))],
    ['poe2/en/stats.ndjson', 23, () => new Map(json('testing/fixtures/poe2-trade2/stats.json') as Array<[string, string]>)]
  ])('%s keeps the flags they were released with', (file, count, trade) => {
    const kept = asShipped(file).filter(s => s.now)
    expect(kept).toHaveLength(count)
    expect(kept.filter(s => s.trade.inverted || !s.now!.inverted).map(s => s.ref)).toEqual([])
    expect(wrongFlags(asShipped(file), trade())).toEqual(kept.map(s => s.ref).sort())
  })
  it('a data build keeps them, and a stat that turns later too', () => {
    const line = (ref: string, better: number, inverted?: true) => ({ ref, better, matchers: [{ string: ref }], trade: { ids: { explicit: ['explicit.stat_1'] }, ...(inverted && { inverted }) } })
    const before = [line('#% reduced A', 1), { ...line('#% reduced B', 1), now: { better: -1, inverted: true } }, line('#% reduced C', -1, true), line('#% increased D', 1)]
    const built = [line('#% reduced A', -1, true), line('#% reduced B', -1, true), line('#% reduced C', -1, true), line('#% increased D', -1), line('#% reduced E', -1, true)]
    const out = forReleasedApps(built, before)
    expect(out.slice(0, 2)).toEqual([{ ...before[0], now: { better: -1, inverted: true } }, before[1]])
    expect(out.slice(2)).toEqual(built.slice(2))
    expect(out.map((s: ShippedStat) => currentStat(s))).toEqual(built)
  })
  it('a wording a later build adds is found by both', () => {
    const ids = { explicit: ['explicit.stat_1'] }
    const was = { ref: 'x', better: 1, matchers: [{ string: '#% slower X', negate: true }, { string: '#% faster X', negate: true }], trade: { ids }, now: { better: -1, inverted: true } }
    const built = { ref: 'x', better: -1, matchers: [{ string: '#% slower X' }, { string: '#% faster X', negate: true }, { string: 'X is instant' }], trade: { ids, inverted: true } }
    const [line] = forReleasedApps([built], [was])
    expect(line.matchers).toEqual([...was.matchers, { string: 'X is instant' }])
    expect(currentStat(line)).toEqual(built)
  })
})

describe('PoE 1: the number the trade site stores', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('every stat is flagged by the site\'s own wording', () => {
    const trade = new Map((json('scripts/trade-baseline/stats.json') as Array<{ id: string, text: string }>).map(e => [e.id, e.text]))
    expect(wrongFlags(shipped('en/stats.ndjson'), trade)).toEqual([])
  })
  it('a stat reads the same by name and by wording', () => {
    const ref = 'Herald of Ash has #% reduced Reservation'
    const stat = Data.STAT_BY_REF_V2(ref) as Stat
    expect(stat).toEqual(Data.STAT_BY_MATCH_STR_V2(ref))
    expect(stat).toMatchObject({ better: -1, trade: { inverted: true } })
    expect(stat).not.toHaveProperty('now')
  })
  it('"30% reduced Effect of Shock on you": item row and added mod ask for 30', () => {
    const { own, added } = both(CATACLYSM_EYE, '#% reduced Effect of Shock on you', 'explicit.stat_3801067695', 30)
    expect(own).toBe(30)
    expect(added).toEqual({ min: 30, max: undefined })
  })
  it('"Herald of Ash has 20% reduced Reservation", a stat older apps read another way: both ask for 20', () => {
    const { own, added } = both(boots('Herald of Ash has 20% reduced Reservation'), 'Herald of Ash has #% reduced Reservation', 'explicit.stat_2328234364', 20)
    expect(own).toBe(20)
    expect(added).toEqual({ min: 20, max: undefined })
  })
  it('"10% increased Action Speed": both ask for 10', () => {
    const { own, added } = both(boots('10% increased Action Speed'), '#% increased Action Speed', 'explicit.stat_2878959938', 10)
    expect(own).toBe(10)
    expect(added).toEqual({ min: 10, max: undefined })
  })
  it('"10% reduced Physical Damage taken over time": the item row asks for 10', () => {
    expect(both(boots('10% reduced Physical Damage taken over time'), '#% reduced Physical Damage taken over time', 'explicit.stat_511024200', 10).own).toBe(10)
  })
  // [the line, its trade id, the number that must still be let in: a better roll or tier, as the site stores it]
  it.each([
    ['33(30-35)% reduced Bleed Duration on you', 'explicit.stat_1692879867', -40],
    ['-30(-35--25) Physical Damage taken from Attack Hits', 'explicit.stat_3441651621', -35],
    ['-7(-8--6) to Total Mana Cost of Skills', 'explicit.stat_3736589033', -9],
    ['Items and Gems have 12(11-15)% reduced Attribute Requirements', 'explicit.stat_752930724', -15],
    ['Hits have 20(17-25)% reduced Critical Strike Chance against you', 'explicit.stat_4270096386', -25],
    ['20(17-25)% reduced Effect of Non-Damaging Ailments on you', 'explicit.stat_1519474779', -25],
    ['Non-Aura Vaal Skills require 20% reduced Souls Per Use', 'explicit.stat_3533432197', 40],
    ['Herald of Ash has 20(15-25)% reduced Reservation', 'explicit.stat_2328234364', 25]
  ])('"%s" lets better rolls in', (mod, id, best) => {
    expect(letsIn(sent(boots(mod), id), best)).toBe(true)
  })
  it('the added mod\'s column shows a "reduced" number as positive', () => {
    const listing = { explicitMods: ['30% reduced Effect of Shock on you'] } as unknown as ListingItem
    expect(column(CATACLYSM_EYE, '#% reduced Effect of Shock on you', listing)).toEqual({ yours: 30, listing: 30 })
  })
})

describe('PoE 2: the number the trade site stores', () => {
  const WAYSTONE = 'poe2/RareWaystoneT15Corrupted.txt'
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER) })
  afterAll(async () => { useGameReader(null); Data.useGameData('poe1'); await Data.init('en') })

  it('every stat is flagged by the site\'s own wording', () => {
    expect(wrongFlags(shipped('poe2/en/stats.ndjson'), new Map(json('testing/fixtures/poe2-trade2/stats.json')))).toEqual([])
  })
  it('a waystone\'s "40% less Recovery Rate" and "32% reduced Flask Charges" ask for 40 and 32', () => {
    const recovery = both(fixture(WAYSTONE), 'Players have #% less Recovery Rate of Life and Energy Shield', 'explicit.stat_4181072906', 40, toPoe2Request)
    expect(recovery).toEqual({ own: 40, added: { min: 40, max: undefined } })
    const flask = both(fixture(WAYSTONE), 'Players gain #% reduced Flask Charges', 'explicit.stat_2549889921', 32, toPoe2Request)
    expect(flask).toEqual({ own: 32, added: { min: 32, max: undefined } })
  })
  it('"20% reduced Flask Charges used": both ask for 20', () => {
    const belt = boots('20% reduced Flask Charges used').replace('Class: Boots', 'Class: Belts').replace('Two-Toned Boots', 'Heavy Belt')
    expect(both(belt, '#% reduced Flask Charges used', 'explicit.stat_644456512', 20, toPoe2Request)).toEqual({ own: 20, added: { min: 20, max: undefined } })
  })
  it('the added mod\'s column shows a listing\'s "less" number as positive', () => {
    const listing = (json('testing/fixtures/poe2-trade2/listings-properties.json') as Array<ListingItem & { name: string }>).find(l => l.name === 'Secluded Choice')!
    expect(column(fixture(WAYSTONE), 'Players have #% less Recovery Rate of Life and Energy Shield', listing)).toEqual({ yours: 40, listing: 40 })
  })

  // Directions on purpose the other way: a "you take more" line is worse the higher it
  // is, and PoE 2's Cold Exposure line counts up ("lowering ... by 20%").
  const OWN_WAY = new Set(['#% increased Block chance', '#% increased Merchant Prices', 'Inflict Cold Exposure on Hit',
    'Deferring Favours at Ritual Altars in Map costs #% increased Tribute', 'Rerolling Favours at Ritual Altars in Map costs #% increased Tribute',
    'You take #% of damage from Blocked Hits'])
  it('a stat PoE 1 has too is sought in the same direction', () => {
    const key = (id: string) => id.split('.').pop()!
    const one = new Map(shipped('en/stats.ndjson').flatMap(s => Object.values(s.trade.ids).flat().map(id => [key(id), s.better] as const)))
    const other = shipped('poe2/en/stats.ndjson').filter(s => !OWN_WAY.has(s.ref) &&
      Object.values(s.trade.ids).flat().some(id => one.has(key(id)) && one.get(key(id)) !== s.better))
    expect(other.map(s => s.ref)).toEqual([])
  })
  it.each([
    ['30(28-30)% reduced effect of Curses on you', 'explicit.stat_3407849389', 'Helmets', 'Iron Crown'],
    ['30(30-35)% reduced effect of Shock on you', 'explicit.stat_3801067695', 'Boots', 'Rawhide Boots'],
    ['20(18-20)% reduced Flask Charges used', 'explicit.stat_644456512', 'Belts', 'Heavy Belt'],
    ['58(56-60)% reduced Poison Duration on you', 'explicit.stat_3301100256', 'Boots', 'Rawhide Boots'],
    ['15(10-20)% faster Curse Activation', 'explicit.stat_1104825894', 'Rings', 'Sapphire Ring']
  ])('"%s" is searched as at least that much', (mod, id, cls, base) => {
    const { min, max } = defaults(boots(mod).replace('Class: Boots', `Class: ${cls}`).replace('Two-Toned Boots', base), id)
    expect(min).toBeGreaterThan(0)
    expect(max).toBeUndefined()
  })
  // The game's own entry for curse_delay_+%: a delay, so "faster" is the negated wording.
  it('"faster Curse Activation" keeps its word on the row', () => {
    const built = (describeStat({
      ids: ['curse_delay_+%'],
      English: [
        { condition: [{ min: 1 }], format: ['#'], index_handlers: [[]], string: '{0}% slower [Curse] Activation' },
        { condition: [{ max: -1 }], format: ['#'], index_handlers: [['negate']], string: '{0}% faster [Curse] Activation' }
      ]
    }) as unknown as Pick<Stat, 'matchers'>).matchers
    expect(built).toEqual([{ string: '#% slower Curse Activation' }, { string: '#% faster Curse Activation', negate: true }])
    expect(shipped('poe2/en/stats.ndjson').find(s => s.ref === '#% faster Curse Activation')!.matchers).toEqual(built)
    const ring = boots('15(10-20)% faster Curse Activation').replace('Class: Boots', 'Class: Rings').replace('Two-Toned Boots', 'Sapphire Ring')
    expect(rowOf(ring, 'explicit.stat_1104825894').text).toBe('#% faster Curse Activation')
  })
  it.each([
    ['Hits have 20(17-25)% reduced Critical Hit Chance against you', 'explicit.stat_4270096386', -25],
    ['-12(-14--10) Physical Damage taken from Attack Hits', 'explicit.stat_3441651621', -20],
    ['Equipment and Skill Gems have 12(10-15)% reduced Attribute Requirements', 'explicit.stat_752930724', -15],
    ['Enemies in your Storms have -20(-25--15)% to all Elemental Resistances', 'explicit.stat_1427421137', -25],
    ['Enemies in your Presence are Slowed by 20(15-25)%', 'explicit.stat_219621047', 25]
  ])('"%s" lets better rolls in', (mod, id, best) => {
    expect(letsIn(sent(boots(mod).replace('Two-Toned Boots', 'Rawhide Boots'), id, toPoe2Request), best)).toBe(true)
  })
  // The build's list and the shipped file are two places: they must say the same.
  it('the shipped directions are the data build\'s', () => {
    const stats = shipped('poe2/en/stats.ndjson')
    const wrong = [...BETTER].flatMap(([hash, better]) => stats
      .filter(s => Object.values(s.trade.ids).flat().some(id => id.split('_').pop() === String(hash)) && s.better !== better)
      .map(s => s.ref))
    expect(wrong).toEqual([])
  })
  it('a waystone\'s "less Recovery Rate" and "reduced Flask Charges" are searched as at least that much', () => {
    for (const id of ['explicit.stat_4181072906', 'explicit.stat_2549889921']) {
      const { min, max } = defaults(fixture(WAYSTONE), id)
      expect(min).toBeGreaterThan(0)
      expect(max).toBeUndefined()
    }
  })
})
