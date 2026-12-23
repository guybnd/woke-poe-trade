// Changing the item by hand in Craft (Guy, 24 Dec): any rarity from anything,
// uncorrupt, sockets and runes, mods that raise the rarity, and PoE 1's
// corrupted implicits. Real items and data from each game.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { actionsFor } from '@/web/woke/craft/actions'
import { readCopy } from '@/web/woke/craft/read'
import { rarityFor } from '@/web/woke/craft/engine'
import { corruptShape, freeOf, press, type SimItem } from '@/web/woke/craft/sim'
import { implicitsFor, type ImplicitFile } from '@/web/woke/craft/implicits'
import { MAX_SOCKETS, addStep, emptySocketsStep, resetStep, runeStep, socketStep, uncorrupted, uncorruptStep, unsocketStep } from '@/web/woke/craft/edits'
import { modRows, poolRows } from '@/web/woke/craft/rows'
import { numbersOf, statLines } from '@/web/woke/craft/numbers'
import type { CraftGame, CraftModFile } from '@/web/woke/craft/pool'
import type { Rune } from '@/web/woke/craft/poe2/runes'

const json = <T>(f: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', f), 'utf8')) as T
const files: Record<CraftGame, CraftModFile> = { poe1: json('craft-mods.json'), poe2: json('poe2/mod-tiers.json') }
const implicits = json<ImplicitFile>('corrupted-implicits.json')
let kind2: KindOf
let runesFor: (cls: string) => Rune[]
function read (game: CraftGame, rel: string) {
  const text = fixture(rel)
  const r = readCopy(game, text, parseItem(text), files[game], game === 'poe2' ? kind2 : poe1KindOf)
  if (!r.item) throw new Error(`no mod list for ${rel}`)
  return { item: r.item, ctx: r.ctx }
}

for (const [game, rare] of [['poe1', 'items/rare-body-armour-tiers.txt'], ['poe2', 'poe2/RareRingResLife.txt']] as const) {
  describe(`${game}: by hand`, () => {
    beforeAll(async () => {
      if (game === 'poe1') { await Data.init('en'); return }
      Data.useGameData('poe2'); await Data.init('en')
      useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
      kind2 = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
      runesFor = (await import('@/web/woke/craft/poe2/runes')).runesFor
    })

    it('mods added by a click turn a Normal item Magic, then Rare, and stop when a side is full', () => {
      const { item, ctx } = read(game, rare)
      let i: SimItem = resetStep(item, item, 'normal').item
      expect(i.mods).toEqual([])
      const seen: string[] = []
      for (const side of ['prefix', 'suffix', 'prefix', 'suffix', 'prefix', 'suffix'] as const) {
        const row = modRows(i, ctx.pool, side, null, null).find(r => (r.state === 'can' || r.lock === 'full') && r.tiers.some(t => !t.tooHigh))!
        const s = addStep(i, row.tiers.find(t => !t.tooHigh)!.mod, () => 0.5)
        if (s.item.rarity !== i.rarity) expect(s.note).toContain(`: now ${s.item.rarity[0].toUpperCase()}${s.item.rarity.slice(1)}`)
        i = s.item
        seen.push(i.rarity)
      }
      expect(seen).toEqual(['magic', 'magic', 'rare', 'rare', 'rare', 'rare'])
      expect(freeOf(i)).toEqual({ prefix: 0, suffix: 0 })
      expect(rarityFor(i, 'prefix')).toBe(null)
      expect(new Set(i.mods.map(m => m.mod!.family)).size).toBe(6)
    })

    it('a second prefix on a Magic item with a free suffix makes it Rare too', () => {
      const { item } = read(game, rare)
      const one: SimItem = { ...item, rarity: 'magic', mods: item.mods.filter(m => m.gen === 'prefix').slice(0, 1) }
      expect(rarityFor(one, 'suffix')).toBe('magic')
      expect(rarityFor(one, 'prefix')).toBe('rare')
      expect(rarityFor({ ...item, rarity: 'unique' }, 'prefix')).toBe(null)
    })

    it('uncorrupt takes off what corrupting added; a reset from a corrupted item uncorrupts it', () => {
      const { item } = read(game, rare)
      const bad: SimItem = { ...item, corrupted: true, enchant: 'x', enchant2: 'y', destroyed: true, implicits: ['z'] }
      const clean = uncorruptStep(bad).item
      expect([clean.corrupted, clean.enchant, clean.enchant2, clean.destroyed, clean.implicits]).toEqual([false, null, null, undefined, undefined])
      expect(clean.mods).toBe(item.mods)
      const magic = resetStep(bad, uncorrupted(bad), 'magic')
      expect([magic.item.corrupted, magic.item.rarity]).toEqual([false, 'magic'])
      expect(magic.note).toContain('uncorrupted')
      expect(magic.item.mods.filter(m => m.gen === 'prefix').length).toBeLessThanOrEqual(1)
    })
  })
}

describe('poe2: flasks, sockets and runes', () => {
  it('a flask never turns Rare', () => {
    const { item } = read('poe2', 'poe2/RareRingResLife.txt')
    const flask: SimItem = { ...item, kind: 'Life_Flasks', rarity: 'magic', mods: item.mods.slice(0, 2).map((m, n) => ({ ...m, gen: n ? 'suffix' : 'prefix' })) }
    expect(rarityFor(flask, 'prefix')).toBe(null)
  })

  it('a rune takes a new socket when none is free, and gives its room back when it comes out', () => {
    const { item } = read('poe2', 'poe2/RareFlail.txt')
    const runes = runesFor(item.itemClass)
    const room = runes.find(r => r.effect.extra)!
    let i: SimItem = { ...item, runes: [], runeLines: [], sockets: 0, extraSlots: undefined }
    i = runeStep(i, room).item
    expect([i.sockets, i.runes]).toEqual([1, [room.name]])
    expect(i.extraSlots).toBeTruthy()
    i = unsocketStep(i, 0, room).item
    expect([i.sockets, i.runes, i.extraSlots]).toEqual([1, [], undefined])
    expect(runeStep(i, room).item.sockets).toBe(1)
    expect(socketStep(i, 1).item.sockets).toBe(2)
    expect(MAX_SOCKETS).toBe(3)
  })

  it('the runes a copy came with come out together, their damage with them', () => {
    const { item, ctx } = read('poe2', 'poe2/HighDamageRareItem.txt')
    expect(item.runeLines.length).toBeGreaterThan(0)
    const out = emptySocketsStep(item).item
    expect(out.runeLines).toEqual([])
    expect(out.sockets).toBe(item.sockets)
    const dps = (i: SimItem) => numbersOf(i, ctx, statLines(i, [])).weapon!.dps
    expect(dps(out)).toBeLessThan(dps(item))
  })

  it('a rune pool\'s mods can be added to a Normal item', () => {
    const { item, ctx } = read('poe2', 'poe2/RareFlail.txt')
    const white: SimItem = { ...item, rarity: 'normal', mods: [] }
    const rows = [...poolRows(white, ctx.pool, 'prefix'), ...poolRows(white, ctx.pool, 'suffix')].flatMap(p => p.rows)
    if (rows.length) expect(rows.some(r => r.state === 'can')).toBe(true)
  })
})

describe('poe1: corrupted implicits', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('every kind of gear Craft knows has them, and their chances add up', () => {
    const classes = ['Body Armours', 'Helmets', 'Gloves', 'Boots', 'Shields', 'Quivers', 'Rings', 'Amulets', 'Belts', 'Bows', 'Staves', 'Warstaves', 'Wands', 'Sceptres', 'Claws', 'Daggers', 'Rune Daggers', 'One Hand Swords', 'Thrusting One Hand Swords', 'One Hand Axes', 'One Hand Maces', 'Two Hand Swords', 'Two Hand Axes', 'Two Hand Maces', 'Jewels', 'Abyss Jewels']
    for (const c of classes) {
      const list = implicitsFor(implicits, c, 86)
      expect(list.length, c).toBeGreaterThan(4)
      expect(list.reduce((n, x) => n + x.chance, 0), c).toBeCloseTo(1, 6)
      expect(new Set(list.map(x => x.text)).size, c).toBe(list.length)
    }
    expect(implicitsFor(implicits, 'Boots', 1).length).toBeLessThan(implicitsFor(implicits, 'Boots', 86).length)
    expect(implicitsFor(implicits, 'Gloves', 86).some(x => /^Curse Enemies with \w+ on Hit$/.test(x.text))).toBe(true)
  })

  it('a Vaal Orb\'s implicit takes the place of the item\'s own, and its damage counts', () => {
    const { item, ctx } = read('poe1', 'items/rare-sword-ele-chaos.txt')
    const vaal = actionsFor('poe1').find(a => a.id === 'vaal')!
    const list = implicitsFor(implicits, item.itemClass, item.itemLevel)
    let got: SimItem | null = null
    let n = 0
    const rnd = () => [0.3, 0.5, 0.2, 0.9, 0.7][n++ % 5]
    for (let k = 0; k < 40 && !got?.implicits; k++) got = press(item, ctx.pool, vaal, [], rnd, { game: 'poe1', implicits: list, shape: corruptShape(item.itemClass, 'rare', false) })!.item
    expect(got!.corrupted).toBe(true)
    expect(got!.implicits!.join()).not.toMatch(/\(\d/)
    const speed: SimItem = { ...item, implicits: ['10% increased Attack Speed'] }
    const aps = (i: SimItem) => numbersOf(i, ctx, statLines(i, [])).weapon!.aps
    expect(aps(speed)).toBeGreaterThan(aps(item))
  })
})
