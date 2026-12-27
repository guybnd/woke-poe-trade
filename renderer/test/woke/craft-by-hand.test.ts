// Changing the item by hand in Craft: any rarity from anything, uncorrupt,
// sockets and runes, mods that raise the rarity, and PoE 1's corrupted
// implicits. Real items and data from each game.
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
import { corruptShape, freeOf, freeSockets, press, type SimItem } from '@/web/woke/craft/sim'
import { implicitsFor, type ImplicitFile } from '@/web/woke/craft/implicits'
import { MAX_SOCKETS, addStep, emptySocketsStep, levelStep, qualityStep, rarityStep, removeStep, resetStep, runeStep, socketStep, uncorrupted, uncorruptStep, unsocketStep } from '@/web/woke/craft/edits'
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
      if (game === 'poe1') { await Data.init(); return }
      Data.useGameData('poe2'); await Data.init()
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

// What the review found, on real items.
const vaalUntil = (item: SimItem, ctx: ReturnType<typeof read>['ctx'], want: RegExp, extra: Partial<Parameters<typeof press>[5]> = {}) => {
  const vaal = actionsFor(item.game).find(a => a.op === 'corrupt')!
  for (let k = 0; k < 400; k++) {
    const r = press(item, ctx.pool, vaal, [], Math.random, { game: item.game, corruptions: ['(15-25)% increased Armour'], shape: corruptShape(item.itemClass, item.rarity, true, item.name), ...extra })
    if (r && want.test(r.note)) return r.item
  }
  throw new Error(`no Vaal Orb outcome like ${want}`)
}

describe('poe2: corrupted, then not', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init(); useGameReader((await import('@/parser/poe2/steps')).POE2_READER) })

  it('Uncorrupt brings back exactly the item before the Vaal Orb: sockets, quality, a unique\'s values', () => {
    for (const [rel, want] of [['poe2/RareTalisman.txt', /socket/], ['poe2/WandRareItem.txt', /quality/], ['poe2/UniqueItem.txt', /multiplied/]] as const) {
      const { item, ctx } = read('poe2', rel)
      const bad = vaalUntil({ ...item, corrupted: false }, ctx, want)
      expect(bad.corrupted, rel).toBe(true)
      expect(uncorruptStep(bad).item, rel).toEqual({ ...item, corrupted: false })
    }
  })

  it('a change by hand on the corrupted item is still there once uncorrupted', () => {
    const { item, ctx } = read('poe2', 'poe2/RareTalisman.txt')
    const bad = vaalUntil({ ...item, corrupted: false }, ctx, /socket/)
    const back = uncorruptStep(levelStep(qualityStep(bad, bad.quality, 7).item, bad.itemLevel, 70, ctx.pool).item).item
    expect([back.quality, back.itemLevel, back.sockets]).toEqual([7, 70, item.sockets])
  })

  it('a corruption\'s enchantment counts in the numbers, from a copy and from an orb, and goes with it', () => {
    const text = fixture('poe2/CorruptedHelmetVaalAdvanced.txt').replace('19(20-10)% reduced Attribute Requirements', '20(15-25)% increased Armour')
    const r = readCopy('poe2', text, parseItem(text), files.poe2, kind2)
    if (!r.item) throw new Error('not read')
    const ar = (i: SimItem) => numbersOf(i, r.ctx, statLines(i, [])).defence!.ar
    expect(ar(r.item)).toBe(565)
    // 565 is with 81% + 20%; without the 20%: 565 / 2.01 * 1.81.
    expect(Math.abs(ar(uncorruptStep(r.item).item) - 565 / 2.01 * 1.81)).toBeLessThan(1)
    const again = vaalUntil(uncorruptStep(r.item).item, r.ctx, /gained \d+% increased Armour/)
    expect(ar(again)).toBeGreaterThan(ar(uncorruptStep(again).item))
  })

  it('a socket added next to a copy\'s runes is free, and takes a rune', () => {
    const { item } = read('poe2', 'poe2/RareTrap.txt')
    expect(item.runeLines.length).toBeGreaterThan(0)
    expect(freeSockets(item)).toBe(0)
    const more = socketStep(item, 1).item
    expect(freeSockets(more)).toBe(1)
    const full = runeStep(more, runesFor(item.itemClass)[0]).item
    expect([freeSockets(full), full.sockets, full.runeLines]).toEqual([0, item.sockets + 1, item.runeLines])
    expect(freeSockets(emptySocketsStep(full).item)).toBe(item.sockets)
  })

  it('a rune that gave room takes the mod past it along', () => {
    const { item } = read('poe2', 'poe2/RareRingResLife.txt')
    const suffixes = item.mods.filter(m => m.gen === 'suffix')
    const i: SimItem = { ...item, mods: [...item.mods, { ...suffixes[0], name: 'last' }], runes: ['R'], sockets: 1, extraSlots: { suffix: 1 } }
    const out = unsocketStep(i, 0, { name: 'R', lines: [], effect: { extra: { suffix: 1 } } } as unknown as Rune)
    expect(out.item.mods).toEqual(item.mods)
    expect(out.item.name).toBe(item.name)
    expect(out.note).toContain('no room for')
  })

  it('a mod that gave room takes the mod past it along; only a Rare keeps a bone\'s mods and marks', () => {
    const { item } = read('poe2', 'poe2/RareRingResLife.txt')
    const suffix = item.mods.find(m => m.gen === 'suffix')!
    const prefix = item.mods.find(m => m.gen === 'prefix')!
    const giver = { ...prefix, lines: ['+1 Suffix Modifier allowed'] }
    const full: SimItem = { ...item, extraSlots: { suffix: 1 }, mods: [giver, { ...suffix }, { ...suffix }, { ...suffix }, { ...suffix }] }
    const out = removeStep(full, giver)
    expect([out.item.mods.length, out.item.extraSlots]).toEqual([3, undefined])
    expect(out.note).toContain('no room for')
    const magic = (...mods: SimItem['mods']) => rarityStep({ ...item, mods }, 'magic')
    expect(magic(prefix, { ...suffix, desecrated: true }).item.mods).toEqual([prefix])
    expect(magic(prefix, { ...suffix, lines: [], desecrated: true, unrevealed: true }).note).toBe('Made magic: the unrevealed suffix came off')
    expect(magic({ ...prefix, lines: [], mark: { kind: 'forge' } }).note).toBe('Made magic: the Forgemark came off')
    const up = magic({ ...prefix, mark: { kind: 'upgrade' } }).item.mods
    expect([up.length, up[0].mark]).toEqual([1, undefined])
  })

  it('a desecrated mod makes any item Rare at once; a charm takes none', () => {
    const { item } = read('poe2', 'poe2/RareRingResLife.txt')
    const white = resetStep(item, item, 'normal').item
    const mod = item.mods.find(m => m.mod)!.mod!
    expect(addStep(white, mod, () => 0.5, { desecrated: true }).item.rarity).toBe('rare')
    expect(addStep(white, mod, () => 0.5).item.rarity).toBe('magic')
    expect(rarityFor({ ...item, kind: 'Charms', rarity: 'magic', mods: [] }, 'prefix', true)).toBe(null)
  })
})

describe('poe1: corrupted, then not', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init() })
  const copy = (text: string) => {
    const r = readCopy('poe1', text, parseItem(text), files.poe1, poe1KindOf)
    if (!r.item) throw new Error('not read')
    return { item: r.item, ctx: r.ctx }
  }

  it('a copied Vaal Orb implicit shows and counts, and its damage goes with it', () => {
    const { item, ctx } = copy(fixture('items/rare-sword-ele-chaos.txt').replace('{ Implicit Modifier — Damage, Critical }\n+25% to Global Critical Strike Multiplier', '{ Corruption Implicit Modifier — Damage, Physical, Attack }\n20(16-20)% increased Physical Damage').trimEnd() + '\n--------\nCorrupted\n')
    expect(item.implicits).toEqual(['20% increased Physical Damage'])
    const pdps = (i: SimItem) => numbersOf(i, ctx, statLines(i, [])).weapon!.pdps
    const clean = uncorruptStep(item, ['+25% to Global Critical Strike Multiplier']).item
    expect(clean.implicits).toEqual(['+25% to Global Critical Strike Multiplier'])
    expect(pdps(item) / pdps(clean)).toBeCloseTo(1.2, 1)
  })

  it('a twice corrupted unique shows its own implicit and both of the orb\'s', () => {
    const { item } = copy(fixture('items/unique-belt-twice-corrupted.txt'))
    expect(item.corrupted).toBe(true)
    expect(item.implicits).toHaveLength(3)
  })

  it('its own implicit back, what it keeps off the item is back too', () => {
    const { item } = read('poe1', 'items/rare-ring.txt')
    expect(uncorrupted({ ...item, corrupted: true }, ['Cannot roll Caster Modifiers']).cannotRoll).toEqual(['caster'])
    expect(uncorrupted({ ...item, corrupted: true, cannotRoll: ['caster'] }, []).cannotRoll).toBeUndefined()
  })

  it('a unique rerolled as a Rare rolls its base\'s mods, and Uncorrupt brings the unique back', () => {
    const { item, ctx } = read('poe1', 'items/unique-watchers-eye.txt')
    const body = read('poe1', 'items/rare-body-armour-tiers.txt')
    const white = { item: resetStep(body.item, body.item, 'normal').item, pool: body.ctx.pool }
    const bad = vaalUntil(item, ctx, /rerolled as a rare/, { white })
    expect(bad.mods.length).toBeGreaterThanOrEqual(4)
    expect([bad.rarity, bad.kind, bad.name]).toEqual(['rare', body.item.kind, white.item.base])
    expect(uncorruptStep(bad).item).toBe(item)
  })

  it('two fractured prefixes on a Normal item: a suffix makes it Rare, not an overfull Magic', () => {
    const { item } = read('poe1', 'items/rare-body-armour-tiers.txt')
    const mods = item.mods.filter(m => m.gen === 'prefix').slice(0, 2).map(m => ({ ...m, fractured: true }))
    expect(mods).toHaveLength(2)
    expect(rarityFor({ ...item, rarity: 'normal', mods }, 'suffix')).toBe('rare')
  })

  it('Warstaves get no caster implicits', () => {
    expect(implicitsFor(implicits, 'Warstaves', 86).some(x => /Spell Damage|Cast Speed/.test(x.text))).toBe(false)
    expect(implicitsFor(implicits, 'Staves', 86).some(x => /Spell Damage/.test(x.text))).toBe(true)
  })
})

describe('poe2: flasks, sockets and runes', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init(); useGameReader((await import('@/parser/poe2/steps')).POE2_READER) })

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
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init() })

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
