// Liquid Emotions on PoE 2 jewels (Guy, 18 Dec, pick A2): the game's
// LiquidEmotionOutcomes table, listed for the jewel's colour; held like a
// Perfect essence, an emotion removes a random mod and adds its own, crafted.
// PoE 1 has no emotions on jewels.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { essenceOutcome, limitsFor } from '@/web/woke/craft/engine'
import { pressEssence, simItemOf } from '@/web/woke/craft/sim'
import { emotionRows, emotionHold, jewelOf, type EmotionFile } from '@/web/woke/craft/poe2/emotions'
import type { CraftAction } from '@/web/woke/craft/actions'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const emotions = JSON.parse(readFileSync(join(DATA, 'poe2/emotions.json'), 'utf8')) as EmotionFile
const ACTION: CraftAction = { id: 'emotion', name: 'emotion', game: 'poe2', group: 'other', takes: ['rare'], op: 'essence', text: '' }

function seeded (seed: number) {
  let a = seed
  return () => {
    a |= 0; a = a + 0x6D2B79F5 | 0
    let t = Math.imul(a ^ a >>> 15, 1 | a)
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t
    return ((t ^ t >>> 14) >>> 0) / 4294967296
  }
}

describe('PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader(POE2_READER)
  })
  function ruby () {
    const text = fixture('poe2/RareRubyJewel.txt')
    const raw = readCraftItem('poe2', text, parseItem(text), poe2File, poe2KindOf)
    const pool = new ModPool('poe2', raw.kind ?? '', poe2File)
    return { item: matchMods(raw, pool), pool }
  }

  it('a Ruby lists the 13 basic emotions, weakest grade first, each with its Ruby mod', () => {
    const { item, pool } = ruby()
    expect(jewelOf(item.kind)).toEqual({ colour: 'Ruby', timeLost: false })
    const rows = emotionRows(emotions, item.kind, pool)
    expect(rows.length).toBe(13)
    expect(rows.map(r => r.grade)).toEqual([...Array(3).fill('Diluted'), ...Array(4).fill('Liquid'), ...Array(3).fill('Concentrated'), ...Array(3).fill('Potent')])
    const paranoia = rows.find(r => r.name === 'Liquid Paranoia')!
    expect(paranoia.adds.map(a => [a.gen, a.text])).toEqual([['prefix', '(8-12)% increased Attack Damage']])
    // Its family is the jewel's own Attack Damage mod: one per item.
    expect(paranoia.adds[0].family).toBe(pool.mods.find(m => m.text === '(8-12)% increased Attack Damage')!.family)
    const contempt = rows.find(r => r.name === 'Potent Liquid Contempt')!
    expect(contempt.adds.map(a => a.text)).toEqual(['+1 Suffix Modifier allowed', '+1 Prefix Modifier allowed'])
    // Time-Lost jewels list the Ancient ones only.
    expect(emotionRows(emotions, 'Time-Lost_Ruby', null).every(r => r.name.startsWith('Ancient '))).toBe(true)
  })

  it('Liquid Paranoia on the Ruby: a random mod goes, Attack Damage comes crafted, never two of it', () => {
    const { item, pool } = ruby()
    const hold = emotionHold(emotionRows(emotions, item.kind, pool).find(r => r.name === 'Liquid Paranoia')!)!
    const out = essenceOutcome(item, pool, hold, ACTION)
    expect(out.ok).toBe(true)
    // The Ruby already has Attack Damage: only removing it leaves room for Paranoia's.
    expect(out.removes.map(r => r.mod.lines[0])).toEqual(['11(8-12)% increased Attack Damage'])
    const r = pressEssence(simItemOf(item, 0, []), pool, hold, ACTION, [], seeded(1))!
    expect(r.item.mods.length).toBe(4)
    const added = r.item.mods.find(m => m.crafted)!
    expect(added.gen).toBe('prefix')
    expect(r.item.fractured).toBe(false)
    // The old Attack Damage went: one of it on the jewel.
    expect(r.item.mods.filter(m => /increased Attack Damage$/.test(m.lines[0]))).toEqual([added])
    const n = Number(/^(\d+)% increased Attack Damage$/.exec(added.lines[0])?.[1])
    expect(n).toBeGreaterThanOrEqual(8); expect(n).toBeLessThanOrEqual(12)
    expect(r.odds).toBe('Removed: 1 in 1')
  })

  it('Concentrated Liquid Fear: only the Critical Damage Bonus can go, to leave room for its own', () => {
    const { item, pool } = ruby()
    const hold = emotionHold(emotionRows(emotions, item.kind, pool).find(r => r.name === 'Concentrated Liquid Fear')!)!
    // The Ruby has Critical Damage Bonus already: only that one can make room for Fear's.
    const out = essenceOutcome(item, pool, hold, ACTION)
    expect(out.removes.map(r => r.mod.lines[0])).toEqual(['16(12-18)% increased Critical Damage Bonus'])
  })

  it('Potent Liquid Contempt: a fractured mod that gives a side one more slot', () => {
    const { item, pool } = ruby()
    const hold = emotionHold(emotionRows(emotions, item.kind, pool).find(r => r.name === 'Potent Liquid Contempt')!)!
    const sides = new Set<string>()
    for (let s = 1; s <= 20; s++) {
      const r = pressEssence(simItemOf(item, 0, []), pool, hold, ACTION, [], seeded(s))!
      const added = r.item.mods.find(m => m.crafted)!
      expect(added.fractured).toBe(true)
      // The jewel is a fractured item from then on, as after a Fracturing Orb.
      expect(item.fractured).toBe(false)
      expect(r.item.fractured).toBe(true)
      sides.add(added.lines[0])
      const room = limitsFor(r.item)
      expect(room.prefix + room.suffix).toBe(5)
      expect(r.odds).toMatch(/which of its two: not published/)
    }
    expect(sides.size).toBe(2)
  })

  it('a copied jewel with an emotion\'s mod can\'t get a second of it, on either side', () => {
    const text = fixture('poe2/RareRubyInstilled.txt')
    const raw = readCraftItem('poe2', text, parseItem(text), poe2File, poe2KindOf)
    const pool = new ModPool('poe2', raw.kind!, poe2File)
    const item = matchMods(raw, pool)
    const had = item.mods.find(m => m.crafted)!
    expect(had.lines).toEqual(['51(40-60)% increased Effect of Suffixes'])
    const hold = emotionHold(emotionRows(emotions, item.kind, pool).find(r => r.name === 'Potent Liquid Ferocity')!)!
    // Only taking that one off leaves room for Ferocity's.
    expect(essenceOutcome(item, pool, hold, ACTION).removes.map(r => r.mod)).toEqual([had])
  })

  it('two Delirium mods that share a name don\'t block a third: each keeps the game\'s own family', () => {
    const { item, pool } = ruby()
    const rows = emotionRows(emotions, item.kind, pool)
    const hold = (n: string) => emotionHold(rows.find(r => r.name === n)!)!
    // Melancholy's "of Delirium" and Ferocity's "Delirious" on the Ruby.
    let it = simItemOf(item, 0, [])
    for (const n of ['Potent Liquid Melancholy', 'Potent Liquid Ferocity']) {
      // A draw that keeps the earlier crafted mod.
      const was = it.mods.filter(m => m.crafted).length
      it = Array.from({ length: 40 }, (_, s) => pressEssence(it, pool, hold(n), ACTION, [], seeded(s + 1))!.item)
        .find(x => x.mods.filter(m => m.crafted).length === was + 1)!
    }
    expect(it.mods.filter(m => m.crafted).length).toBe(2)
    expect(essenceOutcome(it, pool, hold('Potent Liquid Contempt'), ACTION).ok).toBe(true)
    expect(hold('Potent Liquid Contempt').family).toBe('MaxPrefixMaxSuffix')
  })

  it('a Sapphire lists the same emotions with its own mods', () => {
    const { pool } = ruby()
    const ruby1 = emotionRows(emotions, 'Ruby', pool).find(r => r.name === 'Liquid Paranoia')!
    const sapphire = emotionRows(emotions, 'Sapphire', null).find(r => r.name === 'Liquid Paranoia')!
    expect(sapphire.adds[0].text).not.toBe(ruby1.adds[0].text)
  })

  it('a magic jewel can\'t take one', () => {
    const { item, pool } = ruby()
    const hold = emotionHold(emotionRows(emotions, item.kind, pool)[0])!
    expect(essenceOutcome({ ...item, rarity: 'magic', mods: item.mods.slice(0, 2) }, pool, hold, ACTION).why).toBe('Liquid Emotions take a Rare jewel.')
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })
  it('a PoE 1 item has no emotions', () => {
    const text = fixture('items/rare-body-armour-tiers.txt')
    const item = readCraftItem('poe1', text, parseItem(text), poe1File, poe1KindOf)
    expect(jewelOf(item.kind)).toBeNull()
    expect(emotionRows(emotions, item.kind, null)).toEqual([])
  })
})
