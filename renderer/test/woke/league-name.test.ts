// The price check title bar's short league name (web/background/league-name.ts).
import { describe, it, expect } from 'vitest'
import { shortLeagueName } from '@/web/background/league-name'

describe('short league name', () => {
  it.each([
    ['Conquerors of Wraeclast', 'Conquerors'],
    ['Rise of the Abyssal', 'Rise'],
    ['Dawn of the Hunt', 'Dawn'],
    ['Settlers of Kalguur', 'Settlers'],
    ['The Forbidden Sanctum', 'Forbidden'],
    ['Masters of Chaos (PL12345)', 'Masters'],
    ['A New Dawn (PL123)', 'New'],
    ['My Guild (PL2)', 'Guild'],
    ['Standard', 'Standard'],
    ['Hardcore', 'Hardcore'],
    ['Ruthless', 'Ruthless']
  ])('%s is one word', (id, short) => {
    expect(shortLeagueName(id)).toBe(short)
  })

  it('keeps the mode in front, short', () => {
    expect(shortLeagueName('HC Conquerors of Wraeclast')).toBe('HC Conquerors')
    expect(shortLeagueName('Hardcore Settlers of Kalguur')).toBe('HC Settlers')
    expect(shortLeagueName('SSF Standard')).toBe('SSF Standard')
    expect(shortLeagueName('HC SSF Settlers of Kalguur')).toBe('HC SSF Settlers')
    expect(shortLeagueName('Ruthless Settlers of Kalguur')).toBe('R Settlers')
  })
})
