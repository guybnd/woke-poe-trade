// A listed PoE 2 gem's row shows the game's gem tooltip, with a ring per
// support socket (Guy's Sunder shot: five rings, top right).
import { describe, expect, it } from 'vitest'
import { gemListingTip } from '@/web/woke/price-insight/gem-listing-tip'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'

const sunder: ListingItem = {
  frameType: 4,
  typeLine: 'Sunder',
  corrupted: true,
  sockets: Array.from({ length: 5 }, () => ({ group: 0, sColour: 'G' }))
}

describe('gem listing tooltip', () => {
  it('asks for the gem at its listed level and quality, with its sockets', () => {
    expect(gemListingTip(sunder, '18', '+20%')).toEqual({ name: 'Sunder', noPrice: true, variant: '18/20c', sockets: 5 })
  })

  it('leaves out what the listing lacks', () => {
    expect(gemListingTip({ frameType: 4, typeLine: 'Spark' }, '20 (Max)')).toEqual({ name: 'Spark', noPrice: true, variant: '20' })
  })

  it('is not for other items', () => {
    expect(gemListingTip({ frameType: 2, typeLine: 'Crown Mace' }, '1')).toBeNull()
    expect(gemListingTip(undefined)).toBeNull()
  })
})
