// Loot filter share codes carry their game: another game's code is refused,
// never half applied; and part of a PoE 2 code keeps its prices and steps.
import { describe, it, expect, vi, afterEach } from 'vitest'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { decodeChanges, encodeChanges, packCode } from '@/web/woke/loot-filter/share'
import { mergeParts, partCounts } from '@/web/woke/loot-filter/share-parts'
import type { SharePart } from '@/web/woke/loot-filter/share-parts'
import { divReset } from '@/web/woke/loot-filter/currency-weights'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))

afterEach(() => { lootGame.value = 'poe1' })
const cats: Record<string, string> = { 'Chaos Orb': 'orbs2', 'Divine Orb': 'orbs' }
const catOf = (n: string) => cats[n]
const PREFIXES = { deflate: 'WOKEF1.', plain: 'WOKEF0.' }
// A code as the app made them before 2026-12-23: no game in it.
const unmarked = (presets: ReturnType<typeof defaultPresets>, more: object = {}) => packCode({ v: 2, edits: [], rules: [], locks: [], presets, ...more }, PREFIXES)
const POE1_CODE = 'That is a PoE 1 loot filter code: import it in PoE 1'
const POE2_CODE = 'That is a PoE 2 loot filter code: import it in PoE 2'
// What ShareBox.vue makeCode sends.
const share = (presets: ReturnType<typeof defaultPresets>, parts: SharePart[]) => encodeChanges({
  edits: [], rules: [], locks: [], parts, name: 'Mapping', presets: mergeParts(defaultPresets(), presets, parts, catOf)
})
// A PoE 2 filter in use: its prices are already in chaos (store.ts's divV watch).
function poe2Presets () {
  lootGame.value = 'poe2'
  const p = defaultPresets()
  p.currency.on = true
  divReset(p.currency)
  return p
}

describe('a share code and its game', () => {
  it('a PoE 2 code does not import into PoE 1', async () => {
    const code = await share(poe2Presets(), ['loot'])
    lootGame.value = 'poe1'
    const mine = defaultPresets()
    const got = await decodeChanges(code).then(s => mergeParts(mine, s.presets, ['loot'], catOf).currency.from.join(' '), (e: Error) => e.message)
    // Refused, as the message in share.ts says; not PoE 1 steps swapped for PoE 2's 0.1c, 0.3c, 1c, 6c.
    expect(got).toMatch(/PoE 2/)
  })

  it('a PoE 1 code does not import into PoE 2', async () => {
    const p = defaultPresets()
    p.currency.on = true
    const code = await share(p, ['loot'])
    lootGame.value = 'poe2'
    const got = await decodeChanges(code).then(s => mergeParts(poe2Presets(), s.presets, ['loot'], catOf).currency.from.join(' '), (e: Error) => e.message)
    expect(got).toMatch(/PoE 1/)
  })

  it('PoE 2: only the Currency part, as a new profile, keeps its prices and steps', async () => {
    const p = poe2Presets()
    p.currency.items = { 'Chaos Orb': { price: 3 } }
    p.currency.rulers = { currency: [0.2, 0.5, 2, 5, 20] }
    const s = await decodeChanges(await share(p, ['currency']))
    // ShareBox.vue asNew: into a blank profile's presets...
    const got = mergeParts(defaultPresets(), s.presets, ['currency'], n => s.itemCats?.[n] ?? catOf(n)).currency
    expect(got.items).toEqual({ 'Chaos Orb': { price: 3 } })
    // ...then switchProfile, whose divV watch (store.ts:133) runs this.
    if (got.divV !== 2) divReset(got)
    expect({ items: got.items, ruler: got.rulers.currency }).toEqual({ items: { 'Chaos Orb': { price: 3 } }, ruler: [0.2, 0.5, 2, 5, 20] })
  })

  it('PoE 2: a PoE 1 code\'s main Loot part leaves my own item prices alone', async () => {
    const p = defaultPresets()
    p.currency.on = true
    const code = await share(p, ['loot'])
    const mine = poe2Presets()
    mine.currency.items = { 'Chaos Orb': { price: 3 } }
    const s = await decodeChanges(code).catch(() => null)
    const got = s ? mergeParts(mine, s.presets, ['loot'], catOf).currency : mine.currency
    if (got.divV !== 2) divReset(got)
    expect(got.items).toEqual({ 'Chaos Orb': { price: 3 } })
  })

  it('a code from before codes said their game: told by the settings in it', async () => {
    const one = await unmarked(defaultPresets())
    const two = await unmarked(poe2Presets())
    lootGame.value = 'poe2'
    await expect(decodeChanges(two)).resolves.toBeTruthy()
    await expect(decodeChanges(one)).rejects.toThrow(POE1_CODE)
    lootGame.value = 'poe1'
    await expect(decodeChanges(one)).resolves.toBeTruthy()
    await expect(decodeChanges(two)).rejects.toThrow(POE2_CODE)
  })

  it('an old PoE 2 code with the weight defaults of its day is still told as PoE 2\'s', async () => {
    const one = defaultPresets()
    lootGame.value = 'poe2'
    const p = defaultPresets()
    // Only the weights tell: no PoE 2 currency settings in it.
    p.currency = one.currency
    Object.assign(p.weights.mult, { i68: 1, i75: 1, i86: 3, r1: 12, r2: 4, r3: 1.2 })
    const code = await unmarked(p, { parts: ['gear'] })
    lootGame.value = 'poe1'
    await expect(decodeChanges(code)).rejects.toThrow(/PoE 2/)
  })

  it('an old PoE 1 code with Rare weights set by hand still imports, even where a few match PoE 2\'s', async () => {
    const p = defaultPresets()
    // Item level left out of it, drop tiers and rank 1 worth more.
    Object.assign(p.weights.mult, { i68: 1, i75: 1, mt2: 2, mt3: 3, mt4: 4, mt5: 6, r1: 12 })
    await expect(decodeChanges(await unmarked(p, { parts: ['gear'] }))).resolves.toMatchObject({ presets: { weights: { mult: { mt3: 3, r1: 12 } } } })
  })

  it('an old code of rules only: told by a condition or class one game has', async () => {
    const rule = (key: string, values: string[]) => ({ rules: [{ id: 1, name: 'Mine', on: true, visibility: 'Show', patch: {}, conditions: [{ key, op: '>=', count: null, values }] }], presets: {} })
    const none = defaultPresets()
    const waystones = await unmarked(none, rule('WaystoneTier', ['15']))
    const maps = await unmarked(none, rule('MapTier', ['16']))
    const rings = await unmarked(none, rule('Class', ['Rings']))
    await expect(decodeChanges(waystones)).rejects.toThrow(POE2_CODE)
    await expect(decodeChanges(maps)).resolves.toMatchObject({ rules: [{ name: 'Mine' }] })
    await expect(decodeChanges(rings)).resolves.toBeTruthy()
    lootGame.value = 'poe2'
    await expect(decodeChanges(waystones)).resolves.toMatchObject({ rules: [{ name: 'Mine', conditions: [{ key: 'WaystoneTier' }] }] })
    await expect(decodeChanges(maps)).rejects.toThrow(POE1_CODE)
    // Nothing in it tells: still imports in both.
    await expect(decodeChanges(rings)).resolves.toBeTruthy()
  })

  it('PoE 2: an old code of the Currency part alone, which never said its unit, keeps its prices', async () => {
    const p = poe2Presets()
    const presets = mergeParts(defaultPresets(), p, ['currency'], catOf)
    presets.currency.items = { 'Chaos Orb': { price: 3 } }
    delete presets.currency.divV
    const s = await decodeChanges(await unmarked(presets, { parts: ['currency'] }))
    const mine = poe2Presets()
    mine.currency.items = { 'Divine Orb': { price: 300 } }
    const got = mergeParts(mine, s.presets, ['currency'], () => 'orbs2').currency
    expect(got).toMatchObject({ divV: 2, items: { 'Chaos Orb': { price: 3 } } })
  })

  it('PoE 2: a code from before prices were in chaos still loses its old prices, not mine', async () => {
    lootGame.value = 'poe2'
    // As the app shared one until 2026-12-19: exalt steps, no unit.
    const old = defaultPresets()
    old.currency.from = [1, 3, 10, 60]
    old.currency.rulers = {}
    old.currency.items = { 'Chaos Orb': { price: 40, step: 4 } }
    const s = await decodeChanges(await unmarked(old, { parts: ['currency'] }))
    const mine = poe2Presets()
    mine.currency.from = [0.2, 0.6, 2, 9]
    mine.currency.items = { 'Rune of Mine': { price: 300 } }
    const got = mergeParts(mine, s.presets, ['currency'], n => n === 'Chaos Orb' ? 'orbs2' : 'runes2x').currency
    expect(got).toMatchObject({ divV: 2, from: [0.2, 0.6, 2, 9], items: { 'Chaos Orb': { step: 4 }, 'Rune of Mine': { price: 300 } } })
    expect(got.items['Chaos Orb'].price).toBeUndefined()
  })

  it('PoE 2: section settings and their items\' sections come through', async () => {
    const p = poe2Presets()
    p.currency.bias = { orbs2: 150 }
    p.currency.items = { 'Chaos Orb': { price: 3 } }
    const s = await decodeChanges(await encodeChanges({ edits: [], rules: [], locks: [], presets: p, itemCats: { 'Chaos Orb': 'orbs2' } }))
    expect(s.presets.currency.bias).toEqual({ orbs2: 150 })
    expect(s.itemCats).toEqual({ 'Chaos Orb': 'orbs2' })
  })

  it('the unit isn\'t counted as a setting of yours', () => {
    const used = poe2Presets()
    const fresh = defaultPresets()
    fresh.currency.on = true
    expect(partCounts(used, catOf)).toEqual(partCounts(fresh, catOf))
  })
})
