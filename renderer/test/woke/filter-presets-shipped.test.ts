// Which presets count as used (presets.ts): most by their switch, the ones on
// from the start only once they differ from what the app ships.
import { afterEach, describe, expect, it } from 'vitest'
import { asShipped, defaultPresets, presetsOn } from '@/web/woke/loot-filter/presets'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { LootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

describe.each<LootGame>(['poe1', 'poe2'])('presets in use, %s', game => {
  it('what is on from the start only counts once changed', () => {
    lootGame.value = game
    const p = defaultPresets()
    expect(presetsOn(p)).toBe(false)
    expect(['look', 'chancing', 'clusterPrices', 'quiet'].map(k => asShipped(p, k))).toEqual([true, true, true, false])
    p.chancing.div = 3
    expect([presetsOn(p), asShipped(p, 'chancing')]).toEqual([true, false])
    const q = defaultPresets()
    q.chancing.chase = 100
    expect([presetsOn(q), asShipped(q, 'chancing')]).toEqual([true, false])
    expect(presetsOn({ ...defaultPresets(), quiet: { on: true, keepTiers: 2 } })).toBe(true)
  })
})
