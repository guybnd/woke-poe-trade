// NOT RUN YET: written while the laptop couldn't run node, so there is no
// compose-fresh-poe2 or drops-poe2 file. `sh run.sh drops-poe2` makes them;
// then take the #[ignore] off the test in crates/loot/tests/drops.rs.
//
// What our PoE 2 filter does at every Strictness with every item of
// testing/fixtures/drops/poe2-levels.json. The fixture's own levels (`s`) are
// held to an older generator (poe2/shadow/own2.ts), so they aren't compared:
// this asks the filter the app composes now (helpers/poe2/poe2-filter.ts).
// Importing the corpus runs its own check here too.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, expect, it, vi } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { settleDoc } from '@/web/woke/loot-filter/match'
import { matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../../../../renderer/test/helpers/poe2/poe2-filter'
import { corpus2 } from '../../../../renderer/test/woke/poe2-strictness-corpus.test'
import { answers } from './answers'
import { saveJson, saveTexts } from './save'
import { HEADS, RENDERER } from './setup'

vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))

beforeAll(setupPoe2Filter)
afterAll(teardownPoe2Filter)

it('drops-poe2', () => {
  const held = JSON.parse(fs.readFileSync(path.resolve(RENDERER, '../testing/fixtures/drops/poe2-levels.json'), 'utf8')) as Array<{ k: string, a: number }>
  const all = new Map(corpus2().map(x => [`${x.k}@${x.a}`, x.facts]))
  const facts = held.map(h => all.get(`${h.k}@${h.a}`)!)
  expect(facts.filter(f => !f).length).toBe(0)
  const texts = () => HEADS.map((head, level) => ({ id: `std ${level}`, input: { level }, text: serializeFilter(poe2Filter(head)) }))
  const a = texts()
  saveTexts('compose-fresh-poe2', a, texts())
  saveJson('drops-poe2', () => ({ facts, filters: a.map(x => ({ id: x.id, answers: answers(settleDoc(parseFilter(x.text)), facts, (d, f) => matchItem2(d, f)) })) }))
})
