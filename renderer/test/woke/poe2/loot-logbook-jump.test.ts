// The Loot tab's search box on PoE 2 (Guy 2026-12-18): a click on an Expedition
// Logbook went nowhere, the logbook showed purple as a fragment, and the box
// offered Normal / Magic / Rare for it. PoE 1 checked alongside.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'
import type { BaseType } from '@/assets/data'
import { lootFocus } from '@/web/woke/loot-filter/loot-focus'
import { category2 } from '@/web/woke/loot-filter/own-lists2'
import { kindOf } from '@/web/woke/loot-filter/currency-weights'
import { LEAGUE_LOOK, LEAGUE_MODES } from '@/web/woke/loot-filter/league-classes'
import { FRAGMENT_CATEGORIES } from '@/web/woke/loot-filter/fragment-classes'
import { buildCatalog } from '@/web/woke/loot-filter/item-search'

// The real lines from each game's item data.
function lines (file: string, names: string[]): BaseType[] {
  const text = readFileSync(resolve(__dirname, '../../../public/data', file), 'utf8')
  return text.split('\n').filter(Boolean).map(l => JSON.parse(l) as BaseType)
    .filter(b => b.namespace === 'ITEM' && names.includes(b.refName))
}

describe('a jump to a PoE 2 Loot row lands', () => {
  it('reads section ids that end in a digit', () => {
    expect(lootFocus('cat:keys2:Twilight Reliquary Key')).toEqual({ cls: 'fragments', item: 'Twilight Reliquary Key' })
    expect(lootFocus('cat:orbs2:Divine Orb')).toEqual({ cls: 'currency', item: 'Divine Orb' })
    expect(lootFocus('cat:logbook2:Expedition Logbook')).toEqual({ cls: 'league', item: 'Expedition Logbook' })
  })
  it('still reads PoE 1 ids', () => {
    expect(lootFocus('cat:orbs:Divine Orb')).toEqual({ cls: 'currency', item: 'Divine Orb' })
    expect(lootFocus('cat:lgexped:Logbook, item level 83+')?.cls).toBe('league')
  })
})

describe('PoE 2 logbooks have their own League section', () => {
  it('both data copies of the logbook land there, not with the keys', () => {
    expect(category2('ExpeditionLogbook', 'Expedition Logbook')).toBe('logbook2')
    expect(category2('MapFragment', 'Expedition Logbook')).toBe('logbook2')
    expect(category2('VaultKey', 'Twilight Reliquary Key')).toBe('keys2')
    expect(kindOf('logbook2')).toBe('league')
  })
  it('is orange like PoE 1\'s and always shown', () => {
    expect(LEAGUE_LOOK.logbook2).toEqual(LEAGUE_LOOK.lgexped)
    expect(LEAGUE_LOOK.logbook2.color).toBe('Orange')
    expect(LEAGUE_MODES.logbook2).toBe('always')
    expect(FRAGMENT_CATEGORIES.find(c => c.id === 'keys2')?.name).toBe('Reliquary keys and sagas')
  })
})

describe('the search box offers a rarity only for gear', () => {
  it('PoE 2: logbook, currency, omen and key drop as they are; gear and waystones roll one', () => {
    const cat = buildCatalog(lines('poe2/en/items.ndjson', ['Expedition Logbook', 'Divine Orb', 'Omen of Light', 'Twilight Reliquary Key', 'Adherent Cuffs', 'Waystone (Tier 15)']))
    const gear = (n: string) => cat.find(i => i.name === n)?.gear
    expect(gear('Expedition Logbook')).toBe(false)
    expect(cat.find(i => i.name === 'Expedition Logbook')?.itemClass).toBe('Expedition Logbooks')
    expect(gear('Divine Orb')).toBe(false)
    expect(gear('Omen of Light')).toBe(false)
    expect(gear('Twilight Reliquary Key')).toBe(false)
    expect(gear('Adherent Cuffs')).toBe(true)
    expect(gear('Waystone (Tier 15)')).toBe(true)
  })
  it('PoE 1: logbook drops as it is, gear rolls a rarity', () => {
    const cat = buildCatalog(lines('en/items.ndjson', ['Expedition Logbook', 'Hubris Circlet']))
    expect(cat.find(i => i.name === 'Expedition Logbook')?.gear).toBe(false)
    expect(cat.find(i => i.name === 'Hubris Circlet')?.gear).toBe(true)
  })
})
