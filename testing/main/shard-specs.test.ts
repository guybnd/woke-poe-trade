// How the overlay specs split over CI's fake-game jobs (testing/tools/shard-specs.mjs).
import { describe, expect, it } from 'vitest'
import { execFileSync } from 'child_process'
import path from 'path'
// @ts-expect-error plain JS
import { allSpecs, shardSpecs, specTimes } from '../tools/shard-specs.mjs'

const tool = path.resolve(__dirname, '../tools/shard-specs.mjs')
const run = (...args: string[]) => execFileSync(process.execPath, [tool, ...args], { encoding: 'utf8' }).trim().split(' ').filter(Boolean)

describe('shardSpecs', () => {
  it('runs every spec there is in exactly one part, both games\' included', () => {
    const parts = [1, 2, 3, 4].flatMap(n => run(`${n}/4`))
    expect([...parts].sort()).toEqual([...allSpecs()].sort())
    expect(parts).toContain('e2e/poe2-price-check.spec.ts')
    expect(parts).toContain('e2e/price-check.spec.ts')
  })

  it('evens the parts out by time, whatever the names', () => {
    const times = { 'a.spec.ts': 100, 'b.spec.ts': 90, 'c.spec.ts': 10, 'd.spec.ts': 10, 'e.spec.ts': 10 }
    expect(shardSpecs(Object.keys(times), times, 2)).toEqual([['a.spec.ts', 'd.spec.ts'], ['b.spec.ts', 'c.spec.ts', 'e.spec.ts']])
  })

  it('a spec with no time yet still runs, and a pull request\'s list splits alone', () => {
    expect(shardSpecs(['e2e/new.spec.ts', 'e2e/b.spec.ts'], { 'b.spec.ts': 5 }, 2).flat().sort()).toEqual(['e2e/b.spec.ts', 'e2e/new.spec.ts'])
    expect(run('1/4', 'e2e/toolkit.spec.ts', 'e2e/in-game.spec.ts')).toHaveLength(1)
    expect(run('4/4', 'e2e/toolkit.spec.ts', 'e2e/in-game.spec.ts')).toEqual([])
  })

  it('reads seconds per spec from a report, first tries only', () => {
    const test = (ms: number[]) => ({ results: ms.map(duration => ({ duration })) })
    expect(specTimes({ suites: [{ file: 'a.spec.ts', specs: [{ tests: [test([2000, 9000])] }], suites: [{ file: 'a.spec.ts', specs: [{ file: 'a.spec.ts', tests: [test([1400])] }] }] }] })).toEqual({ 'a.spec.ts': 3 })
  })
})
