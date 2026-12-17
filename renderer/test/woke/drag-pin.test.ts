// Drag a row out to pin it (WOKEPOET-1039): the pin an item makes, where it
// lands, and that stored item pins load back.
import { describe, it, expect } from 'vitest'
import { itemPinOf, outside, spotAt } from '@/web/woke/pins/drag-pin'
import { parsePins } from '@/web/woke/pins/pins'

describe('drag to pin', () => {
  it('makes one pin per item and game, with what its tooltip needs', () => {
    const p1 = itemPinOf({ name: 'Divine Orb' }, 'poe1', { x: 50, y: 20 })
    expect(p1).toEqual({ id: 'item:poe1:Divine Orb:', kind: 'item-price', title: 'Divine Orb price', icon: 'fas fa-coins', data: { name: 'Divine Orb', game: 'poe1' }, at: { x: 50, y: 20 } })
    const p2 = itemPinOf({ name: 'Orb of Annulment' }, 'poe2')
    expect(p2.id).toBe('item:poe2:Orb of Annulment:')
    expect(p2.data).toEqual({ name: 'Orb of Annulment', game: 'poe2' })
    const gem = itemPinOf({ name: 'Empower Support', type: 'SkillGem', variant: '4/20' }, 'poe1')
    expect(gem.data).toEqual({ name: 'Empower Support', game: 'poe1', type: 'SkillGem', variant: '4/20' })
    expect(gem.id).not.toBe(itemPinOf({ name: 'Empower Support', variant: '3' }, 'poe1').id)
  })

  it('pins only when let go past the window edge, where it was let go', () => {
    const box = { left: 100, top: 100, right: 400, bottom: 500 }
    expect(outside(box, 200, 200)).toBe(false)
    expect(outside(box, 401, 200)).toBe(true)
    expect(outside(box, 200, 99)).toBe(true)
    expect(spotAt(960, 270, 1920, 1080)).toEqual({ x: 50, y: 25 })
  })

  it('stored item pins load back', () => {
    const pin = itemPinOf({ name: 'Chaos Orb' }, 'poe1')
    const raw = JSON.stringify([{ ...pin, opacity: 85, spots: { field: { x: 10, y: 10 } } }])
    expect(parsePins(raw)[0]).toMatchObject({ kind: 'item-price', data: { name: 'Chaos Orb', game: 'poe1' } })
  })
})
