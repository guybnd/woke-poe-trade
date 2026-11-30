import { afterEach, describe, expect, it, vi } from 'vitest'
import { lookupUrl, useGameLookupUrl } from '@/web/woke/item-lookup/lookup'
import { poe2LookupUrl } from '@/web/woke/item-lookup/poe2/links'
import { MODULES } from '@/web/woke/modules'
import { poe2WebLookup } from '@/web/woke/item-lookup/poe2/search'

const item = { rawText: 'Rarity: Unique\nAstramentis', info: { refName: "Atziri's Disdain" } }

const ctx = {} as Parameters<typeof poe2WebLookup>[1]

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
    expect(MODULES.find(m => m.id === 'apt-item-info')?.games).toContain('poe2')
  })

  it('keep Map mods in PoE 2 (waystones and tablets) beside item info', async () => {
    vi.resetModules()
    const m = await import('@/web/woke/modules')
    const game = await import('@/web/woke/game')
    expect(m.isModuleAllowed('map-mods')).toBe(true)
    game.hideForGame('poe2')
    expect(m.isModuleAllowed('map-mods')).toBe(true)
    expect(m.isModuleAllowed('apt-item-info')).toBe(true)
  })

  it('Ctrl+Space searches poe2wiki and poe2db for what you typed', () => {
    const cards = poe2WebLookup('sigil of power', ctx)
    expect(cards.map(c => c.actions?.[0])).toEqual([
      { label: 'Open poe2wiki', url: 'https://www.poe2wiki.net/index.php?search=sigil%20of%20power' },
      { label: 'Open poe2db', url: 'https://www.google.com/search?q=site%3Apoe2db.tw%2Fus%20sigil%20of%20power' }
    ])
    expect(poe2WebLookup('s', ctx)).toEqual([])
  })
})
