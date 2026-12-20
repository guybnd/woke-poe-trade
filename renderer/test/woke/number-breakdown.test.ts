// With Alt held, a tooltip's big numbers break down into base, flat, increased
// and quality. Numbers below are live listings from 20 Dec, both games.
import { describe, expect, it } from 'vitest'
import { breakdown } from '@/web/woke/ui/tooltip/number-breakdown'

const total = (steps: ReturnType<typeof breakdown>) => steps?.find(s => s.total)?.value
const base = (steps: ReturnType<typeof breakdown>) => steps?.[0].value

describe('number breakdown', () => {
  it('PoE 2 Morior Invictus: 832 Armour from 182 base, 281% and Q20', () => {
    const s = breakdown('ar', '832', ['281% increased Armour, Evasion and Energy Shield', '+61 to maximum Life per Socket filled'], 20, [182, 182])
    expect(base(s)).toBe('182')
    expect(s?.map(x => x.label)).toEqual(['Base', 'Increased (1 mod)', 'Quality', 'Shown'])
    expect(s?.[1].value).toBe('+281% (×3.81)')
    expect(total(s)).toBe('832')
  })

  it('PoE 2 Morior Invictus: Energy Shield from the same mod, no quality', () => {
    const s = breakdown('es', '207', ['315% increased Armour, Evasion and Energy Shield'], 0, [50, 50])
    expect(base(s)).toBe('50')
  })

  it('PoE 1 Belly of the Beast: 765 Armour at Q20 works back to a base in its roll range', () => {
    const s = breakdown('ar', '765', ['151% increased Armour', '36% increased maximum Life'], 20, [254, 292])
    expect(base(s)).toBe('254 (rolls 254-292)')
    expect(total(s)).toBe('765')
  })

  it('PoE 1 Starforge: damage range at Q20', () => {
    const s = breakdown('ph', '433-901', ['482% increased Physical Damage'], 20, [62, 129])
    expect(base(s)).toBe('62-129')
    expect(total(s)).toBe('433-901')
  })

  it('takes flat defence and added damage off before the increased', () => {
    const ar = breakdown('ar', '300', ['+50 to Armour', '100% increased Armour'], 0)
    expect(ar?.map(x => `${x.label}: ${x.value}`)).toEqual(['Base: 100', 'Flat from mods: +50', 'Increased (1 mod): +100% (×2.00)', 'Shown: 300'])
    const ph = breakdown('ph', '84-160', ['Adds 10 to 20 Physical Damage', '100% increased Physical Damage'], 0)
    expect(base(ph)).toBe('32-60')
  })

  it('leaves quality out where an enchant says it does not count', () => {
    const s = breakdown('ar', '400', ['100% increased Armour', 'Quality does not increase Defences'], 20)
    expect(base(s)).toBe('200')
    expect(s?.some(x => x.label === 'Quality')).toBe(false)
  })

  it('is null when nothing changes the number or it has none', () => {
    expect(breakdown('ar', '182', ['+40 to maximum Life'], 0)).toBeNull()
    expect(breakdown('ev', 'n/a', ['50% increased Evasion Rating'], 0)).toBeNull()
  })

  it('leaves other numbers alone: Armour mods do not touch Evasion', () => {
    expect(breakdown('ev', '300', ['100% increased Armour'], 0)).toBeNull()
  })
})
