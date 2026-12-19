import { describe, expect, it } from 'vitest'
import { closestName } from '@/web/woke/search/search'

// Real names from each game's data: PoE 1 uniques and bases, PoE 2 uniques.
const POE1 = ['Three-step Assault', 'Shagreen Boots', 'Mageblood', "Watcher's Eye", 'Headhunter', 'Mirage', 'Mirror of Kalandra', 'Frenzy of Onslaught']
const POE2 = ['Kaltenhalt', 'Grip of Winter', 'Beyond Reach', 'Call of the Brotherhood', "Death's Hand", 'Frostbreath']

describe('closest name for a search that finds nothing', () => {
  it('finds the PoE 1 unique one letter off, whatever the spaces and hyphens', () => {
    expect(closestName(POE1, 'three step asault')).toBe('Three-step Assault')
    expect(closestName(POE1, 'mageblod')).toBe('Mageblood')
    expect(closestName(POE1, 'watchers eey')).toBe("Watcher's Eye")
    expect(closestName(POE1, 'haedhunter')).toBe('Headhunter')
  })

  it('finds the PoE 2 unique, also from the start of its name', () => {
    expect(closestName(POE2, 'kaltenhat')).toBe('Kaltenhalt')
    expect(closestName(POE2, 'kaltenhlt')).toBe('Kaltenhalt')
    expect(closestName(POE2, 'grip of wintr')).toBe('Grip of Winter')
    expect(closestName(POE2, 'frostbrea')).toBe('Frostbreath')
  })

  it('takes the same letters split another way, and a letter missed near the start', () => {
    expect(closestName(POE1, 'threestep assault')).toBe('Three-step Assault')
    expect(closestName(POE2, 'frost breath')).toBe('Frostbreath')
    expect(closestName(POE2, 'frostbra')).toBe('Frostbreath')
  })

  it('allows two letters only in long queries', () => {
    expect(closestName(POE1, 'mirrr of kalanda')).toBe('Mirror of Kalandra')
    expect(closestName(POE1, 'magbleod')).toBeNull()
  })

  it('guesses nothing for short, exact or far-off queries', () => {
    expect(closestName(POE1, 'mir')).toBeNull()
    expect(closestName(POE1, 'mira')).toBeNull()
    expect(closestName(POE1, 'zzzzzzzz')).toBeNull()
    expect(closestName([], 'kaltenhat')).toBeNull()
  })
})
