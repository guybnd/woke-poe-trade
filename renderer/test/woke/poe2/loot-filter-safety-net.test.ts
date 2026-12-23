// PoE 2's safety net judges every item PoE 2's data knows with the live
// filter's matcher (match.ts), the one Alt+F uses. Its samples carry a socket
// count, which is what makes that matcher read Sockets and the like as PoE 2.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { safetyNet2 } from '@/web/woke/loot-filter/poe2/safety2'
import { facts2, readLists2 } from '@/web/woke/loot-filter/item-lists2'
import type { Lists2 } from '@/web/woke/loot-filter/item-lists2'
import { poe2, poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

const DIV = 100
let lists: Lists2
beforeAll(async () => { await setupPoe2Filter(); lists = readLists2(poe2.items) }, 60_000)
afterAll(teardownPoe2Filter)

const net = (doc: ReturnType<typeof parseFilter>, chaos: Record<string, number>, on = true) =>
  safetyNet2(doc, { lists, prices: { divine: DIV, item: n => chaos[n] ?? null, unique: () => null }, line: { on, minDiv: 0.1 } })
const orb = (name: string, stackSize = 1) =>
  facts2({ name, baseType: name, itemClass: 'Stackable Currency', rarity: 'Normal', stackSize, identified: true, corrupted: false, areaLevel: 82 })

describe('PoE 2 safety net on stackables', () => {
  it('an orb a step hides at Uber plus strict: listed once it is priced over the line, or by the stack', () => {
    const doc = poe2Filter('6-UBER-PLUS-STRICT')
    const name = 'Orb of Transmutation'
    const m = matchItem(doc, orb(name))
    expect(m.visibility).toBe('Hide')
    // Your priced Loot steps hide it by choice: the net leaves those alone.
    expect(m.final?.block.type).toBe('woke->currency')
    expect(net(doc, { [name]: 5 * DIV }).plain).toEqual([])
    const hidesAll = parseFilter('Hide\n\tClass == "Stackable Currency"\n')
    expect(net(hidesAll, { [name]: 5 * DIV })).toEqual({ plain: [name], unique: [] })
    expect(net(hidesAll, { [name]: 0.025 * DIV })).toEqual({ plain: [], unique: [], stacks: { 5: [name] } })
    expect(net(hidesAll, { [name]: 5 * DIV }, false)).toEqual({ plain: [], unique: [] })
  })

  it('no divine price: nothing is listed', () => {
    const hidesAll = parseFilter('Hide\n\tClass == "Stackable Currency"\n')
    expect(safetyNet2(hidesAll, { lists, prices: { divine: null, item: () => 5 * DIV, unique: () => null }, line: { on: true, minDiv: 0.1 } })).toEqual({ plain: [], unique: [] })
    expect(safetyNet2(hidesAll, null)).toEqual({ plain: [], unique: [] })
  })

  it('what your own rule hides stays hidden', () => {
    const name = 'Omen of Sinistral Alchemy'
    expect(lists.omens).toContain(name)
    const hide = (type: string) => parseFilter(`Hide # $type->${type} $tier->r1\n\tBaseType == "${name}"\nShow\n`)
    expect(net(hide('currency'), { [name]: 2 * DIV }).plain).toEqual([name])
    expect(net(hide('woke->rule'), { [name]: 2 * DIV }).plain).toEqual([])
  })

  it('a unique base the reference filter hides at Uber plus strict is listed as a unique once one on it is worth it', () => {
    const doc = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/filters/neversink2/6-UBER-PLUS-STRICT.filter.gz'))).toString('utf8'))
    const base = [...lists.uniquesOn.keys()].find(b => matchItem(doc, facts2({ name: b, baseType: b, rarity: 'Unique', identified: false, corrupted: false, itemLevel: 82, areaLevel: 82 })).visibility === 'Hide')!
    expect(base).toBeTruthy()
    const worth = (chaos: number) => safetyNet2(doc, { lists, prices: { divine: DIV, item: () => null, unique: (_n, b) => b === base ? chaos : null }, line: { on: true, minDiv: 0.1 } })
    expect(worth(5 * DIV)).toEqual({ plain: [], unique: [base] })
    expect(worth(0.05 * DIV)).toEqual({ plain: [], unique: [] })
  })

  it('an orb has no rune sockets: a rule on sockets reads as the PoE 2 matcher reads it', () => {
    const doc = (n: string) => parseFilter(`Hide\n\tBaseType == "Divine Orb"\n\tSockets ${n}\nShow\n`)
    expect(matchItem(doc('== 0'), orb('Divine Orb')).visibility).toBe('Hide')
    expect(net(doc('== 0'), { 'Divine Orb': DIV }).plain).toEqual(['Divine Orb'])
    expect(net(doc('>= 1'), { 'Divine Orb': DIV }).plain).toEqual([])
  })
})
