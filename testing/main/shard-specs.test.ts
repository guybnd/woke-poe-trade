// How the overlay specs split over CI's fake-game jobs (testing/tools/shard-specs.mjs).
import { describe, expect, it } from 'vitest'
import { execFileSync } from 'child_process'
import fs from 'fs'
import path from 'path'
// @ts-expect-error plain JS
import { partsFor, shardSpecs, specTimes, PART_SECONDS } from '../tools/shard-specs.mjs'

const tool = path.resolve(__dirname, '../tools/shard-specs.mjs')
const run = (...args: string[]) => execFileSync(process.execPath, [tool, ...args], { encoding: 'utf8' }).trim().split(' ').filter(Boolean)

describe('shardSpecs', () => {
  it('runs every spec there is in exactly one part, both games\' included', () => {
    const parts = [1, 2, 3, 4].flatMap(n => run(`${n}/4`))
    // Everything Playwright itself would run, subfolders and other endings too.
    const all = (fs.readdirSync(path.resolve(__dirname, '../e2e'), { recursive: true }) as string[])
      .map(f => `e2e/${f.replace(/\\/g, '/')}`).filter(f => /\.(spec|test)\.[cm]?[jt]sx?$/.test(f))
    expect(all.length).toBeGreaterThan(200)
    expect([...parts].sort()).toEqual(all.sort())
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

  it('leaves out a spec the pull request deleted, and never passes on nothing', () => {
    expect([1, 2, 3, 4].flatMap(n => run(`${n}/4`, 'e2e/deleted-long-ago.spec.ts', 'e2e/toolkit.spec.ts'))).toEqual(['e2e/toolkit.spec.ts'])
    expect(() => execFileSync(process.execPath, [tool, '1/4', 'e2e/deleted-long-ago.spec.ts'], { stdio: 'pipe' })).toThrow()
  })

  it('takes as many parts as the tests fill, one to four', () => {
    const times = { 'a.spec.ts': PART_SECONDS, 'b.spec.ts': 1, 'c.spec.ts': PART_SECONDS * 9 }
    expect(partsFor(['e2e/b.spec.ts'], times, 4)).toBe(1)
    expect(partsFor(['e2e/a.spec.ts'], times, 4)).toBe(1)
    expect(partsFor(['e2e/a.spec.ts', 'e2e/b.spec.ts'], times, 4)).toBe(2)
    expect(partsFor(['e2e/c.spec.ts'], times, 4)).toBe(4)
    expect(run('--parts', '4', 'e2e/toolkit.spec.ts', 'e2e/in-game.spec.ts')).toEqual(['1'])
    expect(() => execFileSync(process.execPath, [tool, '--parts', '4'], { stdio: 'pipe' })).toThrow()
  })

  it('reads seconds per spec from a report, first tries only', () => {
    const test = (ms: number[]) => ({ results: ms.map(duration => ({ duration })) })
    expect(specTimes({ suites: [{ file: 'a.spec.ts', specs: [{ tests: [test([2000, 9000])] }], suites: [{ file: 'a.spec.ts', specs: [{ file: 'a.spec.ts', tests: [test([1400])] }] }] }] })).toEqual({ 'a.spec.ts': 3 })
  })
})
