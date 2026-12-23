// A Loot section's own settings survive the config being read again, in both
// games: PoE 2's section ids end in a 2.
import { afterEach, describe, expect, it } from 'vitest'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

describe('a section\'s own settings after a restart', () => {
  for (const [game, id] of [['poe1', 'orbs'], ['poe2', 'orbs2']] as const) {
    it(`${game}: price bias, steps, steps off`, () => {
      lootGame.value = game
      const p = defaultPresets()
      const own = { bias: { [id]: 150 }, rulers: { [id]: [0.2, 0.5, 2, 5, 20] }, offBy: { [id]: [1] } }
      Object.assign(p.currency, structuredClone(own))
      const got = normalizePresets(JSON.parse(JSON.stringify(p))).currency
      expect(got).toMatchObject(own)
    })
  }
})
