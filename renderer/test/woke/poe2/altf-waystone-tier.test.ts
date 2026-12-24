// Alt+F on a PoE 2 1.0 magic waystone: 1.0's copy has no "Waystone Tier:"
// line and the tier sits inside the magic name, so it fell to the catch-all
// ("can't tell WaystoneTier from the copy").
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { poe2Facts, itemFacts, waystoneTierOf } from '@/web/woke/loot-filter/item-facts'
import { fixture } from '../../helpers/game-data'
import { parseClipboard } from '@/parser'

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init()
})

const sections = (t: string) => t.split(/\r?\n/).map(l => l.trim()).filter(Boolean)

describe('waystone tier from a 1.0 copy', () => {
  for (const [file, tier] of [['WaystoneMagic10', 2], ['WaystoneMagic', 16], ['RareWaystoneT15Corrupted', 15], ['RareMap', 14]] as const) {
    it(`${file}: tier ${tier}, base "Waystone (Tier ${tier})"`, () => {
      const text = fixture(`poe2/${file}.txt`)
      const parsed = parseClipboard(text)
      for (const p of [null, parsed.isOk() ? parsed.value : null]) {
        const g = itemFacts(text, p)
        poe2Facts(g, sections(text))
        expect(g.waystoneTier).toBe(tier)
        expect(g.baseType).toBe(`Waystone (Tier ${tier})`)
      }
    })
  }
})

describe('Alt+F lands a 1.0 magic waystone on its tier band', () => {
  it('our own PoE 2 skeleton: tier 2 band at area 83, nothing left unsure', async () => {
    const { ownBaseText2 } = await import('@/web/woke/loot-filter/own-base2')
    const { parseFilter } = await import('@/web/woke/loot-filter/parse')
    const { matchItem } = await import('@/web/woke/loot-filter/match')
    const doc = parseFilter(ownBaseText2('2 Regular'))
    const text = fixture('poe2/WaystoneMagic10.txt')
    const f = itemFacts(text, null)
    poe2Facts(f, sections(text))
    const m = matchItem(doc, { ...f, areaLevel: 83 })
    expect(m.final?.block.tier).toBe('maps1')
    expect(m.uncertain).toHaveLength(0)
    // Below its map's area level it's an upgrade.
    expect(matchItem(doc, { ...f, areaLevel: 60 }).final?.block.tier).toBe('mapsup2')
  })

  it('names the rule in words, not the code\'s "Woke › The rest"', async () => {
    const { ruleLabel } = await import('@/web/woke/loot-filter/parse')
    const { lootGame } = await import('@/web/woke/loot-filter/loot-game')
    lootGame.value = 'poe2'
    expect(ruleLabel('woke->rest', 'maps1')).toBe('Everything else › Waystones, tier 1 to 5')
    expect(ruleLabel('woke->rest', 'mapsup2')).toBe('Everything else › Tier 2 waystones, above this map')
    expect(ruleLabel('woke->rest', 'mapsunder')).toBe('Everything else › Waystones well under this map')
    lootGame.value = 'poe1'
    expect(ruleLabel('woke->rest', 'maps11')).toBe('Everything else › Maps, tier 11 to 15')
  })
})

describe('PoE 1 maps keep their facts', () => {
  it('a PoE 1 map has no waystone tier', () => {
    const text = fixture('items/map-rare-t16.txt')
    expect(waystoneTierOf(sections(text), 'Maps')).toBeUndefined()
  })
})
