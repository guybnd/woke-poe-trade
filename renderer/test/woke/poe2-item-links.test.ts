import { afterEach, describe, expect, it } from 'vitest'
import { lookupUrl, useGameLookupUrl } from '@/web/woke/item-lookup/lookup'
import { poe2LookupUrl } from '@/web/woke/item-lookup/poe2/links'
import { POE2_TOOLS } from '@/web/woke/game'

const item = { rawText: 'Rarity: Unique\nAstramentis', info: { refName: "Atziri's Disdain" } }

describe('PoE 2 item links', () => {
  afterEach(() => useGameLookupUrl(null))

  it('point at poe2wiki, poe2db and Craft of Exile PoE 2', () => {
    expect(poe2LookupUrl('wiki', item, 'en')).toBe("https://www.poe2wiki.net/wiki/Atziri's_Disdain")
    expect(poe2LookupUrl('poedb', item, 'en')).toBe('https://poe2db.tw/us/Atziris_Disdain')
    expect(poe2LookupUrl('poedb', item, 'ja')).toBe('https://poe2db.tw/jp/Atziris_Disdain')
    expect(poe2LookupUrl('coe', item, 'en')).toBe('https://craftofexile.com/?game=poe2&eimport=Rarity%3A%20Unique%0AAstramentis')
  })

  it('replace the PoE 1 links only once set, and give them back when cleared', () => {
    expect(lookupUrl('poedb', item, 'en')).toBe('https://poedb.tw/us/Atziris_Disdain')
    useGameLookupUrl(poe2LookupUrl)
    expect(lookupUrl('wiki', item, 'en')).toBe("https://www.poe2wiki.net/wiki/Atziri's_Disdain")
    useGameLookupUrl(null)
    expect(lookupUrl('wiki', item, 'en')).toBe("https://www.poewiki.net/wiki/Atziri's_Disdain")
  })

  it('keep item info hotkeys in PoE 2', () => {
    expect(POE2_TOOLS.has('apt-item-info')).toBe(true)
  })
})
