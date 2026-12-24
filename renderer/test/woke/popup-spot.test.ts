import { describe, it, expect } from 'vitest'
import { popupAnchor, mechanicsAnchor } from '@/web/woke/ui/window-anchor'

describe('popup spot', () => {
  it('gives every panel its own anchor object', () => {
    const a = popupAnchor()
    a.x = 77
    expect(popupAnchor().x).not.toBe(77)
  })

  it('opens League mechanics clear of the tool rail, keeping its higher y', () => {
    // The rail is about 65px wide at 1920 (more at larger rail sizes); 2% (38px) sat under it.
    expect(mechanicsAnchor()).toEqual({ pos: 'tl', x: popupAnchor().x, y: 8 })
    expect(mechanicsAnchor().x / 100 * 1920).toBeGreaterThan(65 * 1.9)
    const a = mechanicsAnchor()
    a.x = 77
    expect(mechanicsAnchor().x).not.toBe(77)
  })
})
