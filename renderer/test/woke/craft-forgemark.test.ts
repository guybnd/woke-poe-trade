// PoE 2's Forgemarks (Conquerors of Wraeclast): a metal, hide or gold marks the
// mod you click, a Bloodvial a suffix, and the Reforging Bench turns every mark
// into a fractured mod at once. poe2db's 1.0 texts; the Bloodforged suffixes
// from public/data/poe2/forgemarks.json. PoE 1 has none of it.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, template, itemLineWording, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, type KindOf } from '@/web/woke/craft/item'
import { POE1_ACTIONS, POE2_ACTIONS } from '@/web/woke/craft/actions'
import { press, reforge, simItemOf, markLabel, type ForgeData, type SimItem } from '@/web/woke/craft/sim'
import { outcomeOf } from '@/web/woke/craft/engine'

const DATA = join(__dirname, '../../public/data')
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const forge = JSON.parse(readFileSync(join(DATA, 'poe2/forgemarks.json'), 'utf8')) as ForgeData

function seeded (seed: number) {
  let s = (seed * 48271 + 11) % 2147483647 || 1
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646 }
}
const act = (id: string) => POE2_ACTIONS.find(a => a.id === id)!
let poe2KindOf: KindOf

function load (name: string) {
  const text = fixture(name)
  const raw = readCraftItem('poe2', text, parseItem(text), poe2File, poe2KindOf)
  const pool = new ModPool('poe2', raw.kind ?? '', poe2File)
  return { item: simItemOf(matchMods(raw, pool), 0, []), pool }
}
const has = (item: SimItem, text: string) => item.mods.find(m => m.lines.some(l => l.includes(text)))!
function mark (item: SimItem, pool: ModPool, id: string, on: string, seed = 1) {
  return press(item, pool, act(id), [], seeded(seed), { game: 'poe2', target: has(item, on) })
}

describe('PoE 2 Forgemarks', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('a ring takes the golds and the jewellery vials; the Crimson Silver only up to item level 35', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    expect(item.itemLevel).toBe(81)
    for (const id of ['forge-gold', 'forge-gold:greater', 'forge-gold:perfect', 'blood-rithva']) expect(outcomeOf(item, pool, act(id)).ok, id).toBe(true)
    expect(outcomeOf(item, pool, act('upgrade-gold')).why).toMatch(/level 35 or lower/)
    for (const id of ['forge-iron', 'forge-hide', 'blood-sevira', 'blood-komaki']) expect(outcomeOf(item, pool, act(id)).ok, id).toBe(false)
  })

  it('a Forgemark takes the clicked mod\'s place; the bench turns it into a fractured mod of the same side', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    const marked = mark(item, pool, 'forge-gold', 'maximum Life')!
    expect(marked.item.mods).toHaveLength(5)
    const m = marked.item.mods.find(x => x.mark)!
    expect(m.gen).toBe('prefix')
    expect(m.lines).toEqual([])
    expect(markLabel(m)).toBe('Forgemark')
    expect(marked.item.mods.some(x => x.lines.some(l => l.includes('maximum Life')))).toBe(false)
    for (let s = 1; s < 20; s++) {
      const r = reforge(marked.item, pool, forge, seeded(s))!
      expect(r.item.fractured).toBe(true)
      const got = r.item.mods.filter(x => x.fractured)
      expect(got).toHaveLength(1)
      expect(got[0].gen).toBe('prefix')
      expect(got[0].mark).toBeUndefined()
      // The mana prefix's family stays unique on the item.
      expect(got[0].mod?.family).not.toBe(has(item, 'maximum Mana').mod?.family)
    }
  })

  it('a Perfect Forgemark reveals only level 50+ mods; a Greater 35+', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    for (const [id, min] of [['forge-gold:perfect', 50], ['forge-gold:greater', 35]] as const) {
      const marked = mark(item, pool, id, 'Cold Resistance')!
      expect(markLabel(marked.item.mods.find(x => x.mark)!)).toBe(id.endsWith('perfect') ? 'Perfect Forgemark' : 'Greater Forgemark')
      for (let s = 1; s < 25; s++) {
        const got = reforge(marked.item, pool, forge, seeded(s))!.item.mods.find(x => x.fractured)!
        expect(got.gen).toBe('suffix')
        expect(got.mod!.level).toBeGreaterThanOrEqual(min)
      }
    }
  })

  it('held, a Forgemark lists what the bench can turn it into, not the mods it replaces', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    const o = outcomeOf(item, pool, act('forge-gold:perfect'))
    expect(o.ok).toBe(true)
    expect(o.removes).toEqual([])
    for (const side of ['prefix', 'suffix'] as const) {
      const lines = o.adds[side]
      expect(lines.length, side).toBeGreaterThan(0)
      // Perfect: level 50+ only, and each side's chances add up to one mark there.
      for (const l of lines) for (const t of l.tiers) expect(t.mod.level).toBeGreaterThanOrEqual(50)
      expect(lines.reduce((n, l) => n + (l.chance ?? 0), 0)).toBeCloseTo(1, 5)
    }
    // An Upgrading mark rolls nothing new.
    const low: SimItem = { ...item, itemLevel: 30 }
    expect(outcomeOf(low, pool, act('upgrade-gold')).adds.prefix).toEqual([])
  })

  it('several marks reveal at once; after that the item is fractured and takes no more marks', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    const one = mark(item, pool, 'forge-gold', 'maximum Life')!.item
    const two = mark(one, pool, 'forge-gold', 'Fire Resistance')!.item
    expect(two.mods.filter(x => x.mark)).toHaveLength(2)
    const r = reforge(two, pool, forge, seeded(3))!
    expect(r.item.mods.filter(x => x.fractured)).toHaveLength(2)
    expect(r.note).toMatch(/^Reforged 2 marks/)
    expect(outcomeOf(r.item, pool, act('forge-gold')).why).toMatch(/fractured/)
  })

  it('a fractured item takes no Forgemark (poe2db)', () => {
    const { item, pool } = load('poe2/FracturedFireResBody.txt')
    expect(outcomeOf(item, pool, act('forge-hide')).why).toMatch(/fractured/)
  })

  it('a Bloodvial marks only a suffix, once, and the bench gives one of its vial\'s Bloodforged suffixes', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    expect(mark(item, pool, 'blood-rithva', 'maximum Life')).toBeNull()
    const marked = mark(item, pool, 'blood-rithva', 'Fire Resistance')!
    expect(markLabel(marked.item.mods.find(x => x.mark)!)).toBe('Bloodmark (Rithva)')
    expect(outcomeOf(marked.item, pool, act('blood-rithva')).why).toMatch(/one per item/)
    const own = forge.blood.Rings.filter(r => r.vials.includes('Rithva')).map(r => template(r.text))
    expect(own.length).toBeGreaterThan(3)
    for (let s = 1; s < 15; s++) {
      const got = reforge(marked.item, pool, forge, seeded(s))!.item.mods.find(x => x.fractured)!
      expect(got.gen).toBe('suffix')
      expect(got.name).toBe('of Blood')
      expect(own).toContain(itemLineWording(got.lines[0]))
    }
  })

  it('an Upgrading Forgemark keeps its mod and the bench raises it one tier, fractured', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    const low: SimItem = { ...item, itemLevel: 30 }
    const life = has(low, 'maximum Life')
    const tier = life.mod!.tier
    expect(tier).toBeGreaterThan(1)
    const marked = mark(low, pool, 'upgrade-gold', 'maximum Life')!
    const m = marked.item.mods.find(x => x.mark)!
    expect(m.lines).toEqual(life.lines)
    expect(markLabel(m)).toBe('Upgrading Forgemark')
    const got = reforge(marked.item, pool, forge, seeded(2))!.item.mods.find(x => x.fractured)!
    expect(got.mod?.family).toBe(life.mod?.family)
    expect(got.mod?.tier).toBe(tier - 1)
    // Already the best tier (the data's tier 1): stays, fractured.
    const mana = has(low, 'maximum Mana')
    const best = pool.mods.find(x => x.family === mana.mod!.family && x.tier === 1)!
    const atTop: SimItem = { ...low, mods: low.mods.map(x => x === mana ? { ...x, mod: best } : x) }
    const top = mark(atTop, pool, 'upgrade-gold', 'maximum Mana')!
    const kept = reforge(top.item, pool, forge, seeded(2))!
    expect(kept.item.mods.find(x => x.fractured)!.lines).toEqual(mana.lines)
    expect(kept.note).toMatch(/already its best tier/)
  })

  it('a bow takes the irons and the Bloodvial of Komaki; the bench gives a bow Bloodforged suffix', () => {
    const { item, pool } = load('poe2/HunterPrefixBow.txt')
    expect(outcomeOf(item, pool, act('forge-iron')).ok).toBe(true)
    expect(outcomeOf(item, pool, act('forge-gold')).ok).toBe(false)
    const marked = mark(item, pool, 'blood-komaki', 'Attack Speed')!
    const got = reforge(marked.item, pool, forge, seeded(4))!.item.mods.find(x => x.fractured)!
    expect(forge.blood.Bows.filter(r => r.vials.includes('Komaki')).map(r => template(r.text))).toContain(itemLineWording(got.lines[0]))
  })

  it('PoE 1 has no Forgemarks', () => {
    expect(POE1_ACTIONS.some(a => a.op === 'forgemark')).toBe(false)
    expect(POE2_ACTIONS.filter(a => a.op === 'forgemark')).toHaveLength(17)
  })
})
