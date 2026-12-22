// PoE 2's matcher on a settled doc walks only the rules that could take the
// item (match.ts's index, as PoE 1's matchItem has done since PR 1213). It
// must pick the same rule as walking every rule. Checked on the reference
// filter's 1.0 files at two strictness levels, for every item the sweep makes
// (currency, uniques, gear bases, waystones, gems, gold), at two area levels.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { settleDoc, walkBlocks } from '@/web/woke/loot-filter/match'
import type { MatchResult } from '@/web/woke/loot-filter/match'
import { evalBlock2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import type { ItemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { sweepSamples } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'

const FIX = path.join(__dirname, '../../../../testing/fixtures/filters/neversink2-1.0')
const LEVELS = ['0-SOFT', '4-VERY-STRICT']
const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const samples = sweepSamples(readLists2(items))

// The walk before the index: every rule, every condition.
const walkAll = (doc: FilterDoc, facts: ItemFacts2): MatchResult => walkBlocks(doc.blocks, b => evalBlock2(b, facts))
const shape = (m: MatchResult) => ({
  final: m.final ? m.final.block.line : null,
  finalConds: m.final?.conditions.map(c => c.result),
  layers: m.layers.map(l => l.block.line),
  uncertain: m.uncertain.map(u => [u.block.line, u.conditions.map(c => c.result)]),
  visibility: m.visibility,
  actions: m.actions
})

describe('PoE 2 matcher index', () => {
  it('has samples to check', () => {
    expect(samples.length).toBeGreaterThan(1000)
  })
  for (const level of LEVELS) {
    it(`${level}: the indexed walk picks the same rule as walking every rule`, () => {
      const doc = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `${level}.filter.gz`))).toString('utf8'))
      const settled = settleDoc({ ...doc })
      let checked = 0
      const differ: string[] = []
      for (const s of samples) {
        for (const areaLevel of [65, 82]) {
          const facts = { ...s.facts, areaLevel }
          if (JSON.stringify(shape(matchItem2(settled, facts))) !== JSON.stringify(shape(walkAll(doc, facts)))) differ.push(`${s.key} at area ${areaLevel}`)
          checked++
        }
      }
      expect(differ).toEqual([])
      expect(checked).toBeGreaterThan(2000)
    })
  }
})
