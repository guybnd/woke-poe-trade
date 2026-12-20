// "Show mods" says each mod under a total is a prefix or suffix: the heading
// names the side, not only "Explicit" (affix audit, Dec 21). Real items, both games.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import { readFileSync } from 'fs'
import { resolve } from 'path'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { sourceModText } from '@/web/price-check/filters/source-mod-text'

const EN = JSON.parse(readFileSync(resolve(__dirname, '../../public/data/en/app_i18n.json'), 'utf8'))
const t = (key: string, args: unknown[] = []) => {
  const [a, b] = key.split('.')
  return String(EN[a][b]).replace('{0}', String(args[0]))
}
const headings = (text: string) => parseItem(text).newMods.map(m => sourceModText(m.info, t))

describe('PoE 1: the mod heading under a total', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('names prefixes, suffixes, the implicit and a crafted mod\'s side', () => {
    expect(headings(fixture('items/rare-ring.txt'))).toEqual([
      'Implicit',
      'Prefix "Rotund" (Tier: 3)',
      'Prefix "Resplendent" (Tier: 3)',
      'Suffix "of the Rainbow" (Tier: 4)',
      'Suffix "of the Volcano" (Tier: 3)',
      'Suffix "of Tzteosh" (Tier: 1)'
    ])
    const crafted = fixture('items/rare-ring.txt').replace('{ Prefix Modifier "Rotund" (Tier: 3) — Life }', '{ Master Crafted Prefix Modifier "Upgraded" (Rank: 1) — Life }')
    expect(headings(crafted)[1]).toBe('Crafted Prefix "Upgraded" (Rank: 1)')
  })

  it('every language has the two words', () => {
    for (const lang of ['en', 'ru', 'ko']) {
      const msgs = JSON.parse(readFileSync(resolve(__dirname, `../../public/data/${lang}/app_i18n.json`), 'utf8'))
      expect(msgs.item.mod_prefix, lang).toBeTruthy()
      expect(msgs.item.mod_suffix, lang).toBeTruthy()
    }
  })
})

describe('PoE 2: the mod heading under a total', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a fractured suffix, a desecrated suffix and a crafted prefix name their side', () => {
    expect(headings(fixture('poe2/RareRubyInstilled.txt'))).toEqual([
      'Prefix "Clashing" (Tier: 1)',
      'Prefix "Delirious" (Tier: 1)',
      'Fractured Suffix "of Potency" (Tier: 1)',
      'Suffix "of the Abyss" (Tier: 1)'
    ])
  })
})
