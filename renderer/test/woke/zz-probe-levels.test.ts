import { it, beforeAll } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { applyWeights, defaultWeights } from '@/web/woke/loot-filter/weights'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'
beforeAll(loadGameData, 60000)
const SEMI = neverSink('2-SEMI-STRICT')
it('probe size', () => {
  for (const level of [undefined, 0, 1, 2]) {
    const doc = parseFilter(SEMI)
    const w = defaultWeights(); w.on = true; (w as any).level = level
    const c = applyWeights(doc, w)!
    const text = serializeFilter(doc)
    console.log('LEVEL', level, 'blocks', c.blocks.length, 'bytes', text.length - SEMI.length, 'soft pins', c.blocks.filter(b => /white and magic at Soft/.test(b.comment ?? '')).length)
  }
}, 300000)
