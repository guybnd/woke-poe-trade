// What Alt + F and the Loot tab say of a row: shown or not, why, and what
// decides it, for every row of both games (loot-answer.ts).
import { it } from 'vitest'
import { computed, shallowRef } from 'vue'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { useLootAnswer } from '@/web/woke/loot-filter/loot-answer'
import { withStart } from '@/web/woke/loot-filter/loot-strictness'
import { divineChaos, exaltRateRaw, priceUnit } from '@/web/woke/ui/small-unit'
import { HEADS, random, useGame, type Game } from './setup'
import { loadLists, lookups, type PriceSet } from './prices'
import { saveJson } from './save'
import { savedCurrency } from './saved'

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    const { own, cards } = await loadLists(game)
    priceUnit.value = 'chaos'
    divineChaos.value = 200
    exaltRateRaw.value = game === 'poe2' ? 0.5 : undefined
    const answers = (tuning: 'std' | 'woke', raw: any, level: number, set: PriceSet, start: number | null) => {
      setTuning(tuning)
      const c = normalizeCurrency(raw)
      const p = lookups(game, set, own, c.notAvg ?? [], c.bossIn ?? [])
      const doc = parseFilter(game === 'poe2' ? ownBaseText2(HEADS[level]) : ownBaseText(HEADS[level]))
      const store = { doc: shallowRef(doc), liveCurrency: shallowRef(withStart(c, start)) } as any
      return currencyItems(doc, p.loot ?? (() => null), {}, cards, p.gems, own, p.clusters).map((row, i) => {
        const n = [1, 1, 3, 20][i % 4]
        const a = useLootAnswer(store, computed(() => c), computed(() => row), computed(() => n))
        return [row.name, n, a.verdict.value, a.whyLine.value, a.decides.value]
      })
    }
    const names = answers('std', { on: true, slotV: 1 }, 0, 'live', null).map(r => r[0] as string)
    const cats = [...new Set(currencyItems(parseFilter(game === 'poe2' ? ownBaseText2(HEADS[0]) : ownBaseText(HEADS[0])), lookups(game, 'live', own, [], []).loot!, {}, cards, null, own, null).map(r => r.cat))]
    saveJson(`answers-${game}`, () => {
      const out: unknown[] = []
      const add = (tuning: 'std' | 'woke', raw: any, level: number, set: PriceSet, start: number | null = null) => out.push({ tuning, raw, level, set, start, rows: answers(tuning, raw, level, set, start) })
      for (const tuning of TUNING_IDS) for (const l of [0, 1, 3, 4, 6]) add(tuning, { on: true, slotV: 1 }, l, 'live')
      for (const mapFrom of [8, 17]) add('std', { on: true, slotV: 1, mapFrom }, 3, 'live')
      add('std', { on: true, slotV: 1 }, 3, 'none')
      add('std', { on: true, slotV: 1 }, 3, 'live', 2)
      for (let i = 1; i < 11; i++) add(random(i).pick(TUNING_IDS), { ...savedCurrency(i, names, cats), slotV: 1 }, i % 7, 'live')
      setTuning('std')
      return out
    })
  })
}
