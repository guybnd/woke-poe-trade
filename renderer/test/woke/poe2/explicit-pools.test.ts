// "Add a mod" puts explicit lines outside the item's mod pool last, under "Not
// usually on this item" (Guy, 2026-12-22): never hidden, uniques and PoE 1
// keep the plain order. Pools from data/poe2/explicit-pools.json (game mods by
// mod id and stat hash). Real items: ArmourHighValueRareItem (rare Soldier
// Cuirass), RareGoldenTarge, RareBuckler, SvalinnTowerShield (unique).
import fs from 'node:fs'
import path from 'node:path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { ItemCategory } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { buildAddIndex, isUnusual, searchAddIndex, type AddEntry } from '@/web/woke/price-insight/add-mod-search'
import { explicitPool, type ExplicitPoolsFile } from '@/web/woke/price-insight/explicit-pools'

const FILE = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/explicit-pools.json'), 'utf8')) as ExplicitPoolsFile
// "+# to maximum Mana" rolls on body armour (the text match had it wrong);
// "Adds # to # Fire Damage" (a weapon's local line) never does.
const MANA = 1050105434
const SPIRIT = 1416406066

describe('PoE 2: Add a mod orders explicit lines by the item\'s pool', () => {
  let index: AddEntry[]
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    index = buildAddIndex(Data.STATS_ITERATOR(''))
  })
  afterAll(async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a rare body armour\'s pool has maximum Mana and Spirit, a weapon\'s local fire damage not', () => {
    const pool = explicitPool(FILE, parseItem(fixture('poe2/ArmourHighValueRareItem.txt')))!
    expect(pool.has(MANA)).toBe(true)
    expect(pool.has(SPIRIT)).toBe(true)
    const fire = index.find(e => e.ref === 'Adds # to # Fire Damage' && e.ids.explicit)!
    expect(isUnusual(fire, 'explicit', pool)).toBe(true)
    expect(isUnusual(fire, 'pseudo', pool)).toBe(false)
  })

  it('nothing is hidden: the same lines, the pool\'s first, the rest marked unusual after them', () => {
    const pool = explicitPool(FILE, parseItem(fixture('poe2/ArmourHighValueRareItem.txt')))
    const plain = searchAddIndex(index, 'fire', 'explicit', 200)
    const ordered = searchAddIndex(index, 'fire', 'explicit', 200, [], undefined, pool)
    expect(ordered.map(h => h.entry.ref).sort()).toEqual(plain.map(h => h.entry.ref).sort())
    const first = ordered.findIndex(h => h.unusual)
    expect(first).toBeGreaterThan(0)
    expect(ordered.slice(first).every(h => h.unusual)).toBe(true)
    expect(ordered.slice(0, first).some(h => h.entry.ref === '#% to Fire Resistance')).toBe(true)
    expect(ordered.find(h => h.entry.ref === 'Adds # to # Fire Damage')?.unusual).toBe(true)
  })

  it('a long usual list keeps a few unusual rows at the end of the 12', () => {
    const pool = explicitPool(FILE, ItemCategory.Helmet)
    const hits = searchAddIndex(index, 'increased', 'explicit', 12, [], undefined, pool)
    expect(hits).toHaveLength(12)
    expect(hits.filter(h => h.unusual)).toHaveLength(3)
    expect(hits.slice(-3).every(h => h.unusual)).toBe(true)
  })

  it('with every kind, a mod\'s pseudo row stays in place and only its explicit row moves', () => {
    const pool = explicitPool(FILE, parseItem(fixture('poe2/ArmourHighValueRareItem.txt')))
    const hits = searchAddIndex(index, 'maximum mana', 'all', 50, [], undefined, pool)
    expect(hits.find(h => h.entry.ref === '# to maximum Mana' && h.kind === 'explicit')?.unusual).toBeUndefined()
    expect(hits.filter(h => h.unusual).every(h => h.kind === 'explicit' || h.kind === 'fractured')).toBe(true)
  })

  it('a shield\'s kind picks its pool; a unique, a charm or no category keeps the plain order', () => {
    const targe = explicitPool(FILE, parseItem(fixture('poe2/RareGoldenTarge.txt')))!
    expect(targe).toEqual(new Set(FILE.kinds.Shields_str_dex.ids))
    expect(explicitPool(FILE, parseItem(fixture('poe2/RareBuckler.txt')))!.size).toBeGreaterThan(20)
    expect(explicitPool(FILE, parseItem(fixture('poe2/SvalinnTowerShield.txt')))).toBeUndefined()
    expect(explicitPool(FILE, ItemCategory.Charm)).toBeUndefined()
    expect(explicitPool(FILE, undefined)).toBeUndefined()
    // No base to read: every body armour kind, so nothing is ordered down wrongly.
    expect(explicitPool(FILE, ItemCategory.BodyArmour)!.size).toBeGreaterThanOrEqual(explicitPool(FILE, parseItem(fixture('poe2/ArmourHighValueRareItem.txt')))!.size)
  })

  // Live trade (2026-12-22): Grasping Mail listings carry ring mods (Adds
  // Physical Damage to Attacks, Mana Regeneration, minion Life) from its
  // "Can roll Ring Modifiers" implicit. A pool we can't name keeps the plain order.
  it('a base that can roll ring modifiers adds the ring pool', () => {
    const item = parseItem(fixture('poe2/RareGraspingMail.txt'))
    const pool = explicitPool(FILE, item)!
    for (const h of [3032590688, 789117908, 770672621, 1379411836]) expect(pool.has(h), String(h)).toBe(true)
    for (const id of FILE.kinds.Body_Armours_str_dex_int.ids) expect(pool.has(id)).toBe(true)
    expect(explicitPool(FILE, { ...item, rawText: item.rawText.replace('Ring Modifiers', 'Soul Modifiers') })).toBeUndefined()
    // A warping rune's pool line keeps the base's own pool.
    const rune = parseItem(fixture('poe2/ArmourHighValueRareItem.txt'))
    expect(explicitPool(FILE, { ...rune, rawText: `${rune.rawText}\n--------\nCan roll Soul modifiers (rune)` })).toEqual(explicitPool(FILE, rune))
  })
})

describe('PoE 1: Add a mod keeps its order', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })
  it('without a pool no line is marked unusual', () => {
    const index = buildAddIndex(Data.STATS_ITERATOR(''))
    const hits = searchAddIndex(index, 'fire damage', 'all', 50)
    expect(hits.length).toBeGreaterThan(10)
    expect(hits.some(h => h.unusual)).toBe(false)
  })
})
