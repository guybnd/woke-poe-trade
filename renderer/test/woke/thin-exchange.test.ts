// PoE 2's bulk list says when too few sellers are online (price-check/trade/thin-exchange.ts,
// Guy's pick A, 2026-12-02). Real case, 2 Dec 2026 01:00, Forbidden Rites: one
// AFK seller of Divine Orbs at 420 exalts. PoE 1 never shows the note.
import { describe, it, expect } from 'vitest'
import { THIN_SELLERS, thinExchangeNote } from '@/web/price-check/trade/thin-exchange'

const seller = (name: string, accountStatus = 'online') => ({ accountName: name, accountStatus })

describe('thin exchange note', () => {
  it('one AFK seller in PoE 2: says so, poe.ninja stands', () => {
    expect(thinExchangeNote([seller('Hunterer#2308', 'afk')], { poe2: true, offline: false }))
      .toBe("Only 1 seller online on the trade site, too few to trust: poe.ninja's price stands. Most currency now sells in the game's Currency Exchange.")
  })

  it('nobody online', () => {
    expect(thinExchangeNote([], { poe2: true, offline: false })).toMatch(/^No sellers online/)
    expect(thinExchangeNote([seller('a', 'offline')], { poe2: true, offline: false })).toMatch(/^No sellers online/)
  })

  it('counts sellers, not offers', () => {
    expect(thinExchangeNote([seller('a'), seller('a'), seller('b')], { poe2: true, offline: false })).toMatch(/^Only 2 sellers/)
    expect(thinExchangeNote([seller('a'), seller('b'), seller('c')], { poe2: true, offline: false })).toBeNull()
    expect(THIN_SELLERS).toBe(3)
  })

  it('no note in PoE 1, or when offline sellers were asked for', () => {
    expect(thinExchangeNote([], { poe2: false, offline: false })).toBeNull()
    expect(thinExchangeNote([seller('a', 'offline')], { poe2: true, offline: true })).toBeNull()
  })
})
