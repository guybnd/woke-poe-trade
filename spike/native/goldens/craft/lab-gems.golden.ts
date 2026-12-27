// What today's Lab gems works out from price lists, for crates/craft/tests/all/gems.rs. No real
// list of gem prices is kept, so these are made up over the font's real gems: dear and cheap,
// thin ones, equal prices, two listings of a gem, many or few without a price. It also writes
// the font's gems by colour (crates/craft/data/gem-colors.json).
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { TRANSFIGURED_GEMS } from '@/web/woke/lab-gems/gem-colors'
import { GEM_COLORS, GEM_STATES, baseGemName, colorRolls, evByState, gemPrices, pickProfit, pickValue, specificPicks, thinGems, thinInPool, valueVariant, withoutThinGems, type SpecificMode } from '@/web/woke/lab-gems/font'
import type { PriceItem } from '@/web/woke/market/types'

function random (seed: number) {
  return () => {
    seed = (seed + 0x6D2B79F5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

function market (seed: number, priced: number): PriceItem[] {
  const rnd = random(seed)
  const names = GEM_COLORS.flatMap(c => TRANSFIGURED_GEMS[c])
  const all = [...names, ...new Set(names.map(baseGemName)), 'Empower Support', 'Lightning Strike of Trarthus']
  const out: PriceItem[] = []
  for (const name of all) {
    for (const variant of [...GEM_STATES, '21/20c']) {
      if (rnd() > priced) continue
      const copies = rnd() < 0.05 ? 2 : 1
      for (let i = 0; i < copies; i++) {
        const raw = Math.exp(rnd() * 8 - 1)
        out.push({ type: rnd() < 0.02 ? 'ImbuedGem' : 'SkillGem', name, variant, chaos: rnd() < 0.3 ? Math.ceil(raw / 5) * 5 : Math.round(raw * 100) / 100, gaps: Math.floor(rnd() * 5) } as PriceItem)
      }
    }
  }
  return out
}

test('Lab gems', () => {
  fs.writeFileSync(path.join(__dirname, '../../crates/craft/data/gem-colors.json'), JSON.stringify(TRANSFIGURED_GEMS, null, 1) + '\n')
  const lines = [[1, 0.9], [2, 0.6], [3, 0.15], [4, 0.01], [5, 0]].map(([seed, priced]) => {
    const items = market(seed, priced)
    const made = GEM_STATES.flatMap(state => [false, true].map(skip => {
      const all = gemPrices(items, state)
      const thin = thinGems(items, state)
      const prices = skip ? withoutThinGems(all, thin) : all
      const picks = specificPicks(prices)
      const by = (mode: SpecificMode) => picks.map(p => [pickValue(p, mode), pickProfit(p, mode), valueVariant(p, mode)])
      return { state, skip, rolls: colorRolls(prices, 5), thin: GEM_COLORS.map(c => thinInPool(all, thin, c)), picks, choose: by('choose'), random: by('random') }
    }))
    return JSON.stringify({ items: items.map(i => [i.type, i.name, i.variant, i.chaos, i.gaps]), made, states: [evByState(items), evByState(items, true)] })
  })
  fs.writeFileSync(path.join(__dirname, 'lab-gems.ndjson.gz'), gzipSync(lines.join('\n') + '\n', { level: 9 }))
})
