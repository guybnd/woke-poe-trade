// Craft's lists (Guy, 20 Dec, picks B / C / A): radius jewel mods lead with a
// Notable / Small tag, the Delirium list groups by side, and every list drops
// the columns that say nothing (one tier on every row, no odds). Both games.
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
import { modRows, listLayout, layoutCols, type ModRow } from '@/web/woke/craft/rows'
import { radiusSplit } from '@/web/woke/craft/radius'
import { emotionRows, emotionSides, type EmotionFile } from '@/web/woke/craft/poe2/emotions'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const emotions = JSON.parse(readFileSync(join(DATA, 'poe2/emotions.json'), 'utf8')) as EmotionFile

function load (game: 'poe1' | 'poe2', rel: string) {
  const text = fixture(rel)
  const file = game === 'poe1' ? poe1File : poe2File
  const raw = readCraftItem(game, text, parseItem(text), file, game === 'poe1' ? poe1KindOf : poe2KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  const item = matchMods(raw, pool)
  const rows = (side: 'prefix' | 'suffix'): ModRow[] => modRows(item, pool, side, null, null)
  return { item, pool, rows }
}

describe('radiusSplit', () => {
  it('turns the repeated lead into Notable or Small, and leaves other lines alone', () => {
    expect(radiusSplit('Notable Passive Skills in Radius also grant (16-24)% increased Energy Shield from Equipped Focus'))
      .toEqual({ kind: 'Notable', lead: 'Notable Passive Skills in Radius also grant', rest: '(16-24)% increased Energy Shield from Equipped Focus' })
    expect(radiusSplit('Small Passive Skills in Radius also grant (1-2)% increased Cold Damage').kind).toBe('Small')
    // Not a grant: the suffix that boosts Small passives keeps its words.
    expect(radiusSplit('(16-24)% increased Effect of Small Passive Skills in Radius')).toEqual({ kind: null, lead: '', rest: '(16-24)% increased Effect of Small Passive Skills in Radius' })
    expect(radiusSplit('+(5-33) to Strength').kind).toBeNull()
  })
})

describe('PoE 2', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER) })

  it('a Time-Lost Sapphire: no caret, no tier, no odds column; most mods get a radius tag', () => {
    const { rows } = load('poe2', 'poe2/RareTimeLostSapphire.txt')
    for (const side of ['prefix', 'suffix'] as const) {
      const r = rows(side)
      expect(r.length).toBeGreaterThan(10)
      expect(listLayout(r)).toMatchObject({ caret: false, tier: false, odds: false })
      expect(layoutCols(listLayout(r))).toBe('minmax(0, 1fr) auto')
    }
    const pre = rows('prefix')
    const tagged = pre.filter(r => radiusSplit(r.text).kind)
    expect(tagged.length / pre.length).toBeGreaterThan(0.8)
    expect(pre.find(r => r.state === 'on' && /Shapeshifted/.test(r.text))).toBeTruthy()
  })

  it('a normal Ruby: every row T1 and odds unknown, so both columns go', () => {
    const { rows } = load('poe2', 'poe2/RareRubyJewel.txt')
    expect(listLayout(rows('prefix'))).toMatchObject({ caret: false, tier: false, odds: false })
    expect(rows('prefix').every(r => !radiusSplit(r.text).kind)).toBe(true)
  })

  it('a ring keeps its tiers (T1-T8) and its odds, the tier column as wide as its widest label', () => {
    const { rows } = load('poe2', 'poe2/RareRingResLife.txt')
    const l = listLayout(rows('suffix'))
    expect(l.caret).toBe(true)
    expect(l.tier).toBe(true)
    expect(l.odds).toBe(true)
    // "T1–T8" in small text (0.85 of the row's ch), the item's own "T2" in its chip, or an essence's icon: no wider than that (Guy, 20 Dec: no gap before the mod).
    expect(l.tierW).toBe('max(calc(4.25ch + 2px), calc(1.7ch + 14px), 20px)')
    expect(layoutCols(l)).toBe(`1em ${l.tierW} minmax(0, 1fr) minmax(2.6rem, auto)`)
  })

  it('Delirium on a Time-Lost Sapphire: Prefixes, then Suffixes, each weakest first', () => {
    const { pool, item } = load('poe2', 'poe2/RareTimeLostSapphire.txt')
    const g = emotionSides(emotionRows(emotions, item.kind, pool))
    expect(g.map(x => x.side)).toEqual(['prefix', 'suffix'])
    const names = (side: string) => g.find(x => x.side === side)!.rows.map(x => x.row.name)
    expect(names('prefix').slice(0, 3)).toEqual(['Ancient Diluted Liquid Ire', 'Ancient Diluted Liquid Guilt', 'Ancient Diluted Liquid Greed'])
    expect(names('suffix')).toContain('Ancient Liquid Paranoia')
    // Each row carries only its side's mods; one that adds to either side shows in both.
    for (const x of g) for (const r of x.rows) expect(r.adds.every(a => a.gen === x.side)).toBe(true)
    const contempt = 'Ancient Potent Liquid Contempt'
    expect(names('prefix')).toContain(contempt)
    expect(names('suffix')).toContain(contempt)
  })

  it('Delirium on a Ruby: the same groups, nothing lost', () => {
    const { pool, item } = load('poe2', 'poe2/RareRubyJewel.txt')
    const rows = emotionRows(emotions, item.kind, pool)
    const g = emotionSides(rows)
    const seen = new Set(g.flatMap(x => x.rows.map(r => r.row.name)))
    expect(seen.size).toBe(rows.length)
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a Cobalt Jewel: every row T1 so the tier column goes, but its real odds stay', () => {
    const { rows } = load('poe1', 'items/rare-jewel-cobalt.txt')
    expect(listLayout(rows('prefix'))).toMatchObject({ caret: false, tier: false, odds: true })
    expect(rows('prefix').every(r => !radiusSplit(r.text).kind)).toBe(true)
  })

  it('a body armour with tiers keeps caret, tier and odds', () => {
    const { rows } = load('poe1', 'items/rare-body-armour-tiers.txt')
    expect(listLayout(rows('prefix'))).toMatchObject({ caret: true, tier: true, odds: true })
  })
})
