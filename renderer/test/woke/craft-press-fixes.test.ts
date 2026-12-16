// Craft bug hunt (16 Dec): presses that did the wrong thing, each with a real
// item from each game it touches and the real mod data.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, template, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { POE1_ACTIONS, POE2_ACTIONS, POE2_OMENS, type CraftAction } from '@/web/woke/craft/actions'
import { press, reforge, simItemOf, freeOf, type ForgeData, type SimItem, type Random } from '@/web/woke/craft/sim'
import { outcomeOf } from '@/web/woke/craft/engine'
import { divined, rollRows } from '@/web/woke/craft/divine'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const forge = JSON.parse(readFileSync(join(DATA, 'poe2/forgemarks.json'), 'utf8')) as ForgeData

function seeded (seed: number): Random {
  let s = (seed * 48271 + 11) % 2147483647 || 1
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646 }
}
// The given numbers first, then a seeded stream.
const after = (first: number[], seed = 1): Random => { const rest = seeded(seed); let i = 0; return () => i < first.length ? first[i++] : rest() }
const act = (list: CraftAction[], id: string) => list.find(a => a.id === id)!
const omen = (name: string) => POE2_OMENS.find(o => o.name === name)!

interface Read { item: SimItem, pool: ModPool }
function read (game: 'poe1' | 'poe2', file: CraftModFile, rel: string): Read {
  const text = fixture(rel)
  const parsed = parseItem(text)
  const raw = readCraftItem(game, text, parsed, file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: simItemOf(matchMods(raw, pool), parsed.runeSockets ?? 0, parsed.runeMods ?? []), pool }
}
const has = (item: SimItem, text: string) => item.mods.find(m => m.lines.some(l => l.includes(text)))!

let p1: Record<string, Read> = {}
let p2: Record<string, Read> = {}
beforeAll(async () => {
  await Data.init('en')
  p1 = {
    ring: read('poe1', poe1File, 'items/magic-ring.txt'),
    body: read('poe1', poe1File, 'items/rare-body-armour-tiers.txt'),
    white: read('poe1', poe1File, 'items/normal-glorious-plate.txt')
  }
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  p2 = {
    ring: read('poe2', poe2File, 'poe2/RareRingResLife.txt'),
    body: read('poe2', poe2File, 'poe2/FracturedFireResBody.txt')
  }
})

describe('PoE 1 Vaal Orb: "rerolled as a rare"', () => {
  // The outcome list is none, implicit, sockets, brick: 0.99 picks brick.
  it('a magic item becomes a rare with 4 to 6 mods', () => {
    const { item, pool } = p1.ring
    expect(item.rarity).toBe('magic')
    const r = press(item, pool, act(POE1_ACTIONS, 'vaal'), [], after([0.99]), { game: 'poe1' })!
    expect(r.note).toMatch(/rerolled as a rare/)
    expect(r.item.rarity).toBe('rare')
    expect(r.item.corrupted).toBe(true)
    expect(r.item.mods.length).toBeGreaterThanOrEqual(4)
  })
  it('a white item can be corrupted, and a brick makes it rare too', () => {
    const { item, pool } = p1.white
    expect(item.rarity).toBe('normal')
    expect(outcomeOf(item, pool, act(POE1_ACTIONS, 'vaal')).ok).toBe(true)
    const r = press(item, pool, act(POE1_ACTIONS, 'vaal'), [], after([0.99]), { game: 'poe1' })!
    expect(r.item.rarity).toBe('rare')
    expect(r.item.mods.length).toBeGreaterThanOrEqual(4)
  })
})

describe('PoE 2 Vaal Orb', () => {
  it('takes a white item', () => {
    const { item, pool } = p2.ring
    const white: SimItem = { ...item, rarity: 'normal', mods: [] }
    expect(outcomeOf(white, pool, act(POE2_ACTIONS, 'vaal')).ok).toBe(true)
  })
  it('an enchantment outcome: the note says what the item got', () => {
    const { item, pool } = p2.ring
    // Outcomes: none, enchant, reroll, socket: 0.3 picks enchant.
    const corruptions = ['+(10-15)% to Fire Resistance', '(5-10)% increased Rarity of Items found']
    for (let seed = 1; seed < 20; seed++) {
      const r = press(item, pool, act(POE2_ACTIONS, 'vaal'), [], after([0.3], seed), { game: 'poe2', corruptions })!
      expect(r.note).toBe(`Corrupted: gained ${r.item.enchant}`)
    }
  })
})

describe('Divine Orb leaves fractured mods alone', () => {
  it('PoE 2: the fractured line keeps its numbers; the Rolls tab leaves it out', () => {
    const { item, pool } = p2.body
    const frac = item.mods.find(m => m.fractured)!
    expect(frac).toBeTruthy()
    for (let seed = 1; seed < 10; seed++) {
      const r = press(item, pool, act(POE2_ACTIONS, 'divine'), [], seeded(seed), { game: 'poe2' })!
      expect(r.item.mods.find(m => m.fractured)!.lines).toEqual(frac.lines)
      expect(divined(item, seeded(seed)).mods.find(m => m.fractured)!.lines).toEqual(frac.lines)
    }
    const i = item.mods.indexOf(frac)
    expect(rollRows(item).some(r => r.key.startsWith(`${i}|`))).toBe(false)
  })
  it('PoE 1: a fractured mod keeps its numbers', () => {
    const { item, pool } = p1.body
    const life = has(item, 'maximum Life')
    const fr: SimItem = { ...item, fractured: true, mods: item.mods.map(m => m === life ? { ...m, fractured: true } : m) }
    for (let seed = 1; seed < 10; seed++) {
      const r = press(fr, pool, act(POE1_ACTIONS, 'divine'), [], seeded(seed), { game: 'poe1' })!
      expect(has(r.item, 'maximum Life').lines).toEqual(life.lines)
    }
  })
})

describe('PoE 2 Chaos Orb with a side omen', () => {
  it('the omen limits what goes, not what comes: the other side can be added', () => {
    const { item, pool } = p2.ring
    // Two prefixes and one suffix: room on both sides once one goes.
    const pre = item.mods.filter(m => m.gen === 'prefix').slice(0, 2)
    const suf = item.mods.filter(m => m.gen === 'suffix').slice(0, 1)
    const small: SimItem = { ...item, mods: [...pre, ...suf] }
    expect(freeOf(small)).toEqual({ prefix: 1, suffix: 2 })
    const o = outcomeOf(small, pool, act(POE2_ACTIONS, 'chaos'), [omen('Omen of Sinistral Erasure')])
    expect(o.ok).toBe(true)
    expect(o.removes!.every(r => r.mod.gen === 'prefix')).toBe(true)
    const sufChance = o.adds.suffix.reduce((s, l) => s + (l.chance ?? 0), 0)
    expect(sufChance).toBeGreaterThan(0)
  })
})

describe('PoE 2 Upgrading Forgemark', () => {
  it('raises the same stat one tier, never another stat of its family', () => {
    // A body armour (FracturedFireResBody's class) has families holding two
    // stats whose tier numbers collide; take each one that has a tier above it.
    const { item, pool } = p2.body
    const clash = pool.mods.filter(a => a.tier > 1 &&
      pool.mods.some(b => b.family === a.family && b.gen === a.gen && b.tier === a.tier - 1 && template(b.text) !== template(a.text)) &&
      pool.mods.some(b => b.family === a.family && b.gen === a.gen && b.tier === a.tier - 1 && template(b.text) === template(a.text)))
    expect(clash.length, 'body armour families with two stats sharing tier numbers').toBeGreaterThan(0)
    for (const c of clash) {
      // On a clean item of level 30 so the mark's level cap passes.
      const mod = { name: c.name, gen: c.gen, tier: c.tier, lines: [c.text.split('\n')[0]], tags: [], mod: c, crafted: false, fractured: false, desecrated: false, unrevealed: false } as SimItem['mods'][number]
      const low: SimItem = { ...item, itemLevel: 30, fractured: false, mods: [mod] }
      const marked = press(low, pool, act(POE2_ACTIONS, 'upgrade-hide'), [], seeded(1), { game: 'poe2', target: low.mods[0] })
      expect(marked, c.text).toBeTruthy()
      const got = reforge(marked!.item, pool, forge, seeded(2))!.item.mods.find(x => x.fractured)!
      expect(got.mod!.tier, c.text).toBe(c.tier - 1)
      expect(template(got.mod!.text), c.text).toBe(template(c.text))
    }
  })
})
