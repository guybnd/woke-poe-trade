// PoE 1 price picks (2026-12-20), read off item copies and looked up in real
// Covens poe.ninja rows:
// - an imbued gem by gem and support (ImbuedGem list): before, no row at all;
// - a Scrying Orb by its map area (ScryingOrb list): before, its plain name,
//   which poe.ninja has no row for, and never the instant card;
// - a Vaal transfigured gem as "Vaal Ice Nova (Ice Nova of Frostbolts)";
// - Screams of the Desiccated by its shrine buffs (ShrineBelt list): before,
//   the plain belt's 50c row.
// The imbued, Vaal transfigured and Scrying Orb copies are written from the
// trade site's and poe.ninja's wording, not copied in game (unverified); the
// Screams copy carries a real Covens sale's mod lines.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'
import { picksByQuery } from '../helpers/covens-picks-price'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { exactDetailsId, getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { fixedPriceItem, instantCardKind } from '@/web/woke/price-insight/ninja-first'
import { gemNinjaName, imbuedSupport, vaalTransfiguredName } from '@/web/woke/shared/gem-ninja-name'
import { shrineBeltQuery, shrineBuffsVariant } from '@/web/woke/shared/unique-mod-variant'
import { overviewKind } from '@/web/woke/market/types'
import { ITEM_BY_REF } from '@/assets/data'
/* eslint-enable import-x/first */

const item = (file: string) => parseItem(fixture(`ninja-picks-price/${file}.txt`))

describe('PoE 1 price picks: the poe.ninja row asked for', () => {
  beforeAll(loadGameData)

  it('imbued gem: gem and support, in the ITEM namespace (ImbuedGem list), instant card', () => {
    const gem = item('gem-imbued-cyclone-fortify')
    expect(gem.imbuedGem).toBe(true)
    const q = exactDetailsId(gem)
    expect(q).toEqual({ ns: 'ITEM', name: 'Cyclone', variant: 'Fortify' })
    expect(picksByQuery(q!)?.chaos).toBe(18518)
    expect(instantCardKind(gem, q!.variant)).toBe(true)
  })

  it('imbued gems are kept for lookups, though over the unlisted cap', () => {
    expect(overviewKind('ImbuedGem', () => 10400)).toBe('lookup')
  })

  it('Scrying Orb: its map area\'s row, and the instant card', () => {
    const orb = item('scrying-orb-desert-spring')
    expect(orb.mapArea?.refName).toBe('Desert Spring')
    const q = exactDetailsId(orb)
    expect(q).toEqual({ ns: 'ITEM', name: 'Desert Spring', variant: undefined })
    expect(picksByQuery(q!)?.chaos).toBe(2344)
    expect(fixedPriceItem(orb)).toBe(true)
    expect(instantCardKind(orb, q!.variant)).toBe(true)
  })

  it('Scrying Orb of an area poe.ninja has no row for: no row (trade, as before)', () => {
    const q = exactDetailsId(item('scrying-orb-arsenal'))
    expect(q?.name).toBe('Arsenal')
    expect(picksByQuery(q!)).toBeNull()
  })

  it('Vaal transfigured gem: poe.ninja\'s "Vaal <base> (<transfigured>)" name', () => {
    const gem = item('gem-vaal-transfigured-ice-nova')
    const q = getDetailsId(gem)
    expect(q).toEqual({ ns: 'GEM', name: 'Vaal Ice Nova (Ice Nova of Frostbolts)', variant: '21/20c' })
    expect(picksByQuery(q!)?.chaos).toBe(35160)
  })

  it('Screams of the Desiccated: its shrine buffs\' row', () => {
    const q = getDetailsId(item('unique-screams-gloom-impenetrable'))
    expect(q).toEqual({ ns: 'ITEM', name: 'Screams of the Desiccated', variant: 'Gloom, Impenetrable' })
    expect(picksByQuery(q!)?.chaos).toBe(40786)
  })

  it('other gems and uniques are untouched', () => {
    expect(getDetailsId(parseItem(fixture('items/gem-transfigured.txt')))).toEqual({ ns: 'GEM', name: 'Ice Nova of Frostbolts', variant: '1' })
    expect(getDetailsId(parseItem(fixture('items/unique-headhunter.txt')))).toEqual({ ns: 'UNIQUE', name: 'Headhunter', variant: 'Leather Belt' })
  })
})

describe('name and mod readers', () => {
  beforeAll(loadGameData)

  it('imbued support from the trade line', () => {
    expect(imbuedSupport(['Supported by Level 1 Cast On Critical Strike'])).toBe('Cast On Critical Strike')
    expect(imbuedSupport(['Socketed Gems are Supported by Level 1 Fortify'])).toBeNull()
  })

  it('Vaal transfigured names, either way round', () => {
    const tf = ITEM_BY_REF('GEM', 'Absolution of Inspiring')![0]
    const vaal = ITEM_BY_REF('GEM', 'Vaal Absolution')![0]
    expect(vaalTransfiguredName(tf)).toBe('Vaal Absolution (Absolution of Inspiring)')
    expect(gemNinjaName(tf, vaal)).toBe('Vaal Absolution (Absolution of Inspiring)')
    expect(gemNinjaName(vaal, tf)).toBe('Vaal Absolution (Absolution of Inspiring)')
    expect(gemNinjaName(vaal, ITEM_BY_REF('GEM', 'Absolution')![0])).toBe('Vaal Absolution')
    expect(vaalTransfiguredName(ITEM_BY_REF('GEM', 'Ice Nova')![0])).toBeNull()
  })

  it('shrine buffs as poe.ninja\'s variant: A to Z, both wordings; an unknown buff leaves the plain row', () => {
    expect(shrineBuffsVariant(['You have Massive Shrine Buff while affected by no Flasks', 'Players have Acceleration Shrine Buff while affected by no Flasks'])).toBe('Acceleration, Massive')
    expect(shrineBuffsVariant(['You have Echoing Shrine Buff while affected by no Flasks'])).toBe('Echoing')
    expect(shrineBuffsVariant(['You have Covetous Shrine Buff while affected by no Flasks'])).toBeNull()
    expect(shrineBeltQuery('Headhunter', ['You have Echoing Shrine Buff while affected by no Flasks'])).toBeNull()
  })
})
