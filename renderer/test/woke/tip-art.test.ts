import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { artName, headerArt, separatorArt } from '@/web/woke/ui/tooltip/tip-art'
import { piecesFrom } from '../../scripts/build-tooltip-art.mjs'

const PUBLIC = path.resolve(__dirname, '../../public')
const files = (css: string) => [...css.matchAll(/url\(([^)]+)\)/g)].map(m => m[1])
const exists = (url: string) => fs.existsSync(path.join(PUBLIC, url))

describe('tooltip art per game', () => {
  it('gives every gem colour the gem bar', () => {
    expect(artName('gem-r')).toBe('gem')
    expect(artName('unique', true)).toBe('relic')
  })

  it('PoE 2: its own art for uniques, rares and the rest, one line and two; a gem has no bar but the skill tooltip's green divider', () => {
    expect(headerArt('gem-b', false, { poe2: true })).toBeUndefined()
    expect(separatorArt('gem-b', { poe2: true })).toBe('url(/images/item-frame/poe2/skill-divider.png)')
    expect(exists(files(separatorArt('gem-b', { poe2: true })!)[0])).toBe(true)
    for (const frame of ['unique', 'rare', 'magic', 'normal', 'currency', 'quest']) {
      for (const double of [false, true]) {
        const art = headerArt(frame, double, { poe2: true })!
        expect(art, `${frame} ${double}`).toBeDefined()
        expect(files(art.backgroundImage).every(f => f.startsWith('/images/item-frame/poe2/') && exists(f)), `${frame} ${double}`).toBe(true)
      }
      const sep = separatorArt(frame, { poe2: true })!
      expect(exists(files(sep)[0]), frame).toBe(true)
    }
  })

  it('PoE 1: its gem bar is new; a two-line gem, a card and a quest keep the plain band', () => {
    const gem = headerArt('gem-g', false, { poe2: false })!
    expect(files(gem.backgroundImage)).toEqual(['/images/item-frame/header-gem-left.png', '/images/item-frame/header-gem-right.png', '/images/item-frame/header-gem-middle.png'])
    expect(files(gem.backgroundImage).every(exists)).toBe(true)
    expect(exists(files(separatorArt('gem-g', { poe2: false })!)[0])).toBe(true)
    expect(headerArt('gem-g', true, { poe2: false })).toBeUndefined()
    expect(headerArt('card', false, { poe2: false })).toBeUndefined()
    expect(separatorArt('quest', { poe2: false })).toBeUndefined()
    // The frames it had before are unchanged.
    expect(files(headerArt('unique', true, { poe2: false })!.backgroundImage)[0]).toBe('/images/item-frame/header-double-unique-left.png')
  })
})

describe('build-tooltip-art', () => {
  // Lines as the game's art/uiimages1.txt has them (PoE 2 1.0).
  const UI = [
    '"Art/2DArt/UIImages/InGame/ItemsHeaderGemLeft" "Art/Textures/Interface/2D/2DArt/UIImages/InGame/ItemsHeaderGemLeft.dds" 0 0 46 54',
    '"Art/2DArt/UIImages/InGame/ItemsHeaderDoubleGemLeft" "Art/Textures/Interface/2D/2DArt/UIImages/InGame/ItemsHeaderDoubleGemLeft.dds" 0 0 70 87',
    '"Art/2DArt/UIImages/InGame/ItemsHeaderUniqueLeft" "Art/Textures/Interface/2D/2DArt/UIImages/InGame/ItemsHeaderUniqueLeft.dds" 0 0 70 87',
    '"Art/2DArt/UIImages/InGame/ItemsHeaderUniqueSingleLineLeft" "Art/Textures/Interface/2D/2DArt/UIImages/InGame/ItemsHeaderUniqueSingleLineLeft.dds" 0 0 46 54',
    '"Art/2DArt/UIImages/InGame/4K/ItemsHeaderGemLeft" "Art/Textures/Interface/2D/2DArt/UIImages/InGame/4K/ItemsHeaderGemLeft.dds" 0 0 95 118',
    '"Art/2DArt/UIImages/InGame/ItemsSeparatorGem" "Art/Textures/Interface/2D/2DArt/UIImages/InGame/ItemsSeparatorGem.dds" 0 0 362 12'
  ].join('\r\n')

  it("reads each piece's file and box; a unique's plain bar is its two-line one", () => {
    const pieces = piecesFrom(UI, ['Gem', 'Unique']) as Array<{ file: string, art: string, box: number[] }>
    const by = Object.fromEntries(pieces.map(p => [p.file, p]))
    expect(by['header-gem-left.png'].box).toEqual([0, 0, 46, 54])
    expect(by['header-double-gem-left.png'].art).toMatch(/ItemsHeaderDoubleGemLeft\.dds$/)
    expect(by['header-unique-left.png'].art).toMatch(/UniqueSingleLineLeft\.dds$/)
    expect(by['header-double-unique-left.png'].art).toMatch(/ItemsHeaderUniqueLeft\.dds$/)
    expect(by['separator-gem.png'].box).toEqual([0, 0, 362, 12])
    // Never the 4K set.
    expect(pieces.some(p => p.art.includes('/4K/'))).toBe(false)
  })
})
