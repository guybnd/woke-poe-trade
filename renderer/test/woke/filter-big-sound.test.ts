// Big's sound (Guy 2026-12-18): Big played game sound 1, too close to Tink's
// sound 6. Big now plays sound 3, the calmer one; Tink keeps 6. Same in both games.
import { afterEach, describe, expect, it } from 'vitest'
import { currencyActions } from '@/web/woke/loot-filter/currency-weights'
import { stepActions } from '@/web/woke/loot-filter/weights'
import { topStepActions } from '@/web/woke/loot-filter/top-step'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { FilterAction } from '@/web/woke/loot-filter/parse'

afterEach(() => { lootGame.value = 'poe1' })

const sound = (acts: FilterAction[]) => acts.find(x => x.key === 'PlayAlertSound')?.args

describe('Big plays a calmer sound than Tink', () => {
  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: currency and gear Big play sound 3, Tink stays 6`, () => {
      lootGame.value = game
      expect(sound(currencyActions(4))).toEqual(['3', '300'])
      expect(sound(stepActions(4))).toEqual(['3', '300'])
      expect(sound(topStepActions('uniques'))).toEqual(['6', '300'])
      expect(sound(topStepActions('currency'))).toEqual(['6', '300'])
    })
  }
})
