// Bug hunt 2026-12-12 (price check): item art with none in the data, a
// partial PoE 2 stash sync, PoE 2's other orb tags on the Listed bar, the
// Briarpatch gem/unique, and "You have N" in PoE 2. Real data: PoE 2's
// Agnar (1.0, no art of its own) and Briarpatch, PoE 1's plain Ring (no
// art), real trade2 stash fetch replies and day-one PoE 2 prices.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { ITEM_BY_REF } from '@/assets/data'
import { gameIcon } from '@/web/woke/ui/game-icons'
import { itemArt } from '@/web/woke/pob-builds/item-art'
import { learnArt, listedArt, startListedArt } from '@/web/woke/ui/poe2/listed-art'
import { listedRead } from '@/web/woke/net-worth/poe2-stash'
import type { Poe2StashItem } from '@/web/woke/net-worth/poe2-stash'
import { mergeRead } from '@/web/woke/net-worth/pending'
import { asksAtMost } from '@/web/woke/net-worth/listed-target'
import { kindOfName } from '@/web/woke/ui/tooltip/item-menu-logic'
import * as Held from '@/web/woke/ui/tooltip/held'
import type { PobItem } from '@/web/woke/pob-builds/widget'

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {} }, Host: { isElectron: false } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ leagueId: 'Mercenaries', woke: { poe2: { leagueId: 'Conquerors of Wraeclast' } } }) }))

const POECDN = /^https:\/\/web\.poecdn\.com\//
const FIX = join(__dirname, '../../../../testing/fixtures/poe2-trade2')
const GOLD_RING_ICON = (JSON.parse(readFileSync(join(FIX, 'fetch-gold-rings.json'), 'utf8')) as { result: Array<{ item: { icon: string } }> }).result[0].item.icon

describe('PoE 2', () => {
  const saved = new Map<string, string>()
  beforeAll(async () => {
    vi.stubGlobal('localStorage', { getItem: (k: string) => saved.get(k) ?? null, setItem: (k: string, v: string) => saved.set(k, v) })
    Data.useGameData('poe2')
    await Data.init('en')
  })
  afterAll(() => {
    Data.useArtFallback(null)
    vi.unstubAllGlobals()
  })

  it('PRICECHECK-2: Agnar (no art of its own) shows its Vampiric Longsword art, never the placeholder', () => {
    const base = gameIcon('Vampiric Longsword', 'ITEM')
    expect(base).toMatch(POECDN)
    expect(gameIcon('Agnar', 'UNIQUE')).toBe(base)
    expect(itemArt({ rarity: 'UNIQUE', name: 'Agnar', base: 'Vampiric Longsword' } as PobItem)).toBe(base)
    expect(ITEM_BY_REF('UNIQUE', 'Agnar')![0]).toMatchObject({ icon: base, artFromBase: true })
    // A unique with art of its own keeps it.
    const own = ITEM_BY_REF('UNIQUE', 'Briarpatch')![0]
    expect(own.icon).toMatch(POECDN)
    expect(own.artFromBase).toBeUndefined()
  })

  it('PRICECHECK-2: a listing still teaches Agnar its own art, over the base art', () => {
    startListedArt()
    learnArt('UNIQUE', 'Agnar', GOLD_RING_ICON)
    expect(listedArt('UNIQUE', 'Agnar')).toBe(GOLD_RING_ICON)
    expect(ITEM_BY_REF('UNIQUE', 'Agnar')![0].icon).toBe(GOLD_RING_ICON)
    expect(gameIcon('Agnar', 'UNIQUE')).toBe(GOLD_RING_ICON)
  })

  it('PRICECHECK-9: Briarpatch is the unique unless a gem row says gem', () => {
    expect(ITEM_BY_REF('GEM', 'Briarpatch')?.length).toBeTruthy()
    expect(ITEM_BY_REF('UNIQUE', 'Briarpatch')?.length).toBeTruthy()
    expect(kindOfName('Briarpatch')).toBe('unique')
    expect(kindOfName('Briarpatch', { type: 'SkillGem' })).toBe('gem')
    expect(kindOfName('Briarpatch', { type: 'UniqueArmour' })).toBe('unique')
    expect(kindOfName('Briarpatch', { type: 'SkillGem', rarity: 'unique' })).toBe('unique')
    // A name that is only one kind ignores the hint.
    expect(kindOfName('Agnar', { type: 'SkillGem' })).toBe('unique')
  })
})

describe('PRICECHECK-3: a partial PoE 2 stash sync keeps the listings it did not see', () => {
  type Raw = { id: string, item: { name: string, typeLine: string, baseType: string, frameType: number, icon: string }, listing: { indexed: string, stash: { name: string, x: number, y: number }, price?: { amount: number, currency: string } } }
  const RINGS = (JSON.parse(readFileSync(join(FIX, 'fetch-gold-rings.json'), 'utf8')) as { result: Raw[] }).result
  const synced = (r: Raw, readAt: number): Poe2StashItem => ({
    id: r.id,
    name: r.item.name,
    typeLine: r.item.typeLine,
    baseType: r.item.baseType || r.item.typeLine,
    frameType: r.item.frameType,
    icon: r.item.icon,
    stack: 1,
    tab: r.listing.stash.name,
    x: r.listing.stash.x,
    y: r.listing.stash.y,
    ask: r.listing.price ? { amount: r.listing.price.amount, currency: r.listing.price.currency } : null,
    indexed: Date.parse(r.listing.indexed),
    readAt
  })
  const LEAGUE = 'Conquerors of Wraeclast'
  const SYNC_1 = Date.parse('2026-12-12T08:00:00Z')
  const SYNC_2 = SYNC_1 + 3_600_000

  it('a sync with items waiting or unseen is partial; one that read everything is not', () => {
    const items = RINGS.map(r => synced(r, SYNC_1))
    expect(listedRead({ items, readAt: SYNC_1, running: false, waiting: 0, unseen: 0 })!.partial).toBeUndefined()
    expect(listedRead({ items, readAt: SYNC_1, running: false, waiting: 40, unseen: 0 })!.partial).toBe(true)
    expect(listedRead({ items, readAt: SYNC_1, running: false, waiting: 0, unseen: 3 })!.partial).toBe(true)
  })

  it('the next partial sync read 4 of the 10 Gold Rings: all 10 stay listed, each with its first time', () => {
    const first = mergeRead(null, LEAGUE, listedRead({ items: RINGS.map(r => synced(r, SYNC_1)), readAt: SYNC_1, running: false, waiting: 0, unseen: 0 })!)
    expect(first.listings).toHaveLength(10)
    const partial = listedRead({ items: RINGS.slice(0, 4).map(r => synced(r, SYNC_2)), readAt: SYNC_2, running: false, waiting: 6, unseen: 0 })!
    const next = mergeRead(first, LEAGUE, partial)
    expect(next.listings.map(l => l.id).sort()).toEqual(first.listings.map(l => l.id).sort())
    expect(next.firstSeen).toEqual(first.firstSeen)
    // A full sync with 4 left: the other 6 are gone (sold or taken down).
    const full = listedRead({ items: RINGS.slice(0, 4).map(r => synced(r, SYNC_2)), readAt: SYNC_2, running: false, waiting: 0, unseen: 0 })!
    expect(mergeRead(first, LEAGUE, full).listings).toHaveLength(4)
  })
})

describe('PRICECHECK-4: the Listed bar compares an ask in a Greater Exalted Orb', () => {
  const table = JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number, number]> }
  const chaosOf = (name: string) => table.items.find(i => i[0] === 'Currency' && i[1] === name)![3] * table.divineChaos
  const div = table.divineChaos
  const exalt = chaosOf('Exalted Orb')
  const greater = chaosOf('Greater Exalted Orb')
  // sales-store's rates: chaos per trade2 tag.
  const rates = { 'chaos': 1, 'divine': div, 'exalted': exalt, 'greater-exalted-orb': greater }
  const mine = { price: { amount: 1, currency: 'greater-exalted-orb' } }

  it('already at or under the suggestion: no button; over it: a button', () => {
    const above = Math.ceil(greater / exalt) + 1
    const below = Math.floor(greater / exalt) - 1
    expect(asksAtMost(mine, { amount: above, currency: 'exalted' }, div, exalt, rates)).toBe(true)
    expect(asksAtMost(mine, { amount: below, currency: 'exalted' }, div, exalt, rates)).toBe(false)
  })
})

describe('PRICECHECK-7: "You have N" says PoE 2 counts public tabs only', () => {
  it('PoE 2 adds "in public tabs"; PoE 1 reads as before', () => {
    const text = (poe2: boolean) => Held.heldParts(3, '1.2 div', poe2).map(p => p.text).join('')
    expect(text(true)).toBe('You have 3 in public tabs · 1.2 div')
    expect(text(false)).toBe('You have 3 · 1.2 div')
  })
})

describe('PoE 1', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('PRICECHECK-1: the plain Ring has no art: null, not "%NOT_FOUND%", so callers fall back', () => {
    expect(ITEM_BY_REF('ITEM', 'Ring')![0].icon).toBe('%NOT_FOUND%')
    expect(gameIcon('Ring', 'ITEM')).toBeNull()
    expect(itemArt({ rarity: 'RARE', name: 'Doom Loop', base: 'Ring' } as PobItem)).toBeNull()
    expect(gameIcon('Divine Orb', 'ITEM')).toMatch(POECDN)
    expect(gameIcon('Headhunter', 'UNIQUE')).toMatch(POECDN)
  })
})
