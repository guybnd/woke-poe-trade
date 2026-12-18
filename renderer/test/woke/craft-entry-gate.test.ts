// Craft bug hunt (16 Dec): the Craft button (price check) and the Craft key
// (Ctrl + Space search) show only for items Craft has a mod list for, or a
// unique; never for an unidentified copy. Real copies from each game.
import { describe, it, expect, beforeAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'
import { craftsCopy, craftsEntry } from '@/web/woke/craft/copy-text'

const info = (ns: 'ITEM' | 'UNIQUE', name: string) => Data.ITEM_BY_REF(ns, name)![0]

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('price check: gear, jewels, abyss jewels and uniques yes; cluster jewels, flasks, charts and unidentified copies no', () => {
    expect(craftsCopy(fixture('items/rare-body-armour-tiers.txt'))).toBe(true)
    expect(craftsCopy(fixture('items/rare-viridian-jewel.txt'))).toBe(true)
    expect(craftsCopy(fixture('items/rare-murderous-eye-jewel.txt'))).toBe(true)
    expect(craftsCopy(fixture('items/unique-baleful-dominion.txt'))).toBe(true)
    expect(craftsCopy(fixture('items/rare-cluster-large.txt'))).toBe(false)
    // A magic cluster jewel names its base inside its own name.
    expect(craftsCopy(['Item Class: Jewels', 'Rarity: Magic', 'Feverish Large Cluster Jewel of Potency', '--------', 'Item Level: 84', '--------', 'Adds 8 Passive Skills (enchant)'].join('\n'))).toBe(false)
    expect(craftsCopy(fixture('items/magic-flask.txt'))).toBe(false)
    expect(craftsCopy(fixture('items/chart-sandy-seabed.txt'))).toBe(false)
    expect(craftsCopy(fixture('items/rare-unid-gloves.txt'))).toBe(false)
  })

  it('search: gear, jewel and abyss jewel bases yes; cluster and Timeless jewels, viscera, logbooks and flasks no', () => {
    expect(craftsEntry(info('ITEM', 'Astral Plate'))).toBe(true)
    expect(craftsEntry(info('ITEM', 'Jewelled Foil'))).toBe(true)
    expect(craftsEntry(info('ITEM', 'Cobalt Jewel'))).toBe(true)
    expect(craftsEntry(info('ITEM', 'Searching Eye Jewel'))).toBe(true)
    for (const name of ['Large Cluster Jewel', 'Timeless Jewel', 'Expedition Logbook', 'Divine Life Flask']) {
      expect(craftsEntry(info('ITEM', name)), name).toBe(false)
    }
    const viscera = Data.ITEM_BY_REF('ITEM', 'Ghostly Claw')?.[0]
    if (viscera) expect(craftsEntry(viscera)).toBe(false)
  })
})

describe('PoE 2', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en') })

  it('price check: gear, charms and uniques yes; tablets, ultimatums and unidentified copies no', () => {
    expect(craftsCopy(fixture('poe2/RareRingResLife.txt'))).toBe(true)
    expect(craftsCopy(fixture('poe2/CharmQuality.txt'))).toBe(true)
    expect(craftsCopy(fixture('poe2/TabletRareRemnant.txt'))).toBe(false)
    expect(craftsCopy(fixture('poe2/TabletMagic.txt'))).toBe(false)
    expect(craftsCopy(fixture('poe2/InscribedUltimatum.txt'))).toBe(false)
    expect(craftsCopy(fixture('poe2/UnidentifiedBase.txt'))).toBe(false)
    expect(craftsCopy(fixture('poe2/UnidentifiedUnique.txt'))).toBe(false)
  })

  it('search: gear, jewels, life flasks and charms (PoE 2 has their mod lists) yes', () => {
    expect(craftsEntry(info('ITEM', 'Gemini Crossbow'))).toBe(true)
    const jewel = Data.ITEM_BY_REF('ITEM', 'Sapphire')?.[0]
    expect(jewel && craftsEntry(jewel)).toBe(true)
    const flask = Data.ITEM_BY_REF('ITEM', 'Ultimate Life Flask')?.[0]
    expect(flask && craftsEntry(flask)).toBe(true)
    const charm = Data.ITEM_BY_REF('ITEM', 'Thawing Charm')?.[0]
    expect(charm && craftsEntry(charm)).toBe(true)
  })
})
