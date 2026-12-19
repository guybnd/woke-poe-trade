// The PoE 2 Loot tab ruler reads in your unit (Guy's pick where A, 2026-12-19).
import { afterEach, describe, expect, it } from 'vitest'
import { setDivineRate, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'
import { priceText as rulerText } from '@/web/woke/loot-filter/poe2/price-ruler'

// poe.ninja, 2026-12-19: 1 div = 19.7c = 275 ex; an Orb of Annulment at 70 ex.
const DIV2 = 19.7
const EX2 = 19.7 / 275
const ANNUL = 70 * EX2

function poe2 (pick: 'ex' | 'chaos' | 'div') { setDivineRate(DIV2); setExaltRate(EX2); setSmallUnitPick(pick) }

afterEach(() => { setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('the PoE 2 Loot tab ruler', () => {
  it('reads in divines when Divines is picked, else exalts under a divine', () => {
    const toSmall = (c: number) => c / EX2
    poe2('div')
    expect(rulerText(ANNUL, DIV2, toSmall, 'ex')).toMatch(/ div$/)
    poe2('ex')
    expect(rulerText(ANNUL, DIV2, toSmall, 'ex')).toMatch(/ ex$/)
    expect(rulerText(DIV2 * 3, DIV2, toSmall, 'ex')).toMatch(/ div$/)
  })
})
