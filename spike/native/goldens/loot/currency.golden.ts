// The Loot sections on the bare skeleton: their settings, rows and rules.
import { it } from 'vitest'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { currencyFullLook } from '@/web/woke/loot-filter/loot-looks'
import { scaled, startCapped, withStart } from '@/web/woke/loot-filter/loot-strictness'
import { offSteps, stacksFor, stepOfPile } from '@/web/woke/loot-filter/loot-steps'
import { HEADS, random, useGame, type Game } from './setup'
import { loadLists, lookups, type PriceSet } from './prices'
import { saveJson, saveTexts, type TextCase } from './save'
import { savedCurrency } from './saved'

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    const { own, cards } = await loadLists(game)
    const skeleton = (l: number) => parseFilter(game === 'poe2' ? ownBaseText2(HEADS[l]) : ownBaseText(HEADS[l]))
    const make = (raw: any, set: PriceSet, level: number, start: number | null) => {
      const c = startCapped(withStart(normalizeCurrency(raw), start), HEADS[level])
      const p = lookups(game, set, own, c.notAvg ?? [], c.bossIn ?? [])
      const doc = skeleton(level)
      const rows = currencyItems(doc, p.loot ?? (() => null), c.items, cards, p.gems, own, p.clusters)
      applyCurrency(doc, c, p.loot, cards, p.gems, own, p.clusters)
      return { text: serializeFilter(doc), rows }
    }
    setTuning('std')
    const names = make({ on: true }, 'live', 0, null).rows.map(r => r.name)
    const sections = [...new Set(make({ on: true }, 'live', 0, null).rows.map(r => r.cat))]
    const all = () => {
      const out: TextCase[] = []
      const add = (id: string, tuning: 'std' | 'woke', raw: any, level: number, set: PriceSet, start: number | null = null) => {
        setTuning(tuning)
        out.push({ id, input: { tuning, raw, level, set, start }, text: make(raw, set, level, start).text })
      }
      for (const tuning of TUNING_IDS) for (let l = 0; l < 7; l++) add(`${tuning} ${l}`, tuning, { on: true, slotV: 1 }, l, 'live')
      for (const l of [0, 3, 6]) add(`no prices ${l}`, 'std', { on: true, slotV: 1 }, l, 'none')
      for (const l of [1, 5]) add(`start ${l}`, 'std', { on: true, slotV: 1 }, l, 'live', 2)
      for (let i = 0; i < 24; i++) {
        const r = random(5000 + i)
        add(`random ${i}`, r.pick(TUNING_IDS), { ...savedCurrency(i, names, sections), slotV: 1 }, r.int(0, 6), r.pick(['live', 'live', 'none']), r.chance(0.2) ? 2 : null)
      }
      setTuning('std')
      return out
    }
    saveTexts(`currency-${game}`, all(), all())
    saveJson(`currency-rows-${game}`, () => (['live', 'none'] as PriceSet[]).flatMap(set => [{ on: true, slotV: 1 }, savedCurrency(1, names, sections)].map(raw => {
      const { rows } = make({ ...raw, slotV: 1 }, set, 3, null)
      const c = scaled(normalizeCurrency({ ...raw, slotV: 1 }), HEADS[3])
      return { set, raw, stacks: rows.map(r => [stacksFor(r, c), offSteps(r, c), stepOfPile(stacksFor(r, c), 1, offSteps(r, c))]), looks: rows.filter((_, i) => i % 37 === 0).map((r, i) => currencyFullLook((i % 6) as any, r.cat, c, r)), rows }
    })))
    saveJson(`currency-settings-${game}`, () => Array.from({ length: 60 }, (_, i) => {
      const raw = i === 0 ? null : savedCurrency(i, names, sections)
      return [raw, normalizeCurrency(raw ?? undefined)]
    }))
  }, 120000)
}
