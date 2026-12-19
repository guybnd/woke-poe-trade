// Craft's mod rows say why a mod can't roll (Guy, 19 Dec, pick A): a full
// side keeps each row's odds as if room opened (faded, no lock), a mod group
// on the item is a link, a too-low item level its level, a too-high orb grade
// the grade. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, type CraftItem } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { POE1_ACTIONS, POE2_ACTIONS } from '@/web/woke/craft/actions'
import { outcomeOf } from '@/web/woke/craft/engine'
import { modRows } from '@/web/woke/craft/rows'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function read (game: 'poe1' | 'poe2', rel: string) {
  const text = fixture(rel)
  const file = game === 'poe2' ? poe2File : poe1File
  const raw = readCraftItem(game, text, parseItem(text), file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: matchMods(raw, pool), pool }
}
const sideOf = (item: CraftItem, side: 'prefix' | 'suffix') => item.mods.filter(m => m.gen === side).length

function checkFull (item: CraftItem, pool: ModPool, side: 'prefix' | 'suffix') {
  const rows = modRows(item, pool, side, null, null)
  const full = rows.filter(r => r.lock === 'full')
  expect(full.length).toBeGreaterThan(3)
  // Each keeps a share of the pool as if one were removed; they add up to at most the whole side.
  expect(full.every(r => (r.open ?? 0) > 0 || r.unknown)).toBe(true)
  expect(full.filter(r => (r.open ?? 0) > 0).length).toBeGreaterThan(3)
  expect(full.reduce((n, r) => n + (r.open ?? 0), 0)).toBeLessThanOrEqual(1 + 1e-9)
  expect(full.every(r => /full/.test(r.badge) && r.chance == null)).toBe(true)
  // Every row that can't roll says why.
  expect(rows.filter(r => r.state === 'blocked').every(r => r.lock)).toBe(true)
  return rows
}

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a body armour with full prefixes: faded odds there, links for a shared group', () => {
    const { item, pool } = read('poe1', 'items/rare-body-armour-tiers.txt')
    // Fill the prefixes to three with what the item can roll, if it has room.
    let it = item
    while (sideOf(it, 'prefix') < 3) {
      const add = modRows(it, pool, 'prefix', null, null).find(r => r.state === 'can')!
      it = { ...it, mods: [...it.mods, { ...it.mods.find(m => m.gen === 'prefix')!, mod: add.tiers[0].mod }] }
    }
    const rows = checkFull(it, pool, 'prefix')
    expect(rows.filter(r => r.lock === 'group').every(r => /Shares a group/.test(r.why ?? ''))).toBe(true)
  })

  it('a low item level: the rows that need more say the level', () => {
    const { item, pool } = read('poe1', 'items/rare-body-armour-tiers.txt')
    const low = { ...item, itemLevel: 2, mods: item.mods.filter(m => m.gen !== 'prefix') }
    const rows = modRows(low, pool, 'prefix', null, null)
    const level = rows.filter(r => r.lock === 'level')
    expect(level.length).toBeGreaterThan(0)
    expect(level.every(r => r.needLevel! > 2 && r.why === `Needs item level ${r.needLevel} (this one is 2)`)).toBe(true)
  })

  it('a Chaos Orb held: no faded odds (its own chances show)', () => {
    const { item, pool } = read('poe1', 'items/rare-body-armour-tiers.txt')
    const chaos = POE1_ACTIONS.find(a => a.id === 'chaos')!
    const out = outcomeOf(item, pool, chaos)
    const rows = modRows(item, pool, 'prefix', out, chaos)
    expect(rows.every(r => r.open == null)).toBe(true)
  })
})

describe('PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('a ring with full suffixes: faded odds, no lock', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt')
    expect(sideOf(item, 'suffix')).toBe(3)
    checkFull(item, pool, 'suffix')
  })

  it('a Perfect Exalted Orb held: the rows below its grade say so', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt')
    const perfect = POE2_ACTIONS.find(a => a.id === 'exalt:perfect')
    if (!perfect) return
    const roomy = { ...item, mods: item.mods.filter(m => m.gen !== 'prefix') }
    const out = outcomeOf(roomy, pool, perfect)
    const rows = modRows(roomy, pool, 'prefix', out, perfect)
    expect(rows.some(r => r.lock === 'grade')).toBe(true)
  })
})
