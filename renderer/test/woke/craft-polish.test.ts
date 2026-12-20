// Craft polish (Guy, 17 Dec): the card's roll bars read and set a line's
// numbers in their ranges, and quality changes a weapon's numbers. Real lines
// from a PoE 1 and a PoE 2 item.
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import { rollsOf, noRange, spacedRange, setRoll, stepRoll } from '@/web/woke/craft/rolls'
import { weaponBaseOf, weaponWith, implicitLines } from '@/web/woke/craft/weapon'
import { defenceBaseOf, defenceWith } from '@/web/woke/craft/defence'

const FIX = join(__dirname, '../../../testing/fixtures')
const lineOf = (rel: string, re: RegExp) => readFileSync(join(FIX, rel), 'utf8').split(/\r?\n/).find(l => re.test(l))!

describe('roll bars', () => {
  // PoE 1: rare-body-armour-tiers.txt
  const life = lineOf('items/rare-body-armour-tiers.txt', /to maximum Life$/)
  // PoE 2: RareFlail.txt
  const phys = lineOf('poe2/RareFlail.txt', /increased Physical Damage$/)
  const speed = lineOf('poe2/RareFlail.txt', /increased Attack Speed$/)

  it('reads each number with its range, PoE 1 and PoE 2', () => {
    expect(life).toBe('+170(160-174) to maximum Life')
    expect(rollsOf(life)).toEqual([{ now: 170, lo: 160, hi: 174, step: 1 }])
    expect(rollsOf(phys)).toEqual([{ now: 160, lo: 155, hi: 169, step: 1 }])
    expect(rollsOf(speed)).toEqual([{ now: 26, lo: 26, hi: 28, step: 1 }])
  })

  it('shows the line without ranges, and spaces them for the tooltip', () => {
    expect(noRange(life)).toBe('+170 to maximum Life')
    expect(noRange(phys)).toBe('160% increased Physical Damage')
    expect(spacedRange(phys)).toBe('160 (155–169)% increased Physical Damage')
  })

  it('sets a roll in place and keeps it inside its range', () => {
    expect(setRoll(life, 0, 174)).toBe('+174(160-174) to maximum Life')
    expect(setRoll(phys, 0, 999)).toBe('169(155-169)% increased Physical Damage')
    expect(setRoll(phys, 0, 1)).toBe('155(155-169)% increased Physical Damage')
    // Two ranged numbers on one line: the second one moves alone.
    expect(setRoll('Adds 19(17-20) to 28(26-32) Cold Damage', 1, 32)).toBe('Adds 19(17-20) to 32(26-32) Cold Damage')
    // A range of one value isn't a roll: it is skipped when counting.
    expect(rollsOf('Adds 5(5-5) to 9(8-10) Fire Damage')).toEqual([{ now: 9, lo: 8, hi: 10, step: 1 }])
    expect(setRoll('Adds 5(5-5) to 9(8-10) Fire Damage', 0, 10)).toBe('Adds 5(5-5) to 10(8-10) Fire Damage')
  })

  it('steps by the range\'s own precision, and stops at its ends', () => {
    const r = rollsOf('0.6(0.5-0.9)% of Physical Attack Damage Leeched as Life')[0]
    expect(r.step).toBeCloseTo(0.1)
    expect(stepRoll(r, true)).toBeCloseTo(0.7)
    expect(stepRoll({ now: 174, lo: 160, hi: 174, step: 1 }, true)).toBe(174)
    expect(stepRoll({ now: 160, lo: 160, hi: 174, step: 1 }, false)).toBe(160)
  })
})

describe('quality', () => {
  it('raises a PoE 2 weapon\'s physical damage: 20% on the flail adds to its DPS', () => {
    const text = readFileSync(join(FIX, 'poe2/RareFlail.txt'), 'utf8')
    const lines = [phys(text)]
    const base = weaponBaseOf(text, lines)!
    expect(base.quality).toBe(0)
    const at0 = weaponWith(base, lines)!
    const at20 = weaponWith({ ...base, quality: 20 }, lines)!
    expect(at0.damage.physical).toEqual([40, 150])
    expect(at20.pdps).toBeGreaterThan(at0.pdps)
    // (1 + (160 + 20) / 100) / (1 + 160 / 100): the same base, 20 more increased.
    // Quality is its own multiplier (live listings, 20 Dec): x1.2 at 20%.
    expect(at20.pdps / at0.pdps).toBeCloseTo(1.2, 2)
  })

  it('raises a PoE 1 body armour\'s energy shield at 20%', () => {
    const text = readFileSync(join(FIX, 'items/rare-body-armour-tiers.txt'), 'utf8')
    const lines = ['96% increased Energy Shield', '+170 to maximum Life', '+47% to Fire Resistance']
    const base = defenceBaseOf(text, lines, implicitLines(text))!
    expect(base.quality).toBe(0)
    const at0 = defenceWith(base, lines)
    const at20 = defenceWith({ ...base, quality: 20 }, lines)
    expect(at0.es).toBe(1050)
    expect(at20.es).toBeGreaterThan(1050)
    expect(at20.es / at0.es).toBeCloseTo(1.2, 2)
  })
})

function phys (text: string) { return text.split(/\r?\n/).find(l => /increased Physical Damage$/.test(l))!.replace(/\(\d+-\d+\)/, '') }
