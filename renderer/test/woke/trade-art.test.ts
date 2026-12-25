// Item art on Trades rows (trade/art.ts, picks tr-log, tr-steps) and on saved
// trade searches (trade-searches/search-art.ts, pick ts-art), in both games.
// gameIcon is stood in for: these test which names are looked up, in what order.
import { describe, it, expect, vi } from 'vitest'
import { tradeArt } from '@/web/woke/trade/art'
import { searchArt } from '@/web/woke/trade-searches/search-art'

const ART = vi.hoisted((): Record<string, string> => ({
  // PoE 1
  'UNIQUE:Headhunter': 'hh.png',
  'UNIQUE:Mageblood': 'mb.png',
  'ITEM:Two-Toned Boots': 'boots.png',
  'GEM:Spark': 'spark.png',
  'GEM:Awakened Multistrike Support': 'ams.png',
  'ITEM:Divine Orb': 'divine.png',
  'ITEM:Mirror Shard': 'shard.png',
  'ITEM:Divine Life Flask': 'flask.png',
  'UNIQUE:Jack, the Axe': 'jack.png',
  'ITEM:Vaal Hatchet': 'hatchet.png',
  'ITEM:Leather Belt': 'belt.png',
  'ITEM:Ambusher': 'ambusher.png',
  'CAPTURED_BEAST:Crypt Ambusher': 'beast.png',
  // PoE 2
  'UNIQUE:Morior Invictus': 'morior.png',
  'ITEM:Bristleboar Leather Vest': 'vest.png',
  'ITEM:Exalted Orb': 'exalt2.png',
  'ITEM:Engraved Knife': 'knife.png'
}))
vi.mock('@/web/woke/ui/game-icons', () => ({
  gameIcon: (name: string, ns = 'ITEM') => ART[`${ns}:${name}`] ?? null
}))

vi.mock('@/assets/data', async (real) => ({
  ...await real<object>(),
  ITEM_BY_TRANSLATED: (_: string, name: string) => ['Divine Life Flask', 'Engraved Knife', 'Vaal Hatchet', 'Leather Belt', 'Ambusher'].includes(name) ? [{ craftable: {} }] : undefined
}))

describe('trade row art', () => {
  it('a magic item has its base\'s, in both games', () => {
    expect(tradeArt('Seething Divine Life Flask of Staunching', false)).toBe('flask.png')
    expect(tradeArt('Engraved Knife of Shocking', false)).toBe('knife.png')
    expect(tradeArt('Honed Engraved Knife', false)).toBe('knife.png')
  })

  it('a unique or a beast never gets a base\'s', () => {
    expect(tradeArt('Foulborn Headhunter Leather Belt', false)).toBe('hh.png')
    expect(tradeArt('Jack, the Axe Vaal Hatchet', false)).toBe('jack.png')
    expect(tradeArt('Jack, the Axe, Vaal Hatchet', false)).toBe('jack.png')
    expect(tradeArt('Crypt Ambusher', false)).toBe('beast.png')
    expect(tradeArt(`${'a '.repeat(300)}Engraved Knife`, false)).toBeNull()
  })

  it('PoE 1: a unique by its name without the base, bulk currency by name, a single item as named', () => {
    expect(tradeArt('Headhunter Leather Belt', false)).toBe('hh.png')
    expect(tradeArt('Divine Orb', true)).toBe('divine.png')
    expect(tradeArt('Mirror Shard', false)).toBe('shard.png')
    expect(tradeArt('Rare ring', false)).toBeNull()
  })

  it('PoE 2: a unique, a base and bulk exalts', () => {
    expect(tradeArt('Morior Invictus Plate Vest', false)).toBe('morior.png')
    expect(tradeArt('Bristleboar Leather Vest', false)).toBe('vest.png')
    expect(tradeArt('Exalted Orb', true)).toBe('exalt2.png')
  })
})

describe('saved search art', () => {
  const url = (game: 'trade' | 'trade2', q?: unknown) => `https://www.pathofexile.com/${game}/search/${game === 'trade2' ? 'poe2/' : ''}Standard${q ? `?q=${encodeURIComponent(JSON.stringify(q))}` : '/abc'}`

  it('PoE 1: from the name, up to a colon, then shorter', () => {
    expect(searchArt({ name: 'Two-Toned Boots: Fire Resistance, Movement Speed', url: url('trade') })).toBe('boots.png')
    expect(searchArt({ name: 'Mageblood live snipe', url: url('trade') })).toBe('mb.png')
    expect(searchArt({ name: 'Spark 21/20', url: url('trade') })).toBe('spark.png')
    expect(searchArt({ name: 'Awakened Multistrike Support 5/20', url: url('trade') })).toBe('ams.png')
    expect(searchArt({ name: 'Rare ring: life, two resistances', url: url('trade') })).toBeNull()
  })

  it('PoE 2: from the link\'s query first (name, then type)', () => {
    expect(searchArt({ name: 'Cheap chest', url: url('trade2', { query: { name: 'Morior Invictus', type: 'Plate Vest' } }) })).toBe('morior.png')
    expect(searchArt({ name: 'Cheap chest', url: url('trade2', { query: { type: { option: 'Bristleboar Leather Vest' } } }) })).toBe('vest.png')
  })
})
