// What Ctrl + Space says of every PoE 2 item: whether it shows, and the place
// of the rule that takes it (poe2/search.ts).
import { it, vi } from 'vitest'
import { computed, ref, shallowRef } from 'vue'
import * as Data from '@/assets/data'
import { itemSamples, readLists2 } from '@/web/woke/loot-filter/item-lists2'
import { takenBy } from '@/web/woke/loot-filter/poe2/search'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
import { shownLevel } from '@/web/woke/loot-filter/loot-strictness'
import { settleDoc } from '@/web/woke/loot-filter/match'
import { random, useGame } from './setup'
import { lookups, type PriceSet } from './prices'
import { composer, randomPresets, randomRules, type Input } from './whole'
import { saveJson } from './save'
import { savedCurrency } from './saved'

vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))

it('poe2', async () => {
  await useGame('poe2')
  const { run, own, names, classes } = await composer('poe2')
  ownTables.value = own as any
  const samples = itemSamples(readLists2([...Data.ITEMS_ITERATOR('"namespace":"')] as any))
  const fresh = { config: { presets: { currency: { on: true, slotV: 1 }, weights: { on: true, v: 11, lineV: 1 } } }, set: 'live' as PriceSet, level: 0, start: null, build: null }
  const sections = [...new Set((run(fresh, null) as any).currencyItems.map((i: any) => i.cat))] as string[]
  const one = (x: Input, area: number) => {
    const made = run(JSON.parse(JSON.stringify(x)), null) as any
    const c = made.w.presets.currency
    const l = lookups('poe2', x.set, own, c.notAvg ?? [], c.bossIn ?? [])
    const store = {
      doc: shallowRef(settleDoc(made.doc)), areaLevel: ref(area), config: made.w, stepHold: shallowRef(null), liveCurrency: computed(() => c), lineLevel: computed(() => shownLevel(c, made.doc.strictness ?? null)), weightBases: shallowRef(made.weightBases),
      prices: { lootLookup: shallowRef(l.loot), items: shallowRef([]), currentLeague: ref('Test'), doubt: () => false }
    } as any
    return { input: JSON.parse(JSON.stringify(x)), area, rows: samples.map(s => { const t = takenBy(store, store.doc.value, s); return [t.shown, t.where] }) }
  }
  saveJson('takes-poe2', () => {
    const cases = [0, 1, 2, 3, 4, 5, 6].map(level => one({ ...fresh, level }, level % 3 ? 80 : 40))
    cases.push(one({ ...fresh, level: 3, set: 'none' }, 80), one({ ...fresh, level: 3, config: { presets: { currency: { on: false, slotV: 1 }, weights: { on: true, v: 11, lineV: 1 } } } }, 80))
    for (let i = 0; i < 12; i++) {
      const r = random(5100 + i)
      const cfg: any = { presets: { ...randomPresets(r), currency: { ...savedCurrency(i, names, sections), on: true, slotV: 1 }, weights: { on: true, v: 11, lineV: 1 } }, safetyNet: { on: true, minChaos: 20 } }
      if (r.chance(0.5)) cfg.rules = randomRules(r, 'poe2', names, classes)
      cases.push(one({ config: cfg, set: 'live', level: r.int(0, 6), start: null, build: null }, r.pick([30, 66, 80])))
    }
    return { items: samples.map(s => s.facts), cases }
  })
}, 600_000)
