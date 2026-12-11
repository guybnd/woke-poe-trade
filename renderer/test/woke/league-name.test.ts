// The price check title bar's short league name (web/background/league-name.ts).
import { describe, it, expect } from 'vitest'
import { shortLeagueName } from '@/web/background/league-name'

describe('short league name', () => {
  it('drops the "of <place>" part in PoE 2', () => {
    expect(shortLeagueName('Conquerors of Wraeclast')).toBe('Conquerors')
    expect(shortLeagueName('HC Conquerors of Wraeclast')).toBe('HC Conquerors')
  })

  it('does the same for PoE 1 leagues', () => {
    expect(shortLeagueName('Settlers of Kalguur')).toBe('Settlers')
    expect(shortLeagueName('Hardcore Settlers of Kalguur')).toBe('Hardcore Settlers')
    expect(shortLeagueName('Standard')).toBe('Standard')
    expect(shortLeagueName('Hardcore')).toBe('Hardcore')
  })

  it('keeps names that would lose their meaning, and private leagues', () => {
    expect(shortLeagueName('Rise of the Abyssal')).toBe('Rise of the Abyssal')
    expect(shortLeagueName('Dawn of the Hunt')).toBe('Dawn of the Hunt')
    expect(shortLeagueName('Masters of Chaos (PL12345)')).toBe('Masters of Chaos (PL12345)')
  })
})
