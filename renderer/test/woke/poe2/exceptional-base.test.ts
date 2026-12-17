// PoE 2 Verisium-made gear copies as "Exceptional Vaal Tower Shield": the
// price check read the whole name as the base and showed "Unknown item base
// type". PoE 1 has no such gear; its "Exceptional Eldritch Ember" must stay.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'

const parse = (text: string) => parseClipboard(text)

describe('PoE 2: Exceptional gear reads as its base', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(() => useGameReader(null))

  it('a normal Exceptional Vaal Tower Shield is a Vaal Tower Shield', () => {
    const item = parseItem(fixture('poe2/ExceptionalShield.txt'))
    expect(item.info.refName).toBe('Vaal Tower Shield')
  })

  it('a rare one with "Exceptional" on its base line', () => {
    const text = ['Item Class: Tower Shields', 'Rarity: Rare', 'Doom Bastion', 'Exceptional Vaal Tower Shield', '--------', 'Armour: 244', '--------', 'Item Level: 80'].join('\n')
    const item = parse(text)._unsafeUnwrap()
    expect(item.info.refName).toBe('Vaal Tower Shield')
  })

  it('Exceptional Verisium, a currency, keeps its name', () => {
    const text = ['Item Class: Stackable Currency', 'Rarity: Currency', 'Exceptional Verisium', '--------', 'Stack Size: 1/20'].join('\n')
    const item = parse(text)._unsafeUnwrap()
    expect(item.info.refName).toBe('Exceptional Verisium')
  })

  it('an ordinary base is unchanged', () => {
    const item = parseItem(fixture('poe2/NormalShield.txt'))
    expect(item.info.refName).toBe('Polished Targe')
  })

  it('a magic one with affixes around the name', () => {
    const text = ['Item Class: Tower Shields', 'Rarity: Magic', 'Exceptional Vaal Tower Shield of the Fox', '--------', 'Armour: 244', '--------', 'Item Level: 80', '--------', '+12 to Dexterity'].join('\n')
    expect(parse(text)._unsafeUnwrap().info.refName).toBe('Vaal Tower Shield')
  })
})

describe('PoE 1: unchanged', () => {
  beforeAll(async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('Exceptional Eldritch Ember keeps its name', () => {
    const text = ['Item Class: Stackable Currency', 'Rarity: Currency', 'Exceptional Eldritch Ember', '--------', 'Stack Size: 1/10'].join('\n')
    const item = parse(text)._unsafeUnwrap()
    expect(item.info.refName).toBe('Exceptional Eldritch Ember')
  })

  it('a normal base still reads', () => {
    const item = parseItem(fixture('items/normal-glorious-plate.txt'))
    expect(item.info.refName).toBe('Glorious Plate')
  })
})
