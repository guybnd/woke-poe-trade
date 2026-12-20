// Prefix/suffix sides in the shipped mod data match the game files (Guy, 21 Dec:
// "any other such critical mistakes?").
import { describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const read = (p: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', p), 'utf8'))

describe('PoE 2: Essence of the Abyss adds a prefix or a suffix (EssenceMods OutcomeMods, 50/50)', () => {
  const f = read('poe2/mod-tiers.json')
  it('every equipment kind lists it on both sides', () => {
    const name = f.words.indexOf('Essence of the Abyss')
    const kinds = Object.entries(f.classes as Record<string, { essence: number[][] }>)
      .filter(([, c]) => c.essence.some(r => r[4] === name))
    expect(kinds.length).toBeGreaterThan(40)
    for (const [kind, c] of kinds) {
      const sides = new Set(c.essence.filter(r => r[4] === name).map(r => r[0]))
      expect([...sides].sort(), kind).toEqual([1, 2])
    }
  })
})

describe('PoE 1: Delve "of Damage is taken from Mana before Life" on body armours is a prefix only', () => {
  const f = read('mod-tiers.json')
  it('no stale suffix row carried over', () => {
    for (const [kind, rows] of Object.entries(f.more as Record<string, Array<[number, string, number, number]>>)) {
      if (!kind.startsWith('Body_Armours')) continue
      const fam = rows.filter(r => r[1] === 'delve:DamageRemovedFromManaBeforeLife')
      expect(fam.length, kind).toBeGreaterThan(0)
      expect(fam.every(r => r[2] === 1), kind).toBe(true)
    }
  })
})
