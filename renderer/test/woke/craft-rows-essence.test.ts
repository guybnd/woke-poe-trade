// Craft bug (Guy, 16 Dec): on a PoE 2 magic item with a prefix and a suffix,
// picking an essence showed "Prefixes full / Suffixes full" on every mod: the
// lists read the item's slots as Magic, but the essence makes it Rare first.
// Regal Orb the same. PoE 1's essences take no magic item: unchanged there.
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
import { POE1_ACTIONS, POE2_ACTIONS, type CraftAction } from '@/web/woke/craft/actions'
import { simItemOf, type SimItem } from '@/web/woke/craft/sim'
import { essenceOutcome, outcomeOf } from '@/web/woke/craft/engine'
import { modRows } from '@/web/woke/craft/rows'
import type { EssenceMod } from '@/web/woke/craft/pool'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function read (game: 'poe1' | 'poe2', file: CraftModFile, rel: string) {
  const text = fixture(rel)
  const parsed = parseItem(text)
  const raw = readCraftItem(game, text, parsed, file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: simItemOf(matchMods(raw, pool), parsed.runeSockets ?? 0, parsed.runeMods ?? []), pool }
}
const essenceAction = (e: EssenceMod, game: 'poe1' | 'poe2'): CraftAction => ({ id: 'essence', name: e.essence, game, group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: '' })
const full = (rows: ReturnType<typeof modRows>) => rows.filter(r => /full/.test(r.badge))

describe('PoE 2: an essence or Regal Orb on a magic item', () => {
  let item: SimItem
  let pool: ModPool
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER)
    const r = read('poe2', poe2File, 'poe2/RareRingResLife.txt')
    pool = r.pool
    // Magic: one prefix, one suffix.
    const pre = r.item.mods.find(m => m.gen === 'prefix')!
    const suf = r.item.mods.find(m => m.gen === 'suffix')!
    item = { ...r.item, rarity: 'magic', mods: [pre, suf] }
  })

  it('an essence: the lists read Rare slots, so mods can roll and none says full', () => {
    const e = pool.essences.find(x => x.gen === 'prefix' && essenceOutcome(item, pool, x, essenceAction(x, 'poe2')).ok)!
    expect(e, 'a ring essence that adds a prefix').toBeTruthy()
    const o = essenceOutcome(item, pool, e, essenceAction(e, 'poe2'))
    expect(o.ok, o.why).toBe(true)
    for (const side of ['prefix', 'suffix'] as const) {
      const rows = modRows(item, pool, side, o, essenceAction(e, 'poe2'))
      expect(full(rows).map(r => r.text), side).toEqual([])
      expect(rows.some(r => r.state === 'can'), side).toBe(true)
    }
  })

  it('a Regal Orb: none says full either', () => {
    const regal = POE2_ACTIONS.find(a => a.id === 'regal')!
    const o = outcomeOf(item, pool, regal)
    expect(o.ok).toBe(true)
    expect(full(modRows(item, pool, 'prefix', o, regal))).toEqual([])
  })

  it('no currency picked: a magic item with 1 + 1 is full, as before', () => {
    expect(full(modRows(item, pool, 'prefix', null, null)).length).toBeGreaterThan(0)
  })
})

describe('PoE 1: unchanged', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en'); useGameReader(null) })

  it('a magic item with an Augmentation picked is still full on its taken side', () => {
    const { item, pool } = read('poe1', poe1File, 'items/magic-ring.txt')
    expect(item.rarity).toBe('magic')
    const aug = POE1_ACTIONS.find(a => a.id === 'aug')!
    const o = outcomeOf(item, pool, aug)
    const taken = item.mods[0].gen
    const rows = modRows(item, pool, taken, o.ok ? o : null, aug)
    expect(full(rows).length).toBeGreaterThan(0)
  })
})
