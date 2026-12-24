// PoE 2 patch 1.0.1's items on the shipped data: each reads from a copy (written
// here from the game's tables, as Ctrl+Alt+C words them), and the essences sit
// with the other special ones.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { ITEM_BY_REF, ITEMS_ITERATOR } from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { familiesOf, usePoe2FamilyRules } from '@/web/woke/related-family/family'
import { POE2_FAMILY_RULES } from '@/web/woke/related-family/poe2/family'
import { tradeTag } from '@/web/price-check/trade/common'
import { parseItem } from '../../helpers/game-data'

// vi.mock is hoisted above the imports.
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

const amulet = (base: string, implicit: string) => `Item Class: Amulets
Rarity: Rare
Doom Clasp
${base}
--------
Requires: Level 65
--------
Item Level: 82
--------
{ Implicit Modifier — Life }
${implicit}
--------
{ Prefix Modifier "Virile" (Tier: 3) — Life }
+74(70-84) to maximum Life
`
const currency = (name: string) => `Item Class: Stackable Currency
Rarity: Currency
${name}
--------
Stack Size: 1/10
`

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  usePoe2FamilyRules(POE2_FAMILY_RULES)
})
afterAll(() => { useGameReader(null); usePoe2FamilyRules(null); Data.useGameData('poe1') })

describe('PoE 2 patch 1.0.1', () => {
  it.each([
    ['Enriched Crimson Amulet', 'Regenerate 2.1(1.5-3)% of maximum Life per second', 'implicit.stat_836936635'],
    ['Enriched Bloodstone Amulet', '6(5-7)% increased maximum Life', 'implicit.stat_983749596']
  ])('reads %s with its implicit', (base, line, id) => {
    const item = parseItem(amulet(base, line))
    expect(item.info.refName).toBe(base)
    expect(item.unknownModifiers).toEqual([])
    const implicit = item.statsByType.find(s => s.type === 'implicit')!
    expect(implicit.stat.trade.ids.implicit).toContain(id)
  })

  it.each([['Bloodbound Essence', 'bloodbound-essence'], ['Essence of the Sanguar', 'essence-of-the-sanguar'], ['Bat Idol', 'bat-idol']])('reads %s as an exchange item', (name, tag) => {
    const item = parseItem(currency(name))
    expect(item.info.refName).toBe(name)
    expect(tradeTag(item)).toBe(tag)
  })

  it('has the uniques the patch turned on, and the new support gems', () => {
    for (const n of ['Gatecrasher', 'Goldshaper', "Zalatl's Ire", 'Anoint in Blood']) expect(ITEM_BY_REF('UNIQUE', n), n).toBeTruthy()
    for (const n of ['Scattered Fragments', 'Toxic Residue']) expect(ITEM_BY_REF('GEM', n), n).toBeTruthy()
  })

  it('lists the new essences with the other special ones', () => {
    for (const name of ['Bloodbound Essence', 'Essence of the Sanguar', 'Essence of Horror']) {
      const fam = familiesOf(ITEM_BY_REF('ITEM', name)![0], n => ITEMS_ITERATOR(n), r => ITEM_BY_REF('ITEM', r)?.[0])[0]
      expect(fam?.label, name).toBe('Special essences')
      expect(fam.members.map(m => m.refName), name).toEqual(expect.arrayContaining(['Bloodbound Essence', 'Essence of the Sanguar', 'Essence of Horror']))
    }
  })
})
