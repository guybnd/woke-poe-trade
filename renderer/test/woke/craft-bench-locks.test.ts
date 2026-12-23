// PoE 1's bench mods "Prefixes / Suffixes Cannot Be Changed" and "Cannot roll
// Attack / Caster Modifiers" in Craft: each currency keeps, blocks or refuses as
// poewiki's Metamod table says (3.30). The items are real copies with the bench
// mod put on in the game's own 3.30 wording. PoE 2 has none of these mods and
// must not change.
import { beforeAll, describe, expect, it } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, itemLineWording, template, type CraftMod, type CraftModFile } from '@/web/woke/craft/pool'
import { matchMods, poe1KindOf, readCraftItem, type KindOf } from '@/web/woke/craft/item'
import { POE1_ACTIONS, POE2_ACTIONS, essenceActionFor } from '@/web/woke/craft/actions'
import { essenceOutcome, outcomeOf, type Outcome } from '@/web/woke/craft/engine'
import { press, pressEssence, simItemOf, type SimItem } from '@/web/woke/craft/sim'
import { rollRows } from '@/web/woke/craft/divine'
import { modRows } from '@/web/woke/craft/rows'
import { blockedBy, metamodsOf } from '@/web/woke/craft/metamods'

const J = (p: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', p), 'utf8'))
const f1 = J('craft-mods.json') as CraftModFile
const f2 = J('poe2/mod-tiers.json') as CraftModFile

function seeded (seed: number) {
  let a = seed
  return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296 }
}

// The bench mods as a 3.30 copy shows them: a lock sits on the other side.
const LOCK_SUFFIXES = '{ Master Crafted Prefix Modifier "Suffixed" (Rank: 1) }\nSuffix Modifiers cannot be changed (crafted)'
const LOCK_PREFIXES = '{ Master Crafted Suffix Modifier "of Prefixes" (Rank: 1) }\nPrefix Modifiers cannot be changed (crafted)'
const NO_ATTACK = '{ Master Crafted Suffix Modifier "of Spellcraft" (Rank: 1) }\nCannot roll Attack Modifiers (crafted)'
const NO_CASTER = '{ Master Crafted Suffix Modifier "of Weaponcraft" (Rank: 1) }\nCannot roll Caster Modifiers (crafted)'
const LOCK_ONE = '{ Master Crafted Suffix Modifier "of Prefixes" (Rank: 1) }\n1 Prefix Modifier cannot be changed (crafted)'
const LOCK_TWO = '{ Master Crafted Prefix Modifier "Suffixed" (Rank: 1) }\n2 Suffix Modifiers cannot be changed (crafted)'
const MULTI = '{ Master Crafted Suffix Modifier "of Crafting" (Rank: 1) }\nCan have up to 3 Crafted Modifiers (crafted)'

let kindOf: KindOf = poe1KindOf
function read (game: 'poe1' | 'poe2', text: string) {
  const parsed = parseItem(text)
  const file = game === 'poe2' ? f2 : f1
  const raw = readCraftItem(game, text, parsed, file, kindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: simItemOf(matchMods(raw, pool), parsed.runeSockets ?? 0, parsed.runeMods ?? []), pool }
}
const act = (id: string) => POE1_ACTIONS.find(a => a.id === id)!
const names = (i: SimItem, gen?: 'prefix' | 'suffix') => i.mods.filter(m => !gen || m.gen === gen).map(m => m.name)
const addable = (o: Outcome): CraftMod[] => [...o.adds.prefix, ...o.adds.suffix].flatMap(l => l.tiers.map(t => t.mod))
const runs = (n: number, f: (rnd: () => number) => void) => { for (let s = 1; s <= n; s++) f(seeded(s)) }
const use = (r: ReturnType<typeof read>, id: string, rnd: () => number) => press(r.item, r.pool, act(id), [], rnd, { game: 'poe1' })

describe('PoE 1', () => {
  // Woe Loop: maximum Life, Physical Damage to Attacks; three suffixes.
  const RING = () => fixture('items/rare-ring.txt').trimEnd()
  // Kraken Edge: two attack prefixes, attack speed and fire resistance.
  const SWORD = () => fixture('items/rare-sword-local-phys.txt').trimEnd()
  const withMods = (text: string, ...mods: string[]) => read('poe1', [text, ...mods].join('\n'))
  /** The ring without its Life prefix or its last suffix, for room. */
  const without = (text: string, name: RegExp) => text.replace(new RegExp(`\\{[^\\n]*"${name.source}"[^\\n]*\\}\\n[^\\n]*\\n?`), '').trimEnd()

  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en'); kindOf = poe1KindOf })

  it('reads both wordings, and not the implicit, the multi-craft mod or a numbered lock', () => {
    const of = (...lines: string[]) => metamodsOf('poe1', [{ gen: 'prefix', name: '', lines, tags: [], fractured: false, crafted: true, desecrated: false, unrevealed: false }])
    expect(of('Prefixes Cannot Be Changed', 'Suffixes Cannot Be Changed').keeps).toEqual(['prefix', 'suffix'])
    expect(of('Prefix Modifiers cannot be changed').keeps).toEqual(['prefix'])
    expect(of('Cannot Roll Attack Modifiers', 'Cannot roll Caster Modifiers').blocks).toEqual(['attack', 'caster'])
    expect(of('Implicit Modifiers Cannot Be Changed', 'Can have up to 3 Crafted Modifiers', '1 Prefix Modifier cannot be changed', '2 Suffix Modifiers cannot be changed')).toEqual({ keeps: [], blocks: [] })
  })

  it('the data tags attack and caster mods as the copy does', () => {
    const sword = withMods(SWORD())
    // The copy's own tags ("— Damage, Physical, Attack") against the data's, on every matched mod.
    let seen = 0
    for (const r of [sword, withMods(RING()), withMods(fixture('items/rare-sword-ele-chaos.txt').trimEnd()), withMods(fixture('items/rare-body-armour-es.txt').trimEnd())]) {
      for (const m of r.item.mods) {
        // Some fixtures carry a mod under another mod's name: only true matches count.
        if (!m.mod || template(m.mod.text) !== m.lines.map(itemLineWording).join('\n')) continue
        seen++
        expect(!!m.mod.attack, `${m.name}: ${m.tags}`).toBe(m.tags.includes('Attack'))
        expect(!!m.mod.caster, `${m.name}: ${m.tags}`).toBe(m.tags.includes('Caster'))
      }
    }
    expect(seen).toBeGreaterThan(12)
    const wands = new ModPool('poe1', 'Wands', f1).mods
    expect(wands.filter(m => m.caster).length).toBeGreaterThan(20)
    expect(wands.filter(m => m.attack).length).toBeGreaterThan(20)
  })

  it('Chaos Orb keeps the suffixes, rolls the prefixes and takes the lock off', () => {
    const r = withMods(RING(), LOCK_SUFFIXES)
    const o = outcomeOf(r.item, r.pool, act('chaos'))
    expect(o.ok).toBe(true)
    expect(o.says).toEqual(['keeps suffixes'])
    expect(o.adds.suffix).toEqual([])
    expect(o.adds.prefix.length).toBeGreaterThan(3)
    const before = r.item.mods.filter(m => m.gen === 'suffix')
    runs(200, rnd => {
      const got = use(r, 'chaos', rnd)!.item
      expect(got.mods.filter(m => m.gen === 'suffix')).toEqual(before)
      expect(names(got)).not.toContain('Suffixed')
      expect(got.mods.length).toBeGreaterThanOrEqual(4)
      expect(got.mods.length).toBeLessThanOrEqual(6)
    })
    expect(use(r, 'chaos', seeded(3))!.note).toMatch(/kept the suffixes$/)
  })

  it('Chaos Orb with the prefixes locked can still fill an open prefix', () => {
    const r = withMods(without(RING(), /of Tzteosh/), LOCK_PREFIXES)
    const o = outcomeOf(r.item, r.pool, act('chaos'))
    expect(o.adds.prefix.length).toBeGreaterThan(0)
    let filled = 0
    runs(200, rnd => {
      const got = use(r, 'chaos', rnd)!.item
      expect(names(got, 'prefix').slice(0, 2)).toEqual(['Rotund', 'Resplendent'])
      expect(names(got)).not.toContain('of Prefixes')
      if (names(got, 'prefix').length === 3) filled++
    })
    expect(filled).toBeGreaterThan(0)
    expect(filled).toBeLessThan(200)
  })

  it('Orb of Alteration keeps the locked side of a Magic item', () => {
    const r = withMods(RING(), LOCK_SUFFIXES)
    const magic = { ...r, item: { ...r.item, rarity: 'magic' as const, mods: r.item.mods.filter(m => ['Suffixed', 'of Tzteosh'].includes(m.name)) } }
    expect(magic.item.mods).toHaveLength(2)
    runs(50, rnd => {
      const got = use(magic, 'alt', rnd)!.item
      expect(names(got, 'suffix')).toEqual(['of Tzteosh'])
      expect(names(got)).not.toContain('Suffixed')
    })
  })

  it('Orb of Scouring leaves the locked side; the rarity follows what is left', () => {
    const r = withMods(RING(), LOCK_SUFFIXES)
    const o = outcomeOf(r.item, r.pool, act('scour'))
    expect(o.removes.map(x => x.mod.name).sort()).toEqual(['Resplendent', 'Rotund', 'Suffixed'])
    const three = use(r, 'scour', seeded(1))!.item
    expect([names(three), three.rarity]).toEqual([['of the Rainbow', 'of the Volcano', 'of Tzteosh'], 'rare'])
    const one = { ...r, item: { ...r.item, mods: r.item.mods.filter(m => m.gen === 'prefix' || m.name === 'of Tzteosh') } }
    expect(use(one, 'scour', seeded(1))!.item.rarity).toBe('magic')
    const none = withMods(RING())
    expect([use(none, 'scour', seeded(1))!.item.mods, use(none, 'scour', seeded(1))!.item.rarity]).toEqual([[], 'normal'])
    // A fractured mod is left the same way.
    const frac = read('poe1', fixture('items/rare-ring-fractured.txt'))
    const left = use(frac, 'scour', seeded(1))!.item
    expect([names(left), left.rarity]).toEqual([['Resplendent'], 'magic'])
  })

  it('both sides locked: nothing comes off, so Scouring and Annulment refuse', () => {
    const r = withMods(without(RING(), /of Tzteosh/), LOCK_SUFFIXES, LOCK_PREFIXES)
    expect(metamodsOf('poe1', r.item.mods).keeps.sort()).toEqual(['prefix', 'suffix'])
    for (const id of ['scour', 'annul']) expect(outcomeOf(r.item, r.pool, act(id)).why).toBe('No modifier it can remove.')
  })

  it('Orb of Annulment takes only from the open side, the lock included', () => {
    const r = withMods(RING(), LOCK_SUFFIXES)
    const o = outcomeOf(r.item, r.pool, act('annul'))
    expect(o.removes.map(x => [x.mod.name, x.chance])).toEqual([['Rotund', 1 / 3], ['Resplendent', 1 / 3], ['Suffixed', 1 / 3]])
    const gone: Record<string, number> = {}
    runs(3000, rnd => { const left = names(use(r, 'annul', rnd)!.item); for (const n of names(r.item)) if (!left.includes(n)) gone[n] = (gone[n] ?? 0) + 1 })
    expect(Object.keys(gone).sort()).toEqual(['Resplendent', 'Rotund', 'Suffixed'])
    for (const n of Object.values(gone)) expect(n / 3000).toBeCloseTo(1 / 3, 1)
  })

  it('Orb of Annulment takes no notice of "Cannot roll Attack Modifiers" (3.30)', () => {
    const r = withMods(SWORD(), NO_ATTACK)
    const o = outcomeOf(r.item, r.pool, act('annul'))
    expect(o.removes).toHaveLength(5)
    expect(o.notes.join(' ')).toMatch(/doesn't protect attack modifiers/)
  })

  it('Divine Orb leaves the locked side\'s numbers, on the item and in the Rolls list', () => {
    const r = withMods(RING(), LOCK_SUFFIXES)
    let moved = 0
    runs(40, rnd => {
      const got = use(r, 'divine', rnd)!.item
      expect(got.mods.filter(m => m.gen === 'suffix')).toEqual(r.item.mods.filter(m => m.gen === 'suffix'))
      if (got.mods[0].lines[0] !== r.item.mods[0].lines[0]) moved++
    })
    expect(moved).toBeGreaterThan(20)
    expect(new Set(rollRows(r.item).map(x => x.gen))).toEqual(new Set(['prefix']))
  })

  for (const [type, line, base] of [['attack', NO_ATTACK, 'sword'], ['caster', NO_CASTER, 'ring']] as const) {
    it(`Exalted Orb never adds ${type} modifiers when the item can't roll them, and the odds follow`, () => {
      const r = base === 'sword' ? withMods(SWORD(), line) : withMods(without(RING(), /of Tzteosh/), line)
      const plain = base === 'sword' ? withMods(SWORD(), MULTI) : withMods(without(RING(), /of Tzteosh/), MULTI)
      const o = outcomeOf(r.item, r.pool, act('exalt'))
      expect(o.says).toEqual([`no ${type} modifiers`])
      const before = outcomeOf(plain.item, plain.pool, act('exalt'))
      expect(before.says).toEqual([])
      const cut = addable(before).filter(m => m[type])
      // Every blocked mod is gone, nothing else is, and the rest share the whole chance by weight.
      if (base === 'sword') expect(cut.length).toBeGreaterThan(0)
      expect(addable(o).map(m => m.text).sort()).toEqual(addable(before).filter(m => !m[type]).map(m => m.text).sort())
      const tiers = [...o.adds.prefix, ...o.adds.suffix].flatMap(l => l.tiers)
      const total = tiers.reduce((n, t) => n + t.mod.weight, 0)
      for (const t of tiers) expect(t.chance).toBeCloseTo(t.mod.weight / total, 10)
      // Pressed 4000 times: the commonest line comes up as often as its odds say.
      const top = [...o.adds.prefix, ...o.adds.suffix].sort((a, b) => b.chance! - a.chance!)[0]
      let hits = 0
      runs(4000, rnd => {
        const got = use(r, 'exalt', rnd)!.item.mods.at(-1)!
        expect(got.mod![type]).toBeUndefined()
        if (top.tiers.some(t => t.mod === got.mod)) hits++
      })
      expect(Math.abs(hits / 4000 - top.chance!)).toBeLessThan(0.03)
    })
  }

  it('Augmentation and Regal respect it too', () => {
    const r = withMods(SWORD(), NO_ATTACK)
    const magic = { ...r.item, rarity: 'magic' as const, mods: r.item.mods.filter(m => m.name === 'of Spellcraft') }
    for (const id of ['aug', 'regal']) {
      const o = outcomeOf(magic, r.pool, act(id))
      expect(o.ok, id).toBe(true)
      expect(addable(o).some(m => m.attack), id).toBe(false)
      runs(100, rnd => expect(press(magic, r.pool, act(id), [], rnd, { game: 'poe1' })!.item.mods.at(-1)!.mod!.attack).toBeUndefined())
    }
  })

  it('Chaos Orb: the block goes with the suffixes unless they are locked', () => {
    const loose = withMods(SWORD(), NO_ATTACK)
    const o = outcomeOf(loose.item, loose.pool, act('chaos'))
    expect(o.says).toEqual(['can roll attack modifiers'])
    expect(addable(o).some(m => m.attack)).toBe(true)
    let attack = 0
    runs(100, rnd => { if (use(loose, 'chaos', rnd)!.item.mods.some(m => m.mod?.attack)) attack++ })
    expect(attack).toBeGreaterThan(50)

    const held = withMods(without(SWORD(), /of Celebration/), NO_ATTACK, LOCK_SUFFIXES)
    const k = outcomeOf(held.item, held.pool, act('chaos'))
    expect(k.says).toEqual(['keeps suffixes', 'no attack modifiers'])
    expect(addable(k).length).toBeGreaterThan(0)
    expect(addable(k).some(m => m.attack)).toBe(false)
    runs(200, rnd => {
      const got = use(held, 'chaos', rnd)!.item
      expect(got.mods.some(m => m.mod?.attack)).toBe(false)
      expect(names(got, 'suffix')).toEqual(expect.arrayContaining(['of the Magma', 'of Spellcraft']))
    })
  })

  it('essences refuse the item, but not one with only the multi-craft mod', () => {
    for (const [mod, says] of [[LOCK_SUFFIXES, 'Suffix Modifiers cannot be changed'], [LOCK_PREFIXES, 'Prefix Modifiers cannot be changed'], [NO_ATTACK, 'Cannot roll Attack Modifiers'], [NO_CASTER, 'Cannot roll Caster Modifiers'], [LOCK_ONE, '1 Prefix Modifier cannot be changed'], [LOCK_TWO, '2 Suffix Modifiers cannot be changed'], [MULTI, null]] as const) {
      const r = withMods(without(RING(), /of Tzteosh/), mod)
      const e = r.pool.essences.find(x => x.essence === 'Deafening Essence of Greed')!
      const o = essenceOutcome(r.item, r.pool, e, essenceActionFor(e, 'poe1'))
      expect(o.ok).toBe(says === null)
      if (says) {
        expect(o.why).toBe(`Can't be used on an item with "${says}".`)
        expect(pressEssence(r.item, r.pool, e, essenceActionFor(e, 'poe1'), [], seeded(1))).toBeNull()
      }
    }
  })

  it('Vaal Orb: rerolled as a rare, the locked side stays', () => {
    const r = withMods(RING(), LOCK_SUFFIXES)
    expect(outcomeOf(r.item, r.pool, act('vaal')).says).toEqual(['keeps suffixes if rerolled'])
    let rerolled = 0
    runs(200, rnd => {
      const got = use(r, 'vaal', rnd)!
      if (!/rerolled as a rare/.test(got.note)) return
      rerolled++
      expect(names(got.item, 'suffix')).toEqual(names(r.item, 'suffix'))
      expect(names(got.item)).not.toContain('Suffixed')
    })
    expect(rerolled).toBeGreaterThan(20)
  })

  it('the lists say why a blocked mod can\'t roll, also on a full side', () => {
    const r = withMods(SWORD(), NO_ATTACK)
    for (const side of ['prefix', 'suffix'] as const) {
      const rows = modRows(r.item, r.pool, side, null, null)
      const blocked = rows.filter(x => x.why === "The item can't roll attack modifiers")
      expect(blocked.length, side).toBeGreaterThan(0)
      expect(blocked.every(x => x.state === 'blocked' && x.chance == null && x.tiers.every(t => blockedBy(t.mod, ['attack'])))).toBe(true)
      // Nothing with an attack tag is offered.
      expect(rows.filter(x => x.state === 'can').every(x => x.tiers.every(t => !t.mod.attack))).toBe(true)
    }
  })

  it('without a bench lock nothing is said or kept', () => {
    const r = withMods(without(RING(), /of Tzteosh/), MULTI)
    for (const a of POE1_ACTIONS) expect(outcomeOf(r.item, r.pool, a).says, a.name).toEqual([])
    expect(outcomeOf(r.item, r.pool, act('annul')).removes).toHaveLength(5)
  })
})

describe('PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    kindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('no currency reads the PoE 1 bench mods: the same item with them behaves the same', () => {
    let pressed = 0
    for (const rel of ['poe2/RareItem.txt', 'poe2/RareRingResLife.txt', 'poe2/MagicRingLifeCast.txt', 'poe2/RareFlail.txt', 'poe2/FracturedCraftedDagger.txt']) {
      const { item, pool } = read('poe2', fixture(rel))
      expect(pool.mods.some(m => m.attack || m.caster)).toBe(false)
      // The same mods, one of them also carrying the PoE 1 lines.
      const extra = ['Prefixes Cannot Be Changed', 'Suffixes Cannot Be Changed', 'Cannot roll Attack Modifiers', 'Cannot roll Caster Modifiers']
      const marked: SimItem = { ...item, mods: item.mods.map((m, i) => i ? m : { ...m, lines: [...m.lines, ...extra] }) }
      const bare = (s: string) => extra.reduce((t, l) => t.split(` / ${l}`).join('').split(`,"${l}"`).join(''), s)
      for (const a of POE2_ACTIONS) {
        const o = outcomeOf(marked, pool, a)
        expect(o.says, a.name).toEqual([])
        expect(bare(JSON.stringify(o)), a.name).toBe(JSON.stringify(outcomeOf(item, pool, a)))
        for (let s = 1; s <= 5; s++) {
          const got = press(marked, pool, a, [], seeded(s), { game: 'poe2' })
          if (got && a.op !== 'values') pressed++
          if (a.op !== 'values') expect(bare(JSON.stringify(got)), a.name).toBe(JSON.stringify(press(item, pool, a, [], seeded(s), { game: 'poe2' })))
        }
      }
    }
    expect(pressed).toBeGreaterThan(50)
  })
})
