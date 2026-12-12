// Item info's pages in PoE 2 (item-lookup/poe2/links.ts) on every real PoE 2
// item copy in testing/fixtures/poe2: poe2wiki and poe2db by the page's name,
// and Craft of Exile only for what its PoE 2 calculator takes. PoE 1's links
// stay as they were once the game hooks are off (item-lookup.test.ts).
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, fixtureFiles, parseItem } from '../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import type { ParsedItem } from '@/parser'
import { pageName, poe2Craftable, poe2LookupUrl } from '@/web/woke/item-lookup/poe2/links'
import { canCraft, lookupTabs, lookupUrl, namePlateItem, useGameCraftable, useGameLookupUrl } from '@/web/woke/item-lookup/lookup'
import { parseClipboard } from '@/parser'

// The reader can't read this old Delirium tablet yet (poe2-reader.test.ts).
const KNOWN_GAPS = new Set(['TwoLineOneImplicitItem.txt'])

describe('Item info in PoE 2, on real items', () => {
  const items = new Map<string, ParsedItem>()
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    useGameLookupUrl(poe2LookupUrl)
    useGameCraftable(poe2Craftable)
    for (const f of fixtureFiles('poe2', '.txt')) {
      if (!KNOWN_GAPS.has(f)) items.set(f, parseItem(fixture('poe2/' + f)))
    }
  })
  afterAll(() => {
    useGameCraftable(null)
    useGameLookupUrl(null)
    useGameReader(null)
    Data.useGameData('poe1')
  })
  const item = (f: string) => items.get(f)!

  it('opens PoE 2 sites for every item, never a tier or level page', () => {
    expect(items.size).toBeGreaterThan(50)
    for (const [f, it] of items) {
      const wiki = lookupUrl('wiki', it, 'en')
      const db = lookupUrl('poedb', it, 'en')
      expect(wiki, f).toMatch(/^https:\/\/www\.poe2wiki\.net\/wiki\//)
      expect(db, f).toMatch(/^https:\/\/poe2db\.tw\/us\//)
      expect(wiki + db, f).not.toMatch(/\((Tier|Level)/)
      expect(lookupUrl('coe', it, 'en'), f).toMatch(/^https:\/\/craftofexile\.com\/\?game=poe2&eimport=/)
    }
  })

  it('a waystone and an uncut gem go to their one page', () => {
    expect(lookupUrl('poedb', item('RareMap.txt'), 'en')).toBe('https://poe2db.tw/us/Waystone')
    expect(lookupUrl('wiki', item('WaystoneMagic.txt'), 'en')).toBe('https://www.poe2wiki.net/wiki/Waystone')
    expect(lookupUrl('poedb', item('UncutSkillGem.txt'), 'en')).toBe('https://poe2db.tw/us/Uncut_Skill_Gem')
    expect(lookupUrl('poedb', item('UncutSupportGem.txt'), 'ko')).toBe('https://poe2db.tw/kr/Uncut_Support_Gem')
    expect(pageName('Mageblood')).toBe('Mageblood')
  })

  it('names, uniques and lineage gems keep their own page', () => {
    expect(lookupUrl('wiki', item('UniqueMageblood.txt'), 'en')).toBe('https://www.poe2wiki.net/wiki/Mageblood')
    expect(lookupUrl('poedb', item('LineageSupportGem.txt'), 'en')).toBe('https://poe2db.tw/us/Ahns_Citadel')
    expect(lookupUrl('poedb', item('SagaOlroth.txt'), 'en')).toBe('https://poe2db.tw/us/Olroths_Saga')
    expect(lookupUrl('wiki', item('RareItem.txt'), 'en')).toBe('https://www.poe2wiki.net/wiki/Rider_Bow')
  })

  it('offers Craft of Exile for gear, jewellery, charms, waystones and tablets', () => {
    for (const f of ['RareItem.txt', 'ArmourHighValueRareItem.txt', 'RareRingResLife.txt', 'RareFocus.txt', 'RareBuckler.txt',
      'RareTalisman.txt', 'CharmQuality.txt', 'TwoImplicitItem.txt', 'RareMap.txt', 'WaystoneMagic.txt', 'TabletMagic.txt', 'NormalItem.txt']) {
      expect(lookupTabs(item(f), 'wiki'), f).toEqual(['wiki', 'poedb', 'coe'])
    }
  })

  it('no Craft of Exile for gems, uncut gems, currency-like items and relics', () => {
    for (const f of ['SkillGemSockets.txt', 'MetaSkillGem.txt', 'LineageSupportGem.txt', 'UncutSkillGem.txt', 'UncutSpiritGem.txt',
      'DjinnBarya.txt', 'InscribedUltimatum.txt', 'Logbook.txt', 'SagaOlroth.txt', 'MagicRelic.txt']) {
      expect(canCraft(item(f)), f).toBe(false)
      expect(lookupTabs(item(f), 'wiki'), f).toEqual(['wiki', 'poedb'])
    }
  })

  it('corrupted and unique items get no Craft of Exile tab unless asked for by its key', () => {
    expect(lookupTabs(item('RareWaystoneT15Corrupted.txt'), 'wiki')).toEqual(['wiki', 'poedb'])
    expect(lookupTabs(item('UniqueItem.txt'), 'poedb')).toEqual(['wiki', 'poedb'])
    expect(lookupTabs(item('RareWaystoneT15Corrupted.txt'), 'coe')).toEqual(['wiki', 'poedb', 'coe'])
  })

  // Alt+W did nothing on an item the data doesn't know (PoE 2 1.0's new bases
  // and uniques): the copy failed to read, and the key went straight back to
  // the game. The name on the copy still finds the page.
  it('an item the data does not know still opens its page by name', () => {
    const unique = 'Item Class: Helmets\r\nRarity: Unique\r\nThe Made Up Crown\r\nGuarded Helm\r\n--------\r\nArmour: 42\r\n--------\r\nItem Level: 80\r\n--------\r\nCorrupted\r\n'
    const rare = 'Item Class: Helmets\r\nRarity: Rare\r\nGrim Crown\r\nShimmering Visage\r\n--------\r\nArmour: 42\r\n'
    const currency = 'Item Class: Stackable Currency\r\nRarity: Currency\r\nOrb of Imaginings\r\n--------\r\nStack Size: 1/20\r\n'
    for (const text of [unique, rare, currency]) expect(parseClipboard(text).isOk()).toBe(false)
    expect(lookupUrl('wiki', namePlateItem(unique)!, 'en')).toBe('https://www.poe2wiki.net/wiki/The_Made_Up_Crown')
    expect(namePlateItem(unique)!.isCorrupted).toBe(true)
    expect(lookupUrl('wiki', namePlateItem(rare)!, 'en')).toBe('https://www.poe2wiki.net/wiki/Shimmering_Visage')
    expect(lookupUrl('poedb', namePlateItem(currency)!, 'en')).toBe('https://poe2db.tw/us/Orb_of_Imaginings')
    expect(lookupTabs(namePlateItem(rare), 'wiki')).toEqual(['wiki', 'poedb'])
    expect(lookupUrl('coe', namePlateItem(rare)!, 'en')).toBe(`https://craftofexile.com/?game=poe2&eimport=${encodeURIComponent(rare)}`)
  })

  it('the name on every real copy gives the page the full read finds', () => {
    let checked = 0
    for (const [f, it] of items) {
      const text = fixture('poe2/' + f)
      // An identified magic name has its affixes in it: no page by name.
      if (it.rarity === 'Magic' && !it.isUnidentified) {
        expect(namePlateItem(text), f).toBeNull()
        continue
      }
      // An unidentified unique copies as its base: the base's page, not the unique's.
      if (it.rarity === 'Unique' && it.isUnidentified) continue
      const plate = namePlateItem(text)
      expect(plate, f).not.toBeNull()
      expect(lookupUrl('wiki', plate!, 'en'), f).toBe(lookupUrl('wiki', it, 'en'))
      checked++
    }
    expect(checked).toBeGreaterThan(20)
  })

  it('PoE 1 links come back with the hooks off', () => {
    useGameCraftable(null)
    useGameLookupUrl(null)
    try {
      expect(lookupUrl('wiki', { rawText: '', info: { refName: 'Mageblood' } }, 'en')).toBe('https://www.poewiki.net/wiki/Mageblood')
      expect(canCraft({ info: { craftable: { category: 'Omen' } }, isCorrupted: false })).toBe(true)
    } finally {
      useGameLookupUrl(poe2LookupUrl)
      useGameCraftable(poe2Craftable)
    }
  })
})
