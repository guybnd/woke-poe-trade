// Net worth (PoE 1): Magebloods, Forbidden jewels and the like are priced by
// a mod, so each kind has its own line, and what came or went is booked at its
// own price. Reads and prices saved when all kinds shared one line still match.
import { beforeAll, describe, it, expect, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { ref } from 'vue'
import { loadGameData } from '../helpers/game-data'
import { covensByName, covensByQuery } from '../helpers/covens-mod-keyed'

vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(234.4),
    findPriceByQuery: (q: { ns: string, name: string, variant?: string }) => {
      const r = covensByQuery(q)
      return r ? { ...r, url: 'https://poe.ninja/poe1/economy/covens/unique-jewels/x' } : null
    },
    findPricesByName: (ns: string, name: string) => covensByName(ns, name)
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: (base: string) => base === 'Heavy Belt' ? 'Mageblood' : null }))
vi.mock('@/web/woke/shared/rate-time-now', () => ({ rateTime: () => 'all' }))
vi.mock('@/web/woke/net-worth/inflation-now', () => ({ inflationNow: () => false }))
vi.mock('@/web/woke/shared/map-history', async (orig) => ({ ...(await orig<object>()), readMapDay: async () => [], RECENT_MAPS_KEY: 'recent-maps' }))
vi.mock('@/web/woke/ui/layer', () => ({ toast: () => {} }))
const docs = new Map<string, unknown>()
let cache: unknown = null
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, args: { key?: string, value?: unknown }) => {
    if (op === 'doc-get' || op === 'doc-get-strict') return JSON.parse(JSON.stringify(docs.get(args.key!) ?? null))
    if (op === 'doc-put') { docs.set(args.key!, JSON.parse(JSON.stringify(args.value))); return true }
    if (op === 'stash-cache') return cache
    if (op === 'game-log-range') return { path: null, lines: [] }
    return null
  }
}))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')
const { valueStash, baselineOf, diffStash, itemKey, kindBaseline, kindPrefs } = await import('@/web/woke/net-worth/valuation')

const mb = (n: number) => ({
  name: 'Mageblood',
  typeLine: 'Heavy Belt',
  baseType: 'Heavy Belt',
  frame: 3,
  stack: 1,
  icon: '',
  mods: ['+30 to Strength', `Leftmost ${n} Magic Utility Flasks constantly apply their Flask Effects to you`]
})
const flame = (notable: string) => ({
  name: 'Forbidden Flame',
  typeLine: 'Crimson Jewel',
  baseType: 'Crimson Jewel',
  frame: 3,
  stack: 1,
  icon: '',
  mods: [`Allocates ${notable} if you have the matching modifier on Forbidden Flesh`]
})
const read = (...items: Array<ReturnType<typeof mb>>) => valueStash([{ id: 't', name: 'Gear', items } as never], ninjaPriceOf())

describe('Net worth: what came and went, uniques priced by a mod', () => {
  it('totals are right', () => {
    expect(read(mb(2), mb(5)).chaos).toBe(11720 + 553770)
  })
  it('a 5-flask Mageblood added beside a 2-flask one is worth its own price', () => {
    const d = diffStash(baselineOf(read(mb(2))), read(mb(2), mb(5)), 2)
    expect(d.netChaos).toBe(553770)
  })
  it('selling the 2-flask one beside a 5-flask one is not a 5-flask loss', () => {
    const d = diffStash(baselineOf(read(mb(5), mb(2))), read(mb(5)), 2)
    expect(d.netChaos).toBe(-11720)
  })
  it('selling a 128,920c Forbidden Flame beside a 97.5c one', () => {
    const d = diffStash(baselineOf(read(flame('Chieftain'), flame('Unnatural Strength'))), read(flame('Chieftain')), 2)
    expect(d.netChaos).toBe(-128920)
  })
  it('a thin market hold compares a Mageblood with its own kind', () => {
    // The last read had a 2-flask one; a 5-flask one with a gappy week comes in.
    const priceOf = ninjaPriceOf()
    const thin = Object.assign((i: never) => { const p = priceOf(i); return p ? { ...p, thin: true } : null }, { identify: priceOf.identify })
    const tab = (...items: unknown[]) => [{ id: 't', name: 'Gear', items }] as never
    const before = baselineOf(valueStash(tab(mb(2)), thin as never, undefined, { before: null, now: 1 }))
    expect(valueStash(tab(mb(5)), thin as never, undefined, { before, now: 2 }).chaos).toBe(553770)
  })
})

// What the version before kinds had their own keys saved for the same stash:
// one line per unique, at the first one's price.
function oldBaseline (...items: Array<ReturnType<typeof mb>>) {
  const out: Record<string, { name: string, icon: string, count: number, unitChaos: number, cat?: 'gear', ref?: number, heldSince?: number }> =
    Object.fromEntries(['\u0000v2', '\u0000v3', '\u0000v4', '\u0000v5'].map(k => [k, { name: '', icon: '', count: 0, unitChaos: 0 }]))
  for (const i of items) {
    const key = `${i.name} ${i.typeLine}`
    const had = out[key]
    const unit = had?.unitChaos ?? read(i).chaos
    out[key] = { name: i.name, icon: '', count: (had?.count ?? 0) + 1, unitChaos: unit, cat: 'gear', ref: unit }
  }
  return out
}

describe('Net worth: a last read saved before each kind had its own line', () => {
  it('the same stash is neither sold nor bought', () => {
    const stash = [mb(2), mb(5), flame('Chieftain'), flame('Unnatural Strength')]
    const d = diffStash(oldBaseline(...stash), read(...stash), 2)
    expect(d).toMatchObject({ added: [], removed: [], netChaos: 0 })
  })
  it('one that came in since is the only gain, one that left the only loss', () => {
    const d = diffStash(oldBaseline(mb(2)), read(mb(2), mb(5)), 2)
    expect(d.added.map(l => [l.name, l.count, l.chaos])).toEqual([['Mageblood (5 Flasks)', 1, 553770]])
    expect(d.removed).toEqual([])
    const e = diffStash(oldBaseline(mb(2), mb(5)), read(mb(5)), 2)
    expect(e.added).toEqual([])
    expect(e.removed.map(l => l.count)).toEqual([1])
  })
  it('ones you left out stay out of the change', () => {
    const key = 'Mageblood Heavy Belt'
    const prefs = kindPrefs({ prices: {}, ignored: [key] }, [mb(2)])
    const v = valueStash([{ id: 't', name: 'Gear', items: [mb(2)] } as never], ninjaPriceOf(), prefs)
    expect(v.chaos).toBe(0)
    // Two then, one now: nothing is booked for the one that went.
    expect(diffStash(oldBaseline(mb(2), mb(2)), v, 2)).toMatchObject({ added: [], removed: [], netChaos: 0 })
  })
  it('a held price stays held when only one kind is there', () => {
    const before = oldBaseline(mb(2))
    before['Mageblood Heavy Belt'].heldSince = 5
    expect(kindBaseline(before, [mb(2)])![itemKey(mb(2))]).toMatchObject({ heldSince: 5, unitChaos: 11720 })
    // Two kinds: it can't be told whose price it was.
    expect(kindBaseline(before, [mb(2), mb(5)])![itemKey(mb(5))]).toBeUndefined()
  })
})

describe('Net worth: an unidentified Mageblood', () => {
  it('identifying it is not profit', () => {
    const unid = { ...mb(5), name: '', mods: ['+30 to Strength'] }
    const d = diffStash(baselineOf(read(unid)), read(mb(5)), 2)
    expect(d).toMatchObject({ added: [], removed: [], netChaos: 0 })
    expect(d.unpricedOut).toBeUndefined()
  })
})

describe('Net worth: your price and leave out on a unique priced by a mod', () => {
  const KEY = 'Mageblood Heavy Belt'
  it('counts for its own kind only', () => {
    const v = valueStash([{ id: 't', name: 'Gear', items: [mb(2), mb(5)] } as never], ninjaPriceOf(), { prices: { [itemKey(mb(2))]: 9000 }, ignored: [] })
    expect(v.chaos).toBe(9000 + 553770)
  })
  it('one saved for every kind carries over to those held, once', () => {
    const saved = { prices: { [KEY]: 9000, 'Headhunter Leather Belt': 7 }, ignored: ['Forbidden Flame Crimson Jewel'] }
    const p = kindPrefs(saved, [mb(2), flame('Chieftain')])
    expect(p.prices).toEqual({ ...saved.prices, [itemKey(mb(2))]: 9000 })
    expect(p.ignored).toContain(itemKey(flame('Chieftain')))
    // A kind that comes in later, or one you take yours back on, keeps poe.ninja's.
    const cleared = { ...p, prices: saved.prices }
    expect(kindPrefs(cleared, [mb(2), mb(5)])).toBe(cleared)
  })
  it('waits for the first one while none is held', () => {
    const p = kindPrefs({ prices: { [KEY]: 9000 }, ignored: [] }, [])
    expect(p).toMatchObject({ prices: { [KEY]: 9000 }, kindsLeft: [KEY] })
    expect(kindPrefs(p, [mb(5)])).toMatchObject({ prices: { [itemKey(mb(5))]: 9000 }, kindsLeft: [] })
  })
})

describe('Net worth: the first read after the update, over the files the old version saved', () => {
  it('books nothing, keeps every saved point, and carries your price over', async () => {
    const stash = [mb(2), mb(5), flame('Unnatural Strength')]
    const day = '2026-12-20'
    const point = { at: 1000, chaos: 50000, divine: 234.4, byCategory: { currency: 0, fragments: 0, cards: 0, gear: 50000, other: 0 }, netChaos: 12, top: ['Mageblood'] }
    docs.set('L', { days: { [day]: { at: 1000, chaos: 50000, divine: 234.4, byCategory: point.byCategory } }, today: { day, points: [{ at: 1000, chaos: 50000 }] }, countedReadAt: 1000, lastDiff: null })
    docs.set('L-ledger', { points: [point], diffs: [], tabChaos: { prev: {}, last: {} } })
    docs.set('L-prices', { prices: { 'Forbidden Flame Crimson Jewel': 100000 }, ignored: [], unidKeys: true })
    docs.set('L-baseline', oldBaseline(...stash))
    docs.set('L-baseline-tabs', 't')
    cache = { league: 'L', account: 'a', tabs: [{ id: 't', name: 'Gear', colour: null, readAt: 5000, items: stash }] }
    const { ledgerKey } = await import('@/web/woke/net-worth/glance')
    expect(ledgerKey('L')).toBe('L-ledger')
    const store = await import('@/web/woke/net-worth/store')
    store.setLeague('L')
    store.onStatus({ league: 'L', running: false, lastReadAt: 5000 } as never)
    // The read counted and its own last read saved.
    await vi.waitFor(() => { expect(Object.keys(docs.get('L-baseline') as object)).toContain(itemKey(mb(5))) })
    const h = docs.get('L') as { days: Record<string, { chaos: number }>, lastDiff: { netChaos: number, added: unknown[], removed: unknown[] } }
    expect(h.lastDiff).toMatchObject({ netChaos: 0, added: [], removed: [] })
    expect(h.days[day].chaos).toBe(50000)
    const led = docs.get('L-ledger') as { points: Array<{ at: number, chaos: number, netChaos: number }> }
    expect(led.points.map(p => [p.at, p.chaos, p.netChaos])).toEqual([[1000, 50000, 12], [5000, 11720 + 553770 + 100000, 0]])
  })
})

describe('sales, runs and tooltips of a unique priced by a mod', () => {
  beforeAll(loadGameData)
  const sale = (m: ReturnType<typeof mb>) => ({ id: 's', at: 5, name: m.name, typeLine: m.typeLine, baseType: m.baseType, frameType: 3, icon: '', stack: 1, price: { amount: 1, currency: 'divine' }, tip: { implicitMods: [m.mods[0]], explicitMods: m.mods.slice(1) } })
  it('a sale takes its own kind out of the changes, and the one line older changes have', async () => {
    const { withoutSold } = await import('@/web/woke/net-worth/sales')
    const line = (key: string) => ({ key, count: 1, chaos: 10, dir: 'remove' as const })
    expect(withoutSold([line(itemKey(mb(2))), line(itemKey(mb(5)))], [sale(mb(2))])).toEqual([line(itemKey(mb(5)))])
    expect(withoutSold([line('Mageblood Heavy Belt')], [sale(mb(2))])).toEqual([])
  })
  it('one held for a run before the update is still seen coming in', async () => {
    const { heldLeft } = await import('@/web/woke/net-worth/faustus')
    const held = { id: 'h', key: 'Forbidden Flame Crimson Jewel', name: 'Forbidden Flame', icon: '', count: 1, unitChaos: 97.5, at: 1, tallyAdded: 0 }
    const run = { startAt: 0, held: [held], tally: { [itemKey(flame('Chieftain'))]: { added: 1 } } }
    expect(heldLeft(run, [], []).rows[0]).toMatchObject({ left: 0, stashed: 1 })
  })
  it('one held before the update and one after: a single arrival takes only its own', async () => {
    const { heldLeft } = await import('@/web/woke/net-worth/faustus')
    const held = (id: string, key: string) => ({ id, key, name: 'Forbidden Flame', icon: '', count: 1, unitChaos: 97.5, at: 1, tallyAdded: 0 })
    const before = held('before', 'Forbidden Flame Crimson Jewel')
    const after = held('after', itemKey(flame('Unnatural Strength')))
    const left = (tally: Record<string, { added: number }>) => heldLeft({ startAt: 0, held: [before, after], tally }, [], []).rows.map(r => [r.item.id, r.left])
    expect(left({ [after.key]: { added: 1 } })).toEqual([['before', 1], ['after', 0]])
    expect(left({ [itemKey(flame('Chieftain'))]: { added: 1 } })).toEqual([['before', 0], ['after', 1]])
    expect(left({ [after.key]: { added: 2 } })).toEqual([['before', 0], ['after', 0]])
  })
  it('a copied one is keyed as the stash keys it', async () => {
    const { parseClipboard } = await import('@/parser')
    const { stashLike } = await import('@/web/woke/net-worth/run-hold')
    const copy = (file: string) => stashLike(parseClipboard(readFileSync(join(__dirname, '../../../testing/fixtures/items', file), 'utf8'))._unsafeUnwrap())
    expect(itemKey(copy('unique-mageblood-4-flasks.txt'))).toBe(itemKey(mb(4)))
    expect(itemKey(copy('unique-forbidden-flame-unnatural-strength.txt'))).toBe(itemKey(flame('Unnatural Strength')))
    expect(itemKey(copy('unique-grand-spectrum-endurance.txt'))).toBe('Grand Spectrum Crimson Jewel|Endurance')
  })
  it('the label goes back to the unique for its tooltip', async () => {
    const { plainItemName } = await import('@/web/woke/net-worth/tips')
    for (const l of read(mb(5), flame('Unnatural Strength')).lines) expect(plainItemName(l.name)).toBe(l.tipName)
    expect(plainItemName('Screams of the Desiccated (Gloom, Impenetrable)')).toBe('Screams of the Desiccated')
  })
})

describe('PoE 2', () => {
  it('its Mageblood (legacies, no flask count) and its Net worth key are as they were', async () => {
    // A real one, testing/fixtures/pob-poe2/Hollow Form Monk.xml.
    const belt = { name: 'Mageblood', typeLine: 'Utility Belt', baseType: 'Utility Belt', frameType: 3, icon: '' }
    const mods = ['Legacy of Gold', 'Legacy of Silver', 'Legacy of Gold', 'Legacy of Quicksilver']
    const { saleKey } = await import('@/web/woke/net-worth/sales')
    expect(saleKey({ ...belt, id: 's', at: 1, stack: 1, price: { amount: 1, currency: 'divine' }, tip: { explicitMods: mods } })).toBe('Mageblood Utility Belt')
    const { lineKey } = await import('@/web/woke/net-worth/poe2-ledger')
    expect(lineKey({ ...belt, id: 'b', stack: 1, tip: { explicitMods: mods } } as never)).not.toContain('Flasks')
  })
})
