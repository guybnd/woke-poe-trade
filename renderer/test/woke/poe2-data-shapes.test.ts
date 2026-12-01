// The PoE 2 data refresh (scripts/refresh-poe2-all.mjs, WOKEPOET-736: one
// command for 1.0 on Dec 11). The shipped data has the shapes the readers were
// built for (testing/fixtures/poe2-data-shapes.json), so a refresh merged by
// hand without its report still fails here when a file's shape moved.
import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
import {
  FILES, NINJA_READ, compareIds, idList, compareShapes, currentShapes, ninjaShape, ninjaTypes, readShapes, shapeOf
} from '../../scripts/poe2-data-shape.mjs'
import { POE2_EXCHANGE_TYPES, POE2_ITEM_TYPES } from '@/web/background/poe2/ninja'

const ROOT = path.join(__dirname, '../../..')

describe('PoE 2 data shapes', () => {
  it('every shipped PoE 2 data file has the shape its readers expect', async () => {
    const expected = readShapes()
    const now = await currentShapes()
    for (const [file, shape] of Object.entries(now)) {
      // On failure: a reader may read nothing. Fix the reader (or the build),
      // then `npm run poe2-refresh -- --report-only --accept-shapes`.
      expect({ file, ...compareShapes(expected[file] ?? [], shape) }).toEqual({ file, added: [], removed: [] })
    }
  })

  it('the refresh covers every PoE 2 data file', () => {
    const dir = path.join(ROOT, 'renderer/public/data/poe2')
    const shipped = fs.readdirSync(dir, { recursive: true }).map(f => String(f).replace(/\\/g, '/'))
      .filter(f => /\.(json|ndjson|js)$/.test(f)).map(f => `renderer/public/data/poe2/${f}`)
    expect(shipped.filter(f => !(f in FILES))).toEqual([])
  })

  it('reads keyed lists as one entry, so a new id is not a new field', () => {
    const shape = (v: unknown, maps: string[] = []) => [...shapeOf(v, maps)].sort()
    expect(shape({ areas: { G1_1: { level: 1 }, G1_2: { level: 2, act: 1 } } }, ['areas'])).toEqual(
      ['.: object', 'areas.*.act: number', 'areas.*.level: number', 'areas.*: object', 'areas: object'])
    // Numeric keys (node ids) count as keyed without being named.
    expect(shape({ o: { 12: 1, 345: 2 } })).toEqual(['.: object', 'o.*: number', 'o: object'])
    expect(shape([{ a: [1, 'x'] }, { a: null }])).toEqual(['.: array', '[].a: array', '[].a: null', '[].a[]: number', '[].a[]: string', '[]: object'])
  })

  it('reports ids added, removed and changed', () => {
    expect(compareIds({ a: '1', b: '2' }, { a: '9', c: '3' })).toEqual({ added: ['c'], removed: ['b'], changed: ['a'] })
    expect(compareShapes(['x: string'], ['x: number'])).toEqual({ removed: ['x: string'], added: ['x: number'] })
  })

  it('counts every row of an id that repeats, whatever their order', () => {
    expect(idList([['Ring', 'b'], ['Amulet', 'x'], ['Ring', 'a']])).toEqual({ Ring: 'a', 'Ring #2': 'b', Amulet: 'x' })
    expect(idList([['Ring', 'a'], ['Ring', 'b']])).toEqual(idList([['Ring', 'b'], ['Ring', 'a']]))
  })
})

describe('poe.ninja PoE 2 reply shapes', () => {
  const fixtures = path.join(ROOT, 'testing/fixtures/poe2-ninja')
  const kindOf = (f: string) => (POE2_EXCHANGE_TYPES as readonly string[]).includes(f.replace('.json', '')) ? 'exchange' : 'item'

  it('reads the category lists from ninja.ts as the app has them', () => {
    expect(ninjaTypes(ROOT)).toEqual({ exchange: [...POE2_EXCHANGE_TYPES], item: Object.keys(POE2_ITEM_TYPES) })
  })

  it('the saved replies and the last live ones have every field the reader uses', () => {
    const expected = readShapes()
    for (const f of fs.readdirSync(fixtures)) {
      const kind = kindOf(f)
      const shape = ninjaShape(JSON.parse(fs.readFileSync(path.join(fixtures, f), 'utf8')))
      expect({ f, missing: NINJA_READ[kind].filter(l => !shape.includes(l)) }).toEqual({ f, missing: [] })
    }
    for (const kind of ['exchange', 'item'] as const) {
      expect(NINJA_READ[kind].filter(l => !expected[`poe.ninja ${kind} replies`].includes(l))).toEqual([])
    }
  })
})
