// The Loot page's rows (loot-page.ts, 2026-12-23): kept between visits, so
// opening the page again doesn't work them out again. Kept rows must be the
// same objects while nothing moved, and exactly what a fresh page gives after
// anything they come from has. Both games (here for the PoE 2 helpers).
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { computed, effectScope, reactive, ref, shallowRef, watchEffect } from 'vue'
import { alwaysLists, alwaysOf } from '@/web/woke/loot-filter/always-on'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { LootKind } from '@/web/woke/loot-filter/loot-sections'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { lootPage } from '@/web/woke/loot-filter/loot-page'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { grouped } from '@/web/woke/loot-filter/stack-bar'
import type { StepHold } from '@/web/woke/loot-filter/step-hold'
import { loadGameData } from '../../helpers/game-data'
import { poe2, poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

const shared = vi.hoisted(() => ({ fns: new Set<() => void>() }))
vi.mock('@/web/woke/app/live-data', async real => ({
  ...await real<object>(),
  onSharedDataChange: (fn: () => void) => { shared.fns.add(fn); return () => { shared.fns.delete(fn) } }
}))

type Store = Parameters<typeof lootPage>[0]
type Config = Parameters<typeof lootPage>[1]

function setup (doc: FilterDoc) {
  const chaos = reactive<Record<string, number>>({ 'Divine Orb': 5e6, 'Chaos Orb': 1, 'Exalted Orb': 12, 'Orb of Annulment': 5 })
  const lookupOf = (): PriceLookup => {
    const now = { ...chaos }
    return ((_g: unknown, name: string) => name in now ? { chaos: now[name], thin: false } : null) as unknown as PriceLookup
  }
  const lootLookup = shallowRef<PriceLookup | null>(lookupOf())
  const currency = defaultCurrency()
  currency.on = true
  const config = reactive({ presets: { currency } }) as unknown as Config
  const store = {
    doc: shallowRef<FilterDoc | null>(doc),
    prices: { lootLookup, items: shallowRef([]), currentLeague: ref('Test'), doubt: () => false },
    stepHold: shallowRef<StepHold | null>(null),
    liveCurrency: computed(() => config.presets.currency)
  }
  return {
    store,
    config,
    rows: (kind: LootKind = 'currency') => lootPage(store as unknown as Store, config, kind).rows.value,
    // Another store with the same insides: nothing kept for it.
    fresh: (kind: LootKind = 'currency') => lootPage({ ...store } as unknown as Store, config, kind).rows.value,
    price: (name: string, v: number) => { chaos[name] = v; lootLookup.value = lookupOf() }
  }
}

function keeps (docOf: (level: string) => FilterDoc) {
  it('gives the same rows on the next visit', () => {
    const p = setup(docOf('3-STRICT'))
    const first = p.rows()
    expect(first.length).toBeGreaterThan(20)
    expect(first[0].it.name).toBe('Divine Orb')
    expect(p.rows()).toBe(first)
    expect(p.fresh()).toEqual(first)
  })

  it('gives fresh rows after a price, an edit, a setting, a held step, a Strictness or the filter changed', () => {
    const p = setup(docOf('3-STRICT'))
    const cur = p.config.presets.currency
    const row = (name: string) => p.rows().find(r => r.it.name === name)!
    const moved = (what: string, change: () => void) => {
      const before = p.rows()
      change()
      const after = p.rows()
      expect(after, what).not.toBe(before)
      expect(after, what).not.toEqual(before)
      expect(after, what).toEqual(p.fresh())
      expect(p.rows(), what).toBe(after)
    }
    moved('price', () => p.price('Exalted Orb', 9e6))
    expect(p.rows()[0].it.name).toBe('Exalted Orb')
    moved('your price', () => { cur.items = { ...cur.items, 'Chaos Orb': { price: 2e7 } } })
    expect(p.rows()[0].it.name).toBe('Chaos Orb')
    // Changed in place, as some of the editor's fields are.
    moved('your step', () => { cur.items['Divine Orb'] = { step: 0 } })
    expect(row('Divine Orb')).toMatchObject({ state: 'hidden', note: 'Hidden, set by you' })
    moved('min price', () => { cur.line = cur.line * 10 })
    const cat = row('Orb of Annulment').it.cat
    moved('section off', () => { cur.catMode = { ...cur.catMode, [cat]: 'off' } })
    expect(row('Orb of Annulment').why).toBe('Hidden, section off')
    moved('held step', () => { p.store.stepHold.value = { league: 'Test', p: { [`${cat}|Orb of Annulment`]: 77 }, s: { [`${cat}|Orb of Annulment`]: 1 }, h: { [`${cat}|Orb of Annulment`]: 1 } } })
    expect(row('Orb of Annulment').it.chaos).toBe(77)
    cur.items = {}
    cur.line = defaultCurrency().line
    moved('Strictness, with its filter', () => { p.store.doc.value = docOf('6-UBER-PLUS-STRICT') })
    moved('no filter', () => { p.store.doc.value = null })
    expect(p.rows()).toEqual([])
  })

  it('open, closed, changed, then open again: fresh rows, or the same ones when nothing changed', () => {
    const p = setup(docOf('3-STRICT'))
    // As a mounted page reads them: from an effect that ends when it closes.
    const visit = () => {
      const scope = effectScope()
      let seen: ReturnType<typeof p.rows> = []
      scope.run(() => { watchEffect(() => { seen = p.rows() }, { flush: 'sync' }) })
      return { rows: () => seen, close: () => { scope.stop() } }
    }
    const a = visit()
    const first = a.rows()
    p.price('Exalted Orb', 9e6)
    const live = a.rows()
    expect(live).not.toBe(first)
    a.close()
    const b = visit()
    expect(b.rows()).toBe(live)
    b.close()
    p.price('Exalted Orb', 2)
    p.config.presets.currency.items['Divine Orb'] = { step: 0 }
    const c = visit()
    expect(c.rows()).not.toBe(live)
    expect(c.rows()).toEqual(p.fresh())
    expect(c.rows().find(r => r.it.name === 'Divine Orb')?.state).toBe('hidden')
    c.close()
  })

  it('keeps only the last page, and nothing once the game data is replaced', () => {
    const p = setup(docOf('3-STRICT'))
    const first = p.rows()
    expect(p.rows('fragments').some(r => r.it.name === 'Divine Orb')).toBe(false)
    const again = p.rows()
    expect(again).not.toBe(first)
    expect(again).toEqual(first)
    expect(shared.fns.size).toBeGreaterThan(0)
    for (const fn of shared.fns) fn()
    expect(p.rows()).not.toBe(again)
  })

  it('works the Always on lists out once, and again after a change', () => {
    const p = setup(docOf('3-STRICT'))
    const items = computed(() => currencyItems(p.store.doc.value!, p.store.prices.lootLookup.value, {}, null, null, ownTables.value))
    const store = { currencyItems: items }
    const lists = alwaysOf(store, p.config).value
    expect(alwaysOf(store, p.config).value).toBe(lists)
    p.config.presets.currency.items = { 'Chaos Orb': { step: 5 } }
    const after = alwaysOf(store, p.config).value
    expect(after).toEqual(alwaysLists(p.config.presets.currency, items.value))
    expect(after.shown.flatMap(g => g.rows).some(r => r.item === 'Chaos Orb')).toBe(true)
  })
}

describe('the Loot page between visits, PoE 1', () => {
  beforeAll(async () => { await loadGameData(); lootGame.value = 'poe1'; await loadOwnTables() }, 120_000)
  keeps(level => parseFilter(ownBaseText(level)))
})

describe('the Loot page between visits, PoE 2', () => {
  beforeAll(async () => { await setupPoe2Filter(); ownTables.value = poe2.own }, 120_000)
  afterAll(() => { teardownPoe2Filter(); ownTables.value = null })
  keeps(level => poe2Filter(level))
})

it('writes stack sizes as toLocaleString does', () => {
  for (const n of [1, 20, 999, 1000, 5000, 50000, 1234567]) expect(grouped(n)).toBe(n.toLocaleString())
})
