// The run hotkey on a 3.30 map: it copies as "Map (Tier 16)" (the parser takes
// the tier out of the name) with its Elder guardian or conqueror in a mod line.
// It's held under the key the stash counts it by ("R:Baran Map (Tier 16)"), at
// that map's price, and a listing or sale of that map takes it.
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

const run = vi.hoisted(() => ({ value: { live: { id: 'r1', league: 'L', name: 'Run', tally: {} as Record<string, unknown> } } }))
const edits = vi.hoisted(() => [] as unknown[])
const toasts = vi.hoisted(() => [] as string[])
vi.mock('@/web/woke/ui/layer', () => ({ toast: (t: string) => { toasts.push(t) } }))
vi.mock('@/web/woke/net-worth/run-store', () => ({
  loadRuns: async () => {},
  runsDoc: run,
  editRun: async (_l: string, _id: string, fn: (r: { held?: unknown[] }) => { held?: unknown[] }) => { edits.push(fn({ held: [] }).held) }
}))
// poe.ninja's map rows (prices.ts prices a rolled map as its base).
const NINJA: Record<string, number> = { 'Baran Map (Tier 16)': 24, 'Map (Tier 16)': 2, 'Nightmare Map': 45 }
vi.mock('@/web/woke/net-worth/prices', async () => {
  const { isRolledMap, mapBase } = await import('@/web/woke/net-worth/valuation')
  return {
    ninjaPriceOf: () => (i: { frame: number, typeLine: string, baseType: string, mapTier?: number }) => {
      const name = isRolledMap(i) ? mapBase(i) : i.typeLine
      return NINJA[name] != null ? { chaos: NINJA[name], category: 'other' } : null
    }
  }
})
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))

beforeAll(loadGameData)
beforeEach(() => { edits.length = 0; toasts.length = 0 })

// As /api/stash sends them (PR 1202): the full base, no Map Tier, mods.
const stashMap = (baseType: string, mods: string[] = []) => ({ name: 'Grim Ward', typeLine: baseType, baseType, frame: 2, stack: 1, icon: '', mods })

describe('holding a 3.30 map', () => {
  it('a Citadel map: the stash key and its own price', async () => {
    const { holdHovered, stashLike } = await import('@/web/woke/net-worth/run-hold')
    const { itemKey } = await import('@/web/woke/net-worth/valuation')
    const text = fixture('items/map-citadel.txt')
    expect(itemKey(stashLike(parseItem(text)))).toBe(itemKey(stashMap('Map (Tier 16)', ["Map contains Baran's Citadel"])))
    await holdHovered(text, 'L', [], null)
    expect(edits[0]).toMatchObject([{ key: 'R:Baran Map (Tier 16)', base: 'Baran Map (Tier 16)', unitChaos: 24 }])
    expect((edits[0] as Array<{ mapTier?: number }>)[0].mapTier).toBeUndefined()
  })

  it('an Elder guardian map and a plain T16 map: the stash key each', async () => {
    const { stashLike } = await import('@/web/woke/net-worth/run-hold')
    const { itemKey } = await import('@/web/woke/net-worth/valuation')
    expect(itemKey(stashLike(parseItem(fixture('items/map-originator-elder.txt'))))).toBe('R:The Purifier Map (Tier 16)')
    expect(itemKey(stashLike(parseItem(fixture('items/map-rare-t16-330.txt'))))).toBe(itemKey(stashMap('Map (Tier 16)')))
    expect(itemKey(stashLike(parseItem(fixture('items/map-nightmare-330.txt'))))).toBe(itemKey(stashMap('Nightmare Map')))
  })

  it('an unidentified unique map keeps its plain base, so the right refusal shows', async () => {
    const { holdHovered } = await import('@/web/woke/net-worth/run-hold')
    await holdHovered(['Item Class: Maps', 'Rarity: Unique', 'Map (Tier 16)', '--------', 'Item Level: 83', '--------', 'Unidentified', ''].join('\n'), 'L', [], null)
    expect(edits).toEqual([])
    expect(toasts[0]).toMatch(/more than one unique/)
  })

  it('a sale of that boss map takes the held one; a plain T16 sale does not', async () => {
    const { holdHovered } = await import('@/web/woke/net-worth/run-hold')
    const { heldLeft } = await import('@/web/woke/net-worth/faustus')
    await holdHovered(fixture('items/map-citadel.txt'), 'L', [], null)
    const held = (edits[0] as Array<{ at: number }>).map(h => ({ ...h, at: 1 }))
    const sale = (id: string, implicit: string[]) => ({
      id, at: 5, name: 'Some Map', typeLine: 'Map (Tier 16)', baseType: 'Map (Tier 16)', frameType: 2, icon: '', stack: 1,
      price: { amount: 20, currency: 'chaos' }, tip: { implicitMods: implicit, explicitMods: ['Monsters Poison on Hit'] }
    })
    const r = { startAt: 0, held } as never
    expect(heldLeft(r, [], [sale('plain', [])]).rows[0].left).toBe(1)
    expect(heldLeft(r, [], [sale('baran', ["Map contains Baran's Citadel"])]).rows[0].left).toBe(0)
  })
})
