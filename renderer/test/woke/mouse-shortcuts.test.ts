// Mouse shortcuts (WOKEPOET-1039): what mouse Back closes, and which rows a
// paint-to-tick sweep covers.
import { describe, it, expect } from 'vitest'
import { backAction, isBackClosable, type BackWidget } from '@/web/woke/ui/mouse-back-close'
import { sweptRange, paintable } from '@/web/woke/price-insight/paint-tick'
import type { StatFilter } from '@/web/price-check/filters/interfaces'

const w = (over: Partial<BackWidget>): BackWidget => ({ wmId: 1, wmType: 'x', wmFlags: [], wmZorder: 3, ...over })

describe('mouse Back', () => {
  it('closes Settings (exclusive) and panels that leave with the overlay', () => {
    expect(isBackClosable(w({ wmType: 'settings', wmZorder: 'exclusive' }))).toBe(true)
    expect(isBackClosable(w({ wmType: 'woke-craft', wmFlags: ['hide-on-blur'] }))).toBe(true)
  })

  it('leaves the menu and HUD widgets alone', () => {
    expect(isBackClosable(w({ wmType: 'menu', wmFlags: ['hide-on-blur'] }))).toBe(false)
    expect(isBackClosable(w({ wmType: 'price-check', wmFlags: ['invisible-on-blur'] }))).toBe(false)
    expect(isBackClosable(w({ wmType: 'stash-search' }))).toBe(false)
  })

  it('closes the panel under the pointer, else goes back to the game', () => {
    expect(backAction(w({ wmId: 7, wmZorder: 'exclusive' }), isBackClosable)).toEqual({ close: 7 })
    expect(backAction(w({ wmType: 'price-check', wmFlags: ['invisible-on-blur'] }), isBackClosable)).toBe('game')
    expect(backAction(null, isBackClosable)).toBe('game')
    expect(backAction(w({ wmType: 'menu', wmFlags: ['hide-on-blur'] }), isBackClosable)).toBe(null)
  })
})

describe('paint to tick', () => {
  const rows = ['a', 'b', 'c', 'd', 'e']
  it('covers every row between the first and the current, either way', () => {
    expect(sweptRange(rows, 'b', 'd')).toEqual(['b', 'c', 'd'])
    expect(sweptRange(rows, 'd', 'b')).toEqual(['b', 'c', 'd'])
    expect(sweptRange(rows, 'c', 'c')).toEqual(['c'])
    expect(sweptRange(rows, 'c', 'z')).toEqual([])
  })

  it('skips a mod taken off the item', () => {
    expect(paintable({ removedMod: true } as StatFilter)).toBe(false)
    expect(paintable({} as StatFilter)).toBe(true)
    expect(paintable(undefined)).toBe(false)
  })
})
