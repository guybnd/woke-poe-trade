// Megalomaniac in PoE 2 against the real trade2 stat list
// (testing/fixtures/poe2-trade2/stats.json, from trade2's /data/stats): every
// notable it searches is an "Allocates <name>" option there under the same
// number, so a search finds that notable and no other. The app's own copy of the
// options (stats.ndjson) and the passive tree are checked in poe2-megalo.test.ts.
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fixture } from '../helpers/game-data'
import { ALLOCATES_REF, ALLOCATES_STAT, allocatesPick, poe2NotablePool, poe2MegaloQuery } from '@/web/woke/megalo/poe2/pool'
import type { TreeNodeLike } from '@/web/woke/megalo/poe2/pool'

const DATA = join(__dirname, '../../public/data/poe2')
const tree = JSON.parse(readFileSync(join(DATA, 'passive-tree.json'), 'utf8')) as { nodes: TreeNodeLike[] }
const allocates = readFileSync(join(DATA, 'en/stats.ndjson'), 'utf8').split('\n').filter(Boolean)
  .map(l => JSON.parse(l) as { ref: string, matchers: Array<{ value?: number }> })
  .find(s => s.ref === ALLOCATES_REF)!
// Until the trade site opens for 1.0, the app's trade lists (stats.ndjson, the trade2
// fixture) are 0.5's while the tree is 1.0's, and 1.0 gave some old option numbers to
// new notables (Armed Force's number was Splintering Force's). The app searches by
// number, which the 1.0 trade site reads as the 1.0 notable, so the search is right;
// only the names in the old lists disagree. The launch rebuild of the lists ends this.
const ARMED_FORCE = tree.nodes.find(n => n.name === 'Armed Force')
const TRADE_LISTS_BEHIND = ARMED_FORCE != null && !allocates.matchers.some(m => m.value === ARMED_FORCE.id && /Armed Force$/.test(String((m as { string?: string }).string)))
// Anoint-only notables (noExplicit) aren't Megalomaniac options.
const options = new Set(allocates.matchers.filter(m => !(m as { noExplicit?: true }).noExplicit).map(m => m.value).filter((v): v is number => typeof v === 'number'))

// trade2's "Allocates X" rows: option number -> notable name.
const trade2 = new Map<number, string>()
for (const [id, text] of JSON.parse(fixture('poe2-trade2/stats.json')) as Array<[string, string]>) {
  const m = new RegExp(`^${ALLOCATES_STAT.replace('.', '\\.')}\\|(\\d+)$`).exec(id)
  if (m) trade2.set(Number(m[1]), text.replace(/^Allocates /, ''))
}

describe('PoE 2 Megalomaniac on the real trade2 options', () => {
  const { pool, hash } = poe2NotablePool(tree.nodes, options)

  it('trade2 has the "Allocates" options', () => {
    expect(trade2.size).toBeGreaterThan(800)
  })

  it.skipIf(TRADE_LISTS_BEHIND)('every notable searched is a trade2 option, under its own name', () => {
    const missing: string[] = []
    const renamed: string[] = []
    for (const n of pool) {
      const id = hash.get(n.name)!
      const name = trade2.get(id)
      if (name == null) missing.push(n.name)
      // A second notable of the same name carries its first line after it.
      else if (name !== n.name.replace(/ \(.*\)$/, '')) renamed.push(`${n.name} -> ${name}`)
    }
    expect(missing).toEqual([])
    expect(renamed).toEqual([])
  })

  it('a search of real notables asks trade2 for those option numbers', () => {
    const picks = ['Void', ...pool.slice(0, 2).map(n => n.name)]
    const json = JSON.stringify(poe2MegaloQuery(picks.map(n => allocatesPick(hash.get(n)!, 50)), { mode: 'count', need: 2, minWeight: 0, maxDiv: null }))
    for (const n of picks) {
      expect(json).toContain(String(hash.get(n)))
      expect(trade2.get(hash.get(n)!)).toBe(n)
    }
  })
})
