// The whole filter: composeFilter at every Strictness in both tunings, with no
// prices, last league's and live-like ones, league start, saved settings
// changed at random, and prices that move over days (holds and reviews).
import { it, vi } from 'vitest'
import { TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { random, useGame, type Game } from './setup'
import { type PriceSet } from './prices'
import { composer, randomBuild, randomEdits, randomPresets, randomRules, type Input } from './whole'
import { saveJson, saveTexts, type TextCase } from './save'
import { savedCurrency, savedWeights } from './saved'

// Screens want a window; nothing here draws.
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    const { run, names, uniqueBase, classes } = await composer(game)
    const extras: any[] = []
    const all = () => {
      extras.length = 0
      const out: TextCase[] = []
      const add = (id: string, x: Input, hold: any = null) => {
        const c = run(x, hold)
        out.push({ id, input: x, text: serializeFilter(c.doc) })
        extras.push({
          statuses: Object.fromEntries([...c.results].map(([k, s]) => [k, [s.ok, s.blocks, s.message ?? null]])),
          fresh: c.netFresh,
          hold: c.stepHold,
          review: c.priceReview,
          moved: c.priceMoved,
          soon: c.priceSoon,
          rows: c.currencyItems.length
        })
        return c
      }
      const config = (tuning: string, extra = {}) => ({ presets: { currency: { on: true, slotV: 1, ...(tuning === 'std' ? {} : { tuning }) }, weights: { on: true, v: 11, lineV: 1 } }, ...extra })
      for (const tuning of TUNING_IDS) for (let level = 0; level < 7; level++) {
        for (const set of (game === 'poe1' ? ['live', 'day1', 'none'] : ['live', 'none']) as PriceSet[]) add(`${tuning} ${level} ${set}`, { config: config(tuning), set, level, start: null, build: null })
        if (game === 'poe1') add(`${tuning} ${level} start`, { config: config(tuning), set: 'day1', level, start: 2, build: null })
      }
      const sections = [...new Set(run({ config: config('std'), set: 'live', level: 0, start: null, build: null }, null).currencyItems.map(i => i.cat))] as string[]
      for (let i = 0; i < 40; i++) {
        const r = random(7000 + i)
        const currency = { ...(r.chance(0.6) ? savedCurrency(i, names, sections) : { on: true }), on: r.chance(0.95), slotV: 1, ...(r.chance(0.5) ? { tuning: 'woke' } : {}) }
        const weights = { ...(r.chance(0.6) ? savedWeights(i, names) : { v: 11 }), on: r.chance(0.95), lineV: 1 }
        const cfg: any = { presets: { ...(r.chance(0.8) ? randomPresets(r) : {}), currency, weights } }
        if (r.chance(0.5)) cfg.rules = randomRules(r, game, names, classes)
        if (r.chance(0.5)) cfg.buildRules = { gems: r.chance(0.8), links: r.chance(0.8), uniques: r.chance(0.8), bases: r.chance(0.5), hideWeapons: r.chance(0.5) }
        if (r.chance(0.6)) cfg.safetyNet = { on: r.chance(0.85), minChaos: r.pick([5, 20, 100]), ...(r.chance(0.6) ? { last: { plain: Array.from({ length: 20 }, () => r.pick(names)), unique: r.some(uniqueBase, 0.05), line: r.pick([5, 20, 50]), stacks: { 5: ['Chaos Orb', 'Orb of Fusing'], 20: ['Orb of Alteration'] } } } : {}) }
        if (r.chance(0.3)) cfg.netDismissed = Object.fromEntries(r.some(uniqueBase, 0.3).map(b => [`uniques|${b}`, r.pick([1, 50, 1000])]))
        const x: Input = { config: cfg, set: r.pick(['live', 'live', 'none', ...(game === 'poe1' ? ['day1'] : [])]) as PriceSet, level: r.int(0, 6), start: r.chance(0.15) ? 2 : null, build: r.chance(0.5) ? randomBuild(r, game, names, uniqueBase) : null }
        if (r.chance(0.6)) cfg.edits = randomEdits(r, run(x, null).doc)
        add(`random ${i}`, JSON.parse(JSON.stringify(x)))
      }
      for (const review of [undefined, true, 'drops']) {
        const r = random(90)
        let hold: any = null
        for (const [i, hours] of [0, 1, 26, 27, 60, 140].entries()) {
          const shake = i === 0 ? [1] : Array.from({ length: 97 }, () => r.pick([1, 1, 1.05, 0.9, 1.4, 0.55, 2.5, 0.3, 4, 0.2, 12, 0.05]))
          const c = add(`hold ${review ?? 'off'} ${i}`, { config: config('std', {}), set: 'live', level: 3, start: null, build: null, shake: i === 2 ? (out.at(-1)!.input as Input).shake : shake, now: 1.7e12 + hours * 3600e3, ...(review ? { config: { ...config('std'), presets: { ...config('std').presets, currency: { on: true, slotV: 1, review } } } } : {}) } as Input, hold)
          hold = JSON.parse(JSON.stringify(c.stepHold))
        }
      }
      return out
    }
    const a = all()
    const e = JSON.stringify(extras)
    const b = all()
    saveTexts(`compose-${game}`, a, b)
    saveJson(`compose-extras-${game}`, (() => { let n = 0; return () => n++ ? extras : JSON.parse(e) })())
  })
}
