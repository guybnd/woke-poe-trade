// The Gear page's step counts (2026-12-23): stepper works the settings out once
// for a whole pile. stepFor used to copy every multiplier out of the reactive
// settings for each item, about 80 ms each time the page opened.
import { afterEach, describe, expect, it } from 'vitest'
import { reactive } from 'vue'
import { defaultWeights, RANK_KEYS, withLine } from '@/web/woke/loot-filter/weight-settings'
import { liveMult, pinnedKeys, rareKeptUntil, stepFor, stepOf, stepper, termsOf, tierKept, weightOf } from '@/web/woke/loot-filter/weights'
import type { WeightItem, WeightKey } from '@/web/woke/loot-filter/weights'
import { tuning } from '@/web/woke/loot-filter/tuning'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

// stepFor as it was before stepper, item by item.
type Settings = Parameters<typeof stepFor>[1]
function oldStepFor (it: WeightItem, w: Settings) {
  const step = stepOf(weightOf(it, liveMult(w)), w.need, w.loud)
  if (step === 0 && it.rarity === 'Rare' && w.level != null && w.level <= rareKeptUntil()) return 1
  if (step === 0 && tierKept(it, w.level)) return 1
  if (step === 0 && it.rarity !== 'Rare' && w.level === 0 && tuning().softShowsAll) return 1
  const pins = pinnedKeys(w)
  if (step > 0 || !pins.length) return step
  const has = new Set(termsOf(it))
  return pins.some(k => has.has(k)) ? 1 : 0
}

function rng (seed: number) {
  let s = seed
  return () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648 }
}
function randomItem (r: () => number): WeightItem {
  const of = <T>(xs: readonly T[]) => xs[Math.floor(r() * xs.length)]
  return {
    rarity: of(['Normal', 'Magic', 'Rare'] as const),
    rank: of(RANK_KEYS),
    tier: Math.floor(r() * 6),
    itemLevel: 60 + Math.floor(r() * 27),
    influenced: r() < 0.1,
    eldritch: r() < 0.1,
    quality: of([0, 0, 0, 21, 26, 28]),
    fractured: r() < 0.1,
    synthesised: r() < 0.05,
    fated: false,
    mirrored: r() < 0.03,
    abyssal: r() < 0.1,
    strands: 0,
    enchanted: r() < 0.05,
    crucible: false,
    extraSocket: r() < 0.1,
    links: of([0, 0, 3, 4, 5, 6]),
    rgb: r() < 0.1,
    corruption: of(['no', 'no', 'no', 'plain', 'implicit', 'double'] as const),
    width: of([1, 2]),
    height: of([1, 2, 3, 4]),
    old: r() < 0.1
  }
}

describe('stepper', () => {
  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: the same step as before for every item, at every Strictness`, () => {
      lootGame.value = game
      const r = rng(game === 'poe1' ? 11 : 29)
      const items = Array.from({ length: 1500 }, () => randomItem(r))
      const base = defaultWeights()
      for (let level = 0; level <= 6; level++) {
        for (const w of [
          { ...withLine(base, level), level },
          { ...withLine(base, level), level, off: ['l6', 'i86'] as WeightKey[], always: ['l5'] as WeightKey[] }
        ]) {
          const step = stepper(w)
          const got = items.map(step)
          expect(got).toEqual(items.map(it => oldStepFor(it, w)))
          expect(got).toEqual(items.map(it => stepFor(it, w)))
        }
      }
    })

    it(`${game}: reads the settings once for a whole pile, not once per item`, () => {
      lootGame.value = game
      const r = rng(5)
      const items = Array.from({ length: 300 }, () => randomItem(r))
      let reads = 0
      const settings = reactive({ ...defaultWeights(), level: 3 })
      const counted = new Proxy(settings.mult, { get (t, k, rec) { reads++; return Reflect.get(t, k, rec) } })
      const w = { ...settings, mult: counted }
      const step = stepper(w)
      const once = reads
      items.forEach(step)
      expect(once).toBeGreaterThan(0)
      expect(reads).toBe(once)
    })
  }
})
