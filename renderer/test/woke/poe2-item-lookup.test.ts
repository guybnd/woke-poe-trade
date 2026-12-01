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
import { canCraft, lookupTabs, lookupUrl, useGameCraftable, useGameLookupUrl } from '@/web/woke/item-lookup/lookup'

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
