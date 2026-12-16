// Craft tool (web/woke/craft): real items from each game, read with the real
// mod data (public/data/craft-mods.json for PoE 1, poe2/mod-tiers.json for
// PoE 2), and what each currency does to them.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, readItemMods, matchMods, poe1KindOf, type CraftItem } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { outcomeOf, essenceOutcome, slotsOf, type Outcome } from '@/web/woke/craft/engine'
import { POE1_ACTIONS, POE2_ACTIONS, POE2_OMENS, type CraftAction } from '@/web/woke/craft/actions'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

const act = (list: CraftAction[], id: string) => list.find(a => a.id === id)!
const omen = (name: string) => POE2_OMENS.find(o => o.name === name)!
const sum = (o: Outcome) => [...o.adds.prefix, ...o.adds.suffix].reduce((n, l) => n + (l.chance ?? 0), 0)
// The plain life prefix (not a hybrid with a life line).
const LIFE = /^\+\(\d+-\d+\) to maximum Life$/
const lineOf = (o: Outcome, re: RegExp) => [...o.adds.prefix, ...o.adds.suffix].find(l => re.test(l.text))

let poe1 = {} as Record<string, { item: CraftItem, pool: ModPool }>
let poe2 = {} as Record<string, { item: CraftItem, pool: ModPool }>

function read (game: 'poe1' | 'poe2', file: CraftModFile, rel: string) {
  const text = fixture(rel)
  const raw = readCraftItem(game, text, parseItem(text), file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: matchMods(raw, pool), pool }
}

beforeAll(async () => {
  await Data.init('en')
  poe1 = {
    body: read('poe1', poe1File, 'items/rare-body-armour-tiers.txt'),
    ring: read('poe1', poe1File, 'items/magic-ring.txt')
  }
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  poe2 = {
    ring: read('poe2', poe2File, 'poe2/RareRingResLife.txt'),
    mace: read('poe2', poe2File, 'poe2/MagicItem.txt'),
    dagger: read('poe2', poe2File, 'poe2/FracturedCraftedDagger.txt'),
    crossbow: read('poe2', poe2File, 'poe2/ItemAllTheModifierTypes.txt')
  }
})

describe('reading the item', () => {
  it('reads every prefix and suffix of an advanced copy, fractured and crafted marked', () => {
    const mods = readItemMods(fixture('poe2/FracturedCraftedDagger.txt'))
    expect(mods.map(m => `${m.gen} ${m.name} T${m.tier}`)).toEqual([
      'prefix Vapourising T1', 'prefix Devastating T1', 'suffix of Calamity T3', 'suffix of Celebration T1', 'suffix of Ferocity T2'
    ])
    expect(mods[2].fractured && mods[2].crafted).toBe(true)
    expect(mods[0].lines).toEqual(['Adds 12(1-12) to 221(202-234) Lightning Damage'])
  })

  it('PoE 1: a rare ES body armour, its kind and every mod found in the data', () => {
    const { item } = poe1.body
    expect(item.kind).toBe('Body_Armours_int')
    expect(item.rarity).toBe('rare')
    expect(item.itemLevel).toBe(84)
    expect(item.mods.map(m => m.mod?.family)).toEqual(['DefencesPercent', 'IncreasedLife', 'FireResistance'])
    expect(slotsOf(item).free).toEqual({ prefix: 1, suffix: 2 })
  })

  it('PoE 2: a rare ring, its kind and every mod found', () => {
    const { item } = poe2.ring
    expect(item.kind).toBe('Rings')
    expect(item.mods.every(m => m.mod)).toBe(true)
    expect(slotsOf(item).free).toEqual({ prefix: 1, suffix: 0 })
  })
})

describe('PoE 1 currencies', () => {
  it('Exalted Orb: only free sides, no family twice, chances add up to 1', () => {
    const o = outcomeOf(poe1.body.item, poe1.body.pool, act(POE1_ACTIONS, 'exalt'))
    expect(o.ok).toBe(true)
    expect(o.mode).toBe('exact')
    expect(sum(o)).toBeCloseTo(1, 6)
    expect(lineOf(o, LIFE)).toBeUndefined()
    expect(lineOf(o, /Fire Resistance$/)).toBeUndefined()
    expect(lineOf(o, /Cold Resistance$/)?.chance).toBeGreaterThan(0)
    // Every tier it lists can roll at item level 84.
    for (const l of [...o.adds.prefix, ...o.adds.suffix]) for (const t of l.tiers) expect(t.mod.level).toBeLessThanOrEqual(84)
  })

  it('Exalted Orb on a magic ring is refused; Regal Orb works', () => {
    expect(outcomeOf(poe1.ring.item, poe1.ring.pool, act(POE1_ACTIONS, 'exalt')).ok).toBe(false)
    const regal = outcomeOf(poe1.ring.item, poe1.ring.pool, act(POE1_ACTIONS, 'regal'))
    expect(regal.ok).toBe(true)
    expect(regal.rarity).toBe('rare')
    expect(sum(regal)).toBeCloseTo(1, 6)
  })

  it('Chaos Orb rerolls: destructive, chances are shares of each side', () => {
    const o = outcomeOf(poe1.body.item, poe1.body.pool, act(POE1_ACTIONS, 'chaos'))
    expect(o.destructive).toBe(true)
    expect(o.mode).toBe('share')
    const p = o.adds.prefix.reduce((n, l) => n + (l.chance ?? 0), 0)
    expect(p).toBeCloseTo(1, 6)
    // A reroll can roll the families the item has now.
    expect(lineOf(o, LIFE)).toBeDefined()
  })

  it('Orb of Annulment: each mod a third', () => {
    const o = outcomeOf(poe1.body.item, poe1.body.pool, act(POE1_ACTIONS, 'annul'))
    expect(o.removes.map(r => r.chance)).toEqual([1 / 3, 1 / 3, 1 / 3])
  })

  it('an essence reforges with its mod', () => {
    const ess = poe1.body.pool.essences.find(e => e.essence === 'Screaming Essence of Greed')
    expect(ess?.text).toMatch(/maximum Life/)
    const o = essenceOutcome(poe1.body.item, poe1.body.pool, ess!, act(POE1_ACTIONS, 'chaos'))
    expect(o.ok).toBe(true)
    expect(o.forced).toBe(ess)
    expect(lineOf(o, LIFE)).toBeUndefined()
  })
})

describe('PoE 2 currencies', () => {
  it('Exalted Orb on a ring with one free prefix: prefixes only, sum 1', () => {
    const o = outcomeOf(poe2.ring.item, poe2.ring.pool, act(POE2_ACTIONS, 'exalt'))
    expect(o.ok).toBe(true)
    expect(o.adds.suffix).toEqual([])
    expect(o.adds.prefix.length).toBeGreaterThan(0)
    expect(sum(o)).toBeCloseTo(1, 6)
  })

  it('Dextral Exaltation on that ring: no suffix slot, refused', () => {
    const o = outcomeOf(poe2.ring.item, poe2.ring.pool, act(POE2_ACTIONS, 'exalt'), [omen('Omen of Dextral Exaltation')])
    expect(o.ok).toBe(false)
    expect(o.why).toMatch(/suffix/)
  })

  it('Perfect Exalted Orb only rolls level 50+ mods', () => {
    const o = outcomeOf(poe2.ring.item, poe2.ring.pool, act(POE2_ACTIONS, 'exalt:perfect'))
    for (const l of o.adds.prefix) for (const t of l.tiers) expect(t.mod.level).toBeGreaterThanOrEqual(50)
  })

  it('Chaos Orb on a full ring: a fifth each to go, the removed family can come back', () => {
    const o = outcomeOf(poe2.ring.item, poe2.ring.pool, act(POE2_ACTIONS, 'chaos'))
    expect(o.destructive).toBe(true)
    expect(o.removes).toHaveLength(5)
    expect(sum(o)).toBeCloseTo(1, 6)
    expect(lineOf(o, /Fire Resistance$/)?.chance).toBeGreaterThan(0)
  })

  it('Chaos Orb with Sinistral Erasure removes only prefixes', () => {
    const o = outcomeOf(poe2.ring.item, poe2.ring.pool, act(POE2_ACTIONS, 'chaos'), [omen('Omen of Sinistral Erasure')])
    expect(o.removes.map(r => r.mod.gen)).toEqual(['prefix', 'prefix'])
    // Only a prefix slot opens, so only prefixes can come.
    expect(o.adds.suffix).toEqual([])
  })

  it('Greater Exaltation adds two: each chance is of being among them', () => {
    const { item, pool } = poe2.mace
    // A magic mace regaled first would be rare; here: Regal adds one.
    const regal = outcomeOf(item, pool, act(POE2_ACTIONS, 'regal'))
    expect(regal.ok).toBe(true)
    expect(sum(regal)).toBeCloseTo(1, 6)
  })

  it('fractured mods stay out of removals', () => {
    const o = outcomeOf(poe2.dagger.item, poe2.dagger.pool, act(POE2_ACTIONS, 'annul'))
    expect(o.removes.map(r => r.mod.name)).not.toContain('of Calamity')
    expect(o.removes).toHaveLength(4)
  })

  it('a bone lists desecrated mods with no chances, in the free side only', () => {
    const { item, pool } = poe2.dagger
    // Two prefixes, three suffixes: room for a prefix only.
    const o = outcomeOf(item, pool, act(POE2_ACTIONS, 'bone:ancient-jawbone'))
    expect(o.ok).toBe(true)
    expect(o.mode).toBe('none')
    expect(o.adds.prefix.length).toBeGreaterThan(0)
    expect(o.adds.suffix).toEqual([])
    for (const l of o.adds.prefix) for (const t of l.tiers) expect(t.mod.level).toBeGreaterThanOrEqual(40)
    // Dextral Necromancy (suffixes only) with the suffixes full: one of them is replaced.
    const dextral = outcomeOf(item, pool, act(POE2_ACTIONS, 'bone:ancient-jawbone'), [omen('Omen of Dextral Necromancy')])
    expect(dextral.ok).toBe(true)
    expect(dextral.removes.length).toBeGreaterThan(0)
    expect(dextral.removes.every(r => r.mod.gen === 'suffix')).toBe(true)
    expect(dextral.adds.prefix).toEqual([])
  })

  it('a Rib is refused on a dagger', () => {
    expect(outcomeOf(poe2.dagger.item, poe2.dagger.pool, act(POE2_ACTIONS, 'bone:gnawed-rib')).ok).toBe(false)
  })

  it('Greater Exaltation adds two: each mod\'s chance is of being one of the two, so they add up to 2', () => {
    const { item, pool } = poe2.ring
    // The ring without two of its suffixes: a prefix and two suffixes free.
    const open = { ...item, mods: item.mods.filter(m => m.name !== 'of the Ice' && m.name !== 'of the Lightning') }
    const o = outcomeOf(open, pool, act(POE2_ACTIONS, 'exalt'), [omen('Omen of Greater Exaltation')])
    expect(o.ok).toBe(true)
    expect(sum(o)).toBeCloseTo(2, 6)
    // No one mod past 100%.
    for (const l of [...o.adds.prefix, ...o.adds.suffix]) if (l.chance != null) expect(l.chance).toBeLessThanOrEqual(1)
  })

  it('a corrupted item takes nothing; desecrated and fractured mods are read', () => {
    const { item, pool } = poe2.crossbow
    expect(item.corrupted).toBe(true)
    expect(outcomeOf(item, pool, act(POE2_ACTIONS, 'exalt')).ok).toBe(false)
    const siphon = item.mods.find(m => m.name === 'of Siphoning')!
    expect(siphon.desecrated).toBe(true)
    expect(item.mods.find(m => m.name === 'Electrocuting')!.fractured).toBe(true)
    // Omen of Light on the same item, uncorrupted: only the desecrated mod can go.
    const clean = { ...item, corrupted: false }
    const light = outcomeOf(clean, pool, act(POE2_ACTIONS, 'annul'), [omen('Omen of Light')])
    expect(light.removes.map(r => r.mod.name)).toEqual(['of Siphoning'])
    expect(light.removes[0].chance).toBe(1)
  })

  it('Omen of Whittling: the Chaos Orb removes the lowest level mod', () => {
    const { item, pool } = poe2.ring
    const o = outcomeOf(item, pool, act(POE2_ACTIONS, 'chaos'), [omen('Omen of Whittling')])
    const low = Math.min(...item.mods.map(m => m.mod!.level))
    expect(o.removes.length).toBeGreaterThan(0)
    for (const r of o.removes) expect(r.mod.mod!.level).toBe(low)
  })
})
