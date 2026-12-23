// Bug hunt 13 Dec: in PoE 2 a crossbow or a trap fills both hands, so a build's
// focus or buckler next to it can't just be added.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { characterStatus } from '@/web/woke/pob-builds/character'
import { takePersonal } from '@/web/woke/personal'
import { wornCompare } from '@/web/woke/pob-builds/worn-compare'
import type { PobItem } from '@/web/woke/pob-builds/widget'

// Bases from the real PoE 2 copies (testing/fixtures/poe2 HighDamageRareItem,
// RareTrap, RareFocus, RareBuckler).
const item = (name: string, base: string): PobItem => ({ rarity: 'RARE', name, base, sockets: '', implicits: [], mods: [] })
function wearInMainHand (main: PobItem) {
  takePersonal({ on: true, signedIn: true })
  characterStatus.value = {
    snapshot: { version: 1, account: 'a', readAt: 0, character: { name: 'whekq', league: 'Rise of the Abyssal', class: 'Mercenary', level: 80 }, gear: [{ slot: 'Weapon 1', item: main }], gems: [], tree: { nodes: [], clusterNodes: [], masteries: {}, jewels: [] } },
    error: null,
    pending: false,
    auto: false,
    nextAutoAt: 0
  }
}

describe('PoE 2 worn compare: two-handed weapons', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  }, 60_000)
  afterAll(() => {
    useGameReader(null)
    Data.useGameData('poe1')
  })

  it('a crossbow holds both hands', () => {
    wearInMainHand(item('Dragon Core', 'Siege Crossbow'))
    expect(wornCompare('Weapon 2', item('Doom Glimmer', 'Wreath Focus'))?.title).toBe('You hold Dragon Core in both hands')
  })

  it('so does a trap', () => {
    wearInMainHand(item('Hate Contraption', 'Brazier Trap'))
    expect(wornCompare('Weapon 2', item('Rune Guard', 'Aegis Buckler'))?.title).toBe('You hold Hate Contraption in both hands')
  })

  it('a one-handed weapon leaves the off hand empty', () => {
    wearInMainHand(item('Grim Bite', 'Acrid Wand'))
    expect(wornCompare('Weapon 2', item('Doom Glimmer', 'Wreath Focus'))?.title).toBe('Your offhand slot is empty')
  })
})
