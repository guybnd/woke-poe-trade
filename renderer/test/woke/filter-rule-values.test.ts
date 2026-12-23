// A share code or an edited config can hold a compare or a value the builder
// never makes. Written out, the game refuses the whole filter: held back instead.
import { describe, expect, it } from 'vitest'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, newCondition, ruleProblem } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'

const rule = (key: string, op: string, ...values: string[]): OwnRule =>
  ({ id: 1, name: 'x', on: true, visibility: 'Show', patch: {}, conditions: [{ key, op, count: null, values }] })

const badCount = rule('ItemLevel', '==', '80')
badCount.conditions[0].count = 'abc' as unknown as number

describe.each([['PoE 1', CONDITION_KINDS], ['PoE 2', POE2_CONDITION_KINDS]])('%s own rules', (_game, kinds) => {
  it('are held back over a value or compare the game refuses', () => {
    for (const r of [rule('Corrupted', '', 'Yes'), rule('Corrupted', '', 'True', 'False'), rule('Rarity', '==', 'Epic'), rule('ItemLevel', '=>', '80'), rule('Class', 'is', 'Rings'), rule('BaseType', '>=', 'Gold Ring'), rule('ItemLevel', '>=', '80', 'junk'), badCount]) {
      expect(ruleProblem(r, undefined, kinds)).toMatch(/can't read/)
    }
  })

  it('are written when the builder made them', () => {
    for (const k of kinds) {
      const c = newCondition(k.key, kinds)
      if (!c.values.length) c.values = ['Rings']
      expect(ruleProblem({ ...rule('Class', ''), conditions: [c] }, undefined, kinds), k.key).toBeNull()
    }
    expect(ruleProblem(rule('Rarity', '<=', 'Rare'), undefined, kinds)).toBeNull()
  })
})
