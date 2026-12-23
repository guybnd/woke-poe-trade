// The Loot sections on the bare skeleton: their settings, rows and rules.
import { it } from 'vitest'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import * as CW from '@/web/woke/loot-filter/currency-weights'
import { HEADS, random, useGame, type Game } from './setup'
import { loadLists, lookups, type PriceSet } from './prices'
import { saveJson, saveTexts, type TextCase } from './save'

const LOOKS = [
  { fontSize: 40 }, { text: [10, 20, 30, 255] }, { border: [1, 2, 3, 200] }, { border: null }, { background: [9, 9, 9, 100] },
  { sound: { id: '4', volume: 120 } }, { sound: null }, { effect: { color: 'Pink', temp: true } }, { effect: null },
  { icon: { size: 1, color: 'Green', shape: 'Cross' } }, { icon: null }, { text: [200, 40, 40, 255], fontSize: 33 }
]
export function saved (seed: number, names: string[], sections: string[]): any {
  const r = random(seed)
  const look = () => Object.assign({}, ...r.some(LOOKS, 0.25), r.pick(LOOKS))
  const ruler = () => { let v = r.pick([0.05, 0.2, 1]); return Array.from({ length: 5 }, () => { const x = v; v *= r.pick([1, 2, 3.3, 6]); return x }) }
  const c: any = { on: true, slotV: r.pick([1, 1, 1, undefined]) }
  if (r.chance(0.3)) c.line = r.pick([0.05, 0.5, 2, 99])
  if (r.chance(0.3)) c.from = r.pick([[1, 2, 3, 4], [5, 1, 50, 20], [0.5, 'x', 9, 90], [1, 2]])
  if (r.chance(0.3)) c.bias = Object.fromEntries(r.some(sections, 0.1).map(k => [k, r.pick([20, 50, 100, 130, 300, 999])]))
  else if (r.chance(0.2)) c.nudge = Object.fromEntries(r.some(sections, 0.1).map(k => [k, r.int(-5, 5)]))
  if (r.chance(0.8)) {
    c.items = Object.fromEntries(Array.from({ length: r.pick([5, 60]) }, () => [r.pick(names), Object.assign({},
      r.chance(0.3) ? { step: r.int(0, 5) } : {}, r.chance(0.3) ? { price: r.pick([0.01, 0.4, 3, 25, 700]) } : {}, r.chance(0.2) ? { supply: r.pick([1, 5, 20, 1000]) } : {},
      r.chance(0.2) ? { mult: r.pick([0.2, 0.5, 2, 4]) } : {}, r.chance(0.25) ? { look: look() } : {}, r.chance(0.15) ? { min: r.int(1, 5) } : {})]))
  }
  if (r.chance(0.4)) c.steps = Object.fromEntries(r.some([1, 2, 3, 4, 5], 0.5).map(s => [s, look()]))
  if (r.chance(0.4)) c.cats = Object.fromEntries(r.some(sections, 0.15).map(k => [k, look()]))
  if (r.chance(0.3)) c.mult = r.pick([0.25, 0.65, 1, 1.4, 2.45, 4])
  if (r.chance(0.4)) c.offBy = Object.fromEntries([...(r.chance(0.7) ? ['all'] : []), ...r.some([...sections, 'currency', 'uniques', 'cards', 'gems', 'maps'], 0.06)].map(k => [k, r.some([1, 2, 3, 4, 5], 0.3)]))
  else if (r.chance(0.3)) c.off = r.some([1, 2, 3, 4], 0.4)
  if (r.chance(0.3)) c.rulers = Object.fromEntries(r.some([...sections, 'currency', 'uniques', 'cards'], 0.05).map(k => [k, ruler()]))
  if (r.chance(0.6)) {
    c.catMode = Object.fromEntries(r.some(sections, 0.25).map(k => [k, r.pick(['off', 'auto', 'always'])]))
    for (const k of r.some(['lvgate', 'lvon', 'lvess', 'lvsock'], 0.3)) c.catMode[k] = r.pick([0, 1, 2])
    for (const k of r.some(['link6', 'six', 'gem20', 'flask20', 'rgb'], 0.2)) c.catMode[`rc${k}`] = r.int(0, 5)
    for (let i = 0; i < 3; i++) c.catMode[`lv:${r.pick(names)}`] = r.int(0, 1)
  }
  if (r.chance(0.3)) c.faint = { on: true, until: r.pick([1.25, 2, 4]) }
  if (r.chance(0.3)) c.mapFrom = r.pick([1, 5, 8, 12, 17, 18])
  if (r.chance(0.5)) c.mapNormal = r.pick(['auto', 'always', 'off', 'x'])
  if (r.chance(0.3)) { c.notAvg = r.some(['Goldrim', 'Headhunter', 'Mageblood', 'Tabula Rasa', 'Wanderlust', 'Goldwyrm'], 0.5); c.bossIn = ['The Tides of Time', 'Shavronne\'s Wrappings', 'Starforge', 'Temporalis', 'Astramentis'] }
  if (r.chance(0.3)) c.exceptional = { twice: 10, q21: '3', socket: 700, q25: 1.234 }
  if (r.chance(0.2)) c.chaseLook = r.pick(['T1', 'T3', 'T6', 'ZZ'])
  if (r.chance(0.2)) c.mapLook = r.pick(['dark', 'edge'])
  if (r.chance(0.3)) c.palette = 'vivid'
  if (r.chance(0.2)) c.goldSound = false
  if (r.chance(0.2)) c.goldSmall = true
  if (r.chance(0.2)) c.gold = r.pick([[1, 2, 3, 4, 5], [100, 100, 700, 5000, 9999], [5, 4, 3, 2, 1]])
  return JSON.parse(JSON.stringify(c))
}

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    const { own, cards } = await loadLists(game)
    const skeleton = (l: number) => parseFilter(game === 'poe2' ? ownBaseText2(HEADS[l]) : ownBaseText(HEADS[l]))
    const make = (raw: any, set: PriceSet, level: number, start: number | null) => {
      const c = CW.startCapped(CW.withStart(normalizeCurrency(raw), start), HEADS[level])
      const p = lookups(game, set, own, c.notAvg ?? [], c.bossIn ?? [])
      const doc = skeleton(level)
      const rows = CW.currencyItems(doc, p.loot ?? (() => null), c.items, cards, p.gems, own, p.clusters)
      CW.applyCurrency(doc, c, p.loot, cards, p.gems, own, p.clusters)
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
        add(`random ${i}`, r.pick(TUNING_IDS), { ...saved(i, names, sections), slotV: 1 }, r.int(0, 6), r.pick(['live', 'live', 'none']), r.chance(0.2) ? 2 : null)
      }
      setTuning('std')
      return out
    }
    saveTexts(`currency-${game}`, all(), all())
    saveJson(`currency-rows-${game}`, () => (['live', 'none'] as PriceSet[]).flatMap(set => [{ on: true, slotV: 1 }, saved(1, names, sections)].map(raw => {
      const { rows } = make({ ...raw, slotV: 1 }, set, 3, null)
      const c = CW.scaled(normalizeCurrency({ ...raw, slotV: 1 }), HEADS[3])
      return { set, raw, stacks: rows.map(r => [CW.stacksFor(r, c), CW.offSteps(r, c), CW.stepOfPile(CW.stacksFor(r, c), 1, CW.offSteps(r, c))]), looks: rows.filter((_, i) => i % 37 === 0).map((r, i) => CW.currencyFullLook((i % 6) as any, r.cat, c, r)), rows }
    })))
    saveJson(`currency-settings-${game}`, () => Array.from({ length: 60 }, (_, i) => {
      const raw = i === 0 ? null : saved(i, names, sections)
      return [raw, normalizeCurrency(raw ?? undefined)]
    }))
  }, 120000)
}
