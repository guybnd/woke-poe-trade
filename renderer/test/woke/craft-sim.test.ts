// The Craft tool's simulator, full mod lists, weapon block and PoE 2 runes
// (web/woke/craft): real items from each game with the real mod data.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, gameClassOf } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { POE1_ACTIONS, POE2_ACTIONS, POE2_OMENS, type CraftAction } from '@/web/woke/craft/actions'
import { press, pressEssence, freeOf, revealPool, wellChoices, isNormalChoice, drawReveal, reveal, socket, simItemOf, lordOf, rollText, corruptOutcomes, transformLine, type SimItem } from '@/web/woke/craft/sim'
import { modRows, boneRows, rangeText, essencesForRow } from '@/web/woke/craft/rows'
import { weaponBaseOf, weaponWith, cleanLine } from '@/web/woke/craft/weapon'
import { runesFor } from '@/web/woke/craft/poe2/runes'
import { outcomeOf, essenceOutcome } from '@/web/woke/craft/engine'
import { defenceBaseOf, defenceWith } from '@/web/woke/craft/defence'
import { rollRows, rollPlace, divineOutcome, lineTotals } from '@/web/woke/craft/divine'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const corruption = JSON.parse(readFileSync(join(DATA, 'poe2/corruption.json'), 'utf8')) as { enchants: Array<{ text: string, on: Record<string, string | null> }> }

// A fixed random source, so a failure repeats.
function seeded (seed: number) {
  let a = seed
  return () => {
    a |= 0; a = a + 0x6D2B79F5 | 0
    let t = Math.imul(a ^ a >>> 15, 1 | a)
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t
    return ((t ^ t >>> 14) >>> 0) / 4294967296
  }
}
const act = (list: CraftAction[], id: string) => list.find(a => a.id === id)!
const omen = (name: string) => POE2_OMENS.find(o => o.name === name)!

interface Read { item: SimItem, pool: ModPool, text: string }
let p1: Record<string, Read> = {}
let p2: Record<string, Read> = {}

function read (game: 'poe1' | 'poe2', file: CraftModFile, rel: string): Read {
  const text = fixture(rel)
  const parsed = parseItem(text)
  const raw = readCraftItem(game, text, parsed, file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: simItemOf(matchMods(raw, pool), parsed.runeSockets ?? 0, parsed.runeMods ?? []), pool, text }
}

beforeAll(async () => {
  await Data.init('en')
  p1 = {
    body: read('poe1', poe1File, 'items/rare-body-armour-tiers.txt'),
    sword: read('poe1', poe1File, 'items/rare-sword-local-phys.txt'),
    ring: read('poe1', poe1File, 'items/magic-ring.txt')
  }
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  p2 = {
    ring: read('poe2', poe2File, 'poe2/RareRingResLife.txt'),
    bow: read('poe2', poe2File, 'poe2/BowThreeAugments.txt'),
    xbow: read('poe2', poe2File, 'poe2/HighDamageRareItem.txt'),
    flail: read('poe2', poe2File, 'poe2/RareFlail.txt')
  }
})

const lines = (i: SimItem) => i.mods.flatMap(m => m.lines.map(cleanLine))

describe('the weapon block', () => {
  it('PoE 2: worked back from the copy, it gives the copy\'s own numbers again', () => {
    const { item, text } = p2.bow
    const w = weaponBaseOf(text, [...lines(item), ...item.runeLines])!
    const s = weaponWith(w, [...lines(item), ...item.runeLines])!
    expect(s.damage.physical![0]).toBeCloseTo(288, -1)
    expect(s.damage.physical![1]).toBeCloseTo(534, -1)
    expect(s.damage.fire).toEqual([47, 92])
    // The base rate is held to 2 decimals, as the game does: within 0.01.
    expect(Math.abs(s.aps - 1.27)).toBeLessThanOrEqual(0.011)
    expect(s.crit).toBeCloseTo(8.45, 1)
    // Without its 151% increased Physical Damage, the physical hit drops.
    const less = weaponWith(w, [...lines(item).filter(l => !/^151% increased Physical/.test(l)), ...item.runeLines])!
    expect(less.damage.physical![1]).toBeLessThan(300)
    expect(less.dps).toBeLessThan(s.dps)
  })

  it('PoE 1: the same, with Critical Strike wording', () => {
    const { item, text } = p1.sword
    const w = weaponBaseOf(text, lines(item))!
    const s = weaponWith(w, lines(item))!
    expect(s.damage.physical![0]).toBeCloseTo(200, -1)
    expect(s.damage.physical![1]).toBeCloseTo(400, -1)
    expect(s.aps).toBeCloseTo(1.89, 2)
    expect(s.crit).toBeCloseTo(5, 1)
  })

  it('is null for gear that isn\'t a weapon', () => {
    expect(weaponBaseOf(p2.ring.text, [])).toBeNull()
    expect(weaponBaseOf(p1.body.text, [])).toBeNull()
  })
})

describe('rolling numbers', () => {
  it('every range becomes a number inside it, decimals kept', () => {
    const r = seeded(1)
    for (let i = 0; i < 50; i++) {
      const [a, b] = rollText('Adds (16-24) to (28-42) Physical Damage', r).match(/\d+/g)!.map(Number)
      expect(a).toBeGreaterThanOrEqual(16); expect(a).toBeLessThanOrEqual(24)
      expect(b).toBeGreaterThanOrEqual(28); expect(b).toBeLessThanOrEqual(42)
      const d = Number(/[\d.]+/.exec(rollText('Leeches (9-9.9)% of Physical Damage as Life', r))![0])
      expect(d).toBeGreaterThanOrEqual(9); expect(d).toBeLessThanOrEqual(9.9)
    }
  })

  it('the widest range over tiers, for a line\'s row', () => {
    const tiers = [{ text: '+(85-99) to maximum Life' }, { text: '+(70-84) to maximum Life' }] as Parameters<typeof rangeText>[0]
    expect(rangeText(tiers)).toBe('+(70-99) to maximum Life')
  })
})

describe('pressing a currency', () => {
  it('PoE 2 Exalted Orb on a rare ring with one free prefix: adds that prefix, every time', () => {
    const { item, pool } = p2.ring
    expect(freeOf(item)).toEqual({ prefix: 1, suffix: 0 })
    for (let s = 1; s <= 20; s++) {
      const r = press(item, pool, act(POE2_ACTIONS, 'exalt'), [], seeded(s), { game: 'poe2' })!
      expect(r.item.mods).toHaveLength(item.mods.length + 1)
      expect(r.item.mods[r.item.mods.length - 1].gen).toBe('prefix')
      expect(r.note).toMatch(/^Added /)
      expect(freeOf(r.item)).toEqual({ prefix: 0, suffix: 0 })
      // And now there's no room: it can't be used again.
      expect(press(r.item, pool, act(POE2_ACTIONS, 'exalt'), [], seeded(s), { game: 'poe2' })).toBeNull()
    }
  })

  it('PoE 2 Perfect Exalted Orb only adds modifiers of level 50 or more', () => {
    const { item, pool } = p2.ring
    for (let s = 1; s <= 20; s++) {
      const r = press(item, pool, act(POE2_ACTIONS, 'exalt:perfect'), [], seeded(s), { game: 'poe2' })!
      expect(r.item.mods[r.item.mods.length - 1].mod!.level).toBeGreaterThanOrEqual(50)
    }
  })

  it('PoE 2 Chaos Orb swaps one: same count, one different; Annulment takes one off', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, act(POE2_ACTIONS, 'chaos'), [], seeded(3), { game: 'poe2' })!
    expect(r.item.mods).toHaveLength(item.mods.length)
    expect(r.note).toMatch(/^Removed .+, added /)
    const a = press(item, pool, act(POE2_ACTIONS, 'annul'), [], seeded(4), { game: 'poe2' })!
    expect(a.item.mods).toHaveLength(item.mods.length - 1)
  })

  it('Divine Orb rerolls numbers inside each tier; the mods stay', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, act(POE2_ACTIONS, 'divine'), [], seeded(5), { game: 'poe2' })!
    expect(r.item.mods.map(m => m.mod)).toEqual(item.mods.map(m => m.mod))
  })

  it('a corrupted item takes nothing; the Vaal Orb corrupts with one of the real outcomes', () => {
    const { item, pool } = p2.ring
    const enchants = corruption.enchants.filter(e => gameClassOf('Rings') in e.on).map(e => e.text)
    expect(enchants.length).toBeGreaterThan(5)
    const seen = new Set<string>()
    for (let s = 1; s <= 40; s++) {
      const r = press(item, pool, act(POE2_ACTIONS, 'vaal'), [], seeded(s), { game: 'poe2', corruptions: enchants })!
      expect(r.item.corrupted).toBe(true)
      seen.add(r.note.split(':')[0] + (r.item.enchant ? ' enchant' : ''))
      expect(press(r.item, pool, act(POE2_ACTIONS, 'exalt'), [], seeded(s), { game: 'poe2' })).toBeNull()
    }
    expect([...seen].some(n => n.includes('enchant'))).toBe(true)
    expect(corruptOutcomes('poe2', enchants).map(o => o.id)).toEqual(['none', 'enchant', 'reroll', 'socket'])
  })

  it('PoE 1 Exalted Orb and Chaos Orb on a rare body armour', () => {
    const { item, pool } = p1.body
    const e = press(item, pool, act(POE1_ACTIONS, 'exalt'), [], seeded(6), { game: 'poe1' })!
    expect(e.item.mods).toHaveLength(item.mods.length + 1)
    for (let s = 1; s <= 10; s++) {
      const c = press(item, pool, act(POE1_ACTIONS, 'chaos'), [], seeded(s), { game: 'poe1' })!
      expect(c.item.mods.length).toBeGreaterThanOrEqual(4)
      expect(c.item.mods.length).toBeLessThanOrEqual(6)
      const f = freeOf(c.item)
      expect(f.prefix).toBeGreaterThanOrEqual(0); expect(f.suffix).toBeGreaterThanOrEqual(0)
    }
  })

  it('PoE 1 Regal Orb turns a magic ring rare with one more mod', () => {
    const { item, pool } = p1.ring
    expect(item.rarity).toBe('magic')
    const r = press(item, pool, act(POE1_ACTIONS, 'regal'), [], seeded(7), { game: 'poe1' })!
    expect(r.item.rarity).toBe('rare')
    expect(r.item.mods).toHaveLength(item.mods.length + 1)
  })

  it('PoE 1 essence reforges as rare with its mod', () => {
    const { item, pool } = p1.body
    const greed = pool.essences.find(e => e.essence === 'Screaming Essence of Greed')!
    const r = pressEssence(item, pool, greed, { id: 'essence', name: greed.essence, game: 'poe1', group: 'other', takes: ['normal', 'rare'], op: 'essence', text: '' }, [], seeded(8))!
    expect(r.item.mods.some(m => /maximum Life/.test(m.lines.join()))).toBe(true)
    expect(r.item.mods.length).toBeGreaterThanOrEqual(4)
  })
})

describe('PoE 2 bones and the Well of Souls', () => {
  const bone = () => POE2_ACTIONS.find(a => a.id === 'bone:preserved-collarbone')!

  it('a bone adds an unrevealed prefix; the Well shows three from the real pool and keeps the pick', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, bone(), [], seeded(9), { game: 'poe2' })!
    const veiled = r.item.mods.find(m => m.unrevealed)!
    expect(veiled.gen).toBe('prefix')
    const can = revealPool(r.item, pool, veiled)
    expect(can.length).toBeGreaterThan(3)
    expect(can.every(d => d.gen === 'prefix')).toBe(true)
    const three = drawReveal(can, seeded(10))
    expect(new Set(three).size).toBe(3)
    const done = reveal(r.item, veiled, three[1], seeded(11))
    expect(done.mods.some(m => m.unrevealed)).toBe(false)
    expect(done.mods.find(m => m.mod === three[1])!.desecrated).toBe(true)
  })

  it('Omen of the Blackblooded: only Kurgal\'s at the Well', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, bone(), [omen('Omen of the Blackblooded')], seeded(12), { game: 'poe2' })!
    const veiled = r.item.mods.find(m => m.unrevealed)!
    expect(veiled.veil?.lord).toBe('Kurgal')
    const can = revealPool(r.item, pool, veiled)
    expect(can.length).toBeGreaterThan(0)
    expect(can.every(d => lordOf(d) === 'Kurgal')).toBe(true)
  })

  it('the Bones list: every desecrated mod by lord, with its chance to be among the three', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, bone(), [], seeded(13), { game: 'poe2' })!
    const rows = boneRows(r.item, pool, 'prefix')
    const can = rows.filter(x => x.chance != null)
    expect(can.length).toBeGreaterThan(0)
    expect(can[0].chance).toBeCloseTo(Math.min(1, 3 / can.length))
    expect(rows.every(x => x.badge)).toBe(true)
  })

  it('the Well also offers the item\'s own mods of that side, one choice per mod line', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, bone(), [], seeded(9), { game: 'poe2' })!
    const veiled = r.item.mods.find(m => m.unrevealed)!
    const can = revealPool(r.item, pool, veiled)
    // The game's Well shows normal mods too, not only the Abyss and lord ones.
    expect(can.some(m => pool.mods.includes(m))).toBe(true)
    expect(can.some(m => pool.desecrated.includes(m))).toBe(true)
    const choices = wellChoices(r.item, pool, veiled)
    const normal = choices.filter(c => isNormalChoice(pool, c))
    expect(normal.length).toBeGreaterThan(0)
    for (const c of normal) {
      expect(c.every(m => m.gen === veiled.gen && m.level <= r.item.itemLevel)).toBe(true)
      // One line: every tier of it shares the family and the wording.
      expect(new Set(c.map(m => m.family)).size).toBe(1)
    }
    // Nothing already on the item (its mod group) is offered again.
    const taken = new Set(r.item.mods.filter(m => m.mod).map(m => m.mod!.family))
    expect(normal.every(c => !taken.has(c[0].family))).toBe(true)
    // Over many draws, normal ones show up; every pick is one of the choices.
    const all = new Set(can)
    const seen = Array.from({ length: 40 }, (_, k) => drawReveal(choices, seeded(100 + k))).flat()
    expect(seen.every(m => all.has(m))).toBe(true)
    expect(seen.some(m => pool.mods.includes(m))).toBe(true)
    expect(seen.some(m => pool.desecrated.includes(m))).toBe(true)
    // Revealed as a desecrated mod of the item.
    const pick = seen.find(m => pool.mods.includes(m))!
    const done = reveal(r.item, veiled, pick, seeded(11))
    expect(done.mods.find(m => m.mod === pick)!.desecrated).toBe(true)
  })

  it('a lord\'s omen keeps the item\'s own mods out of the Well', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, bone(), [omen('Omen of the Sovereign')], seeded(12), { game: 'poe2' })!
    const veiled = r.item.mods.find(m => m.unrevealed)!
    const choices = wellChoices(r.item, pool, veiled)
    expect(choices.length).toBeGreaterThan(0)
    expect(choices.some(c => isNormalChoice(pool, c))).toBe(false)
  })

  it('the Desecrated list shows the Well\'s normal choices with the same chance', () => {
    const { item, pool } = p2.ring
    const r = press(item, pool, bone(), [], seeded(13), { game: 'poe2' })!
    const veiled = r.item.mods.find(m => m.unrevealed)!
    const rows = boneRows(r.item, pool, veiled.gen)
    const normal = rows.filter(x => x.badge === 'Normal')
    expect(normal.length).toBe(wellChoices(r.item, pool, veiled).filter(c => isNormalChoice(pool, c)).length)
    const odds = rows.filter(x => x.chance != null)
    expect(odds.length).toBe(wellChoices(r.item, pool, veiled).length)
    expect(new Set(odds.map(x => x.chance)).size).toBe(1)
    // Shown after the desecrated ones.
    expect(rows.findIndex(x => x.badge === 'Normal')).toBe(rows.length - normal.length)
  })

  it('PoE 1 has no Well: no desecrated rows, nothing veiled', () => {
    const { item, pool } = p1.body
    expect(pool.desecrated.length).toBe(0)
    expect(boneRows(item, pool, 'suffix')).toEqual([])
    expect(boneRows(item, pool, 'prefix')).toEqual([])
  })

  it('each kind of rare takes its own bone (Jawbone weapons, Rib armour); a full one has a mod replaced', () => {
    Data.useGameData('poe2')
    for (const rel of ['poe2/HighDamageRareItem.txt', 'poe2/RareFlail.txt', 'poe2/ArmourHighValueRareItem.txt', 'poe2/RareBuckler.txt', 'poe2/RareFocus.txt']) {
      const { item: copied, pool } = read('poe2', poe2File, rel)
      // Two of these copies have a desecrated mod, which bars another bone: plain mods here.
      const item = { ...copied, mods: copied.mods.map(m => ({ ...m, desecrated: false })) }
      const b = POE2_ACTIONS.find(a => a.op === 'desecrate' && a.name.startsWith('Preserved') && a.classes!.test(item.itemClass))!
      const o = outcomeOf(item, pool, b)
      expect(o.ok, `${rel}: ${o.why}`).toBe(true)
      // No room on its side: it replaces one of that side's mods.
      const free = freeOf(item)
      const sides = (['prefix', 'suffix'] as const).filter(g => pool.desecrated.some(d => d.gen === g))
      if (sides.every(g => free[g] < 1)) expect(o.removes.length).toBeGreaterThan(0)
      else expect(o.removes).toEqual([])
    }
  })

  it('a Gnawed bone takes items up to level 64, and adds a mod there although desecrated mods are level 65', () => {
    const { item, pool } = p2.flail
    const gnawed = POE2_ACTIONS.find(a => a.id === 'bone:gnawed-jawbone')!
    const low = { ...item, itemLevel: 49 }
    expect(outcomeOf(low, pool, gnawed).ok).toBe(true)
    expect(press(low, pool, gnawed, [], seeded(21), { game: 'poe2' })!.item.mods.some(m => m.unrevealed)).toBe(true)
    expect(outcomeOf({ ...item, itemLevel: 80 }, pool, gnawed).why).toMatch(/level 64 or lower/)
  })

  it('a bone on a ring with both sides full replaces a mod: still six, one unrevealed', () => {
    const { item, pool } = p2.ring
    const full = press(item, pool, act(POE2_ACTIONS, 'exalt'), [], seeded(14), { game: 'poe2' })!.item
    const r = press(full, pool, bone(), [], seeded(15), { game: 'poe2' })!
    expect(r.item.mods).toHaveLength(full.mods.length)
    expect(r.item.mods.filter(m => m.unrevealed)).toHaveLength(1)
    expect(r.note).toMatch(/^Replaced /)
  })
})

describe('PoE 2 runes', () => {
  it('a bow: the best tier of each rune, the named and special ones; a ring takes none', () => {
    const bow = runesFor('Bows')
    const names = bow.map(r => r.name)
    expect(names).toContain('Perfect Desert Rune')
    expect(names).not.toContain('Desert Rune')
    expect(names).not.toContain('Greater Desert Rune')
    expect(bow.find(r => r.name === 'Perfect Desert Rune')!.lines[0]).toMatch(/^Adds \d+ to \d+ Fire Damage$/)
    expect(bow.find(r => r.name === "Thrud's Might")?.effect.unlocks).toBe('Destruction')
    expect(bow.find(r => r.name === "Serle's Triumph")?.effect.extra).toEqual({ suffix: 1 })
    expect(bow.find(r => r.name === 'Betrayal of Aldur')?.effect.transform).toEqual({ Fire: 'Chaos', Cold: 'Chaos', Lightning: 'Chaos' })
    expect(bow.some(r => r.group === 'legacy' && r.lines.length > 1)).toBe(true)
    expect(runesFor('Rings')).toEqual([])
  })

  it('Serle\'s Triumph gives a fourth suffix: the full ring has room again', () => {
    const { item, pool } = p2.ring
    const serle = runesFor('Bows').find(r => r.name === "Serle's Triumph")!
    const full = press(item, pool, act(POE2_ACTIONS, 'exalt'), [], seeded(16), { game: 'poe2' })!.item
    expect(freeOf(full).suffix).toBe(0)
    expect(freeOf(socket(full, serle)).suffix).toBe(1)
    expect(outcomeOf(socket(full, serle), pool, act(POE2_ACTIONS, 'exalt')).ok).toBe(true)
  })

  it('Aldur\'s transforms turn an element\'s lines', () => {
    expect(transformLine('Adds 47 to 92 Fire Damage', { Fire: 'Cold', Lightning: 'Cold' })).toBe('Adds 47 to 92 Cold Damage')
    expect(transformLine('+20% to Lightning Resistance', { Fire: 'Cold', Lightning: 'Cold' })).toBe('+20% to Cold Resistance')
  })

  it('the copy\'s class names reach the data\'s', () => {
    for (const [copy, cls] of [['Bows', 'Bow'], ['Quarterstaves', 'Warstaff'], ['Two Hand Swords', 'Two Hand Sword'], ['Body Armours', 'Body Armour'], ['Foci', 'Focus'], ['Gloves', 'Gloves'], ['Boots', 'Boots'], ['Staves', 'Staff']]) {
      expect(gameClassOf(copy)).toBe(cls)
    }
  })
})

describe('the full mod lists', () => {
  // Its "on item" note removes it by hand (Guy, 18 Dec): the row names the item's own mod.
  it('each row on the item carries that item mod, in PoE 1 and PoE 2', () => {
    for (const { item, pool } of [p1.body, p2.ring]) {
      for (const side of ['prefix', 'suffix'] as const) {
        const on = modRows(item, pool, side, null, null).filter(r => r.state === 'on')
        expect(on.length).toBeGreaterThan(0)
        for (const r of on) expect(item.mods).toContain(r.onMod)
        expect(modRows(item, pool, side, null, null).filter(r => r.state !== 'on').every(r => !r.onMod)).toBe(true)
      }
    }
  })

  it('PoE 2 ring prefixes: on the item, can roll with chances that add to 1, blocked with a reason', () => {
    const { item, pool } = p2.ring
    const o = outcomeOf(item, pool, act(POE2_ACTIONS, 'exalt'))
    const rows = modRows(item, pool, 'prefix', o, act(POE2_ACTIONS, 'exalt'))
    expect(rows.some(r => r.state === 'on')).toBe(true)
    const total = rows.reduce((n, r) => n + (r.chance ?? 0), 0)
    expect(total).toBeCloseTo(1, 5)
    expect(rows.filter(r => r.state === 'blocked').every(r => r.why)).toBe(true)
    // Each tier row: its level and chance.
    const can = rows.find(r => r.state === 'can' && r.chance)!
    expect(can.tiers.reduce((n, t) => n + (t.chance ?? 0), 0)).toBeCloseTo(can.chance!, 8)
  })

  it('PoE 2 ring suffixes are full: everything not on it is blocked as "Suffixes full" or by its group', () => {
    const { item, pool } = p2.ring
    const rows = modRows(item, pool, 'suffix', null, null)
    expect(rows.filter(r => r.state === 'can')).toEqual([])
    expect(rows.some(r => r.badge === 'Suffixes full')).toBe(true)
  })

  it('PoE 1 body armour: the same lists, and essence-only mods marked special', () => {
    const { item, pool } = p1.body
    const o = outcomeOf(item, pool, act(POE1_ACTIONS, 'exalt'))
    const rows = modRows(item, pool, 'suffix', o, act(POE1_ACTIONS, 'exalt'))
    expect(rows.reduce((n, r) => n + (r.chance ?? 0), 0)).toBeGreaterThan(0.5)
    expect(rows.find(r => r.state === 'on')?.text).toBe('+47% to Fire Resistance')
    const all = [...rows, ...modRows(item, pool, 'prefix', o, act(POE1_ACTIONS, 'exalt'))]
    expect(all.find(r => r.state === 'special' && /Dexterity/.test(r.text))?.why).toBe('Only from Essence of Sorrow')
  })

  // One list per side (Guy, 16 Dec): each row carries its group, for the tabs
  // that light excluded mods red, a steady weight order, and its tier range.
  for (const [game, get] of [['PoE 1', () => p1.body], ['PoE 2', () => p2.ring]] as const) {
    it(`${game}: rows carry their mod group, weight and tier range`, () => {
      const { item, pool } = get()
      const rows = [...modRows(item, pool, 'prefix', null, null), ...modRows(item, pool, 'suffix', null, null)].filter(r => !r.key.includes('|essence|'))
      expect(rows.every(r => r.family && r.range && /^T\d+(–T\d+)?$/.test(r.range))).toBe(true)
      expect(rows.some(r => (r.weight ?? 0) > 0)).toBe(true)
      // A mod on the item locks the others of its group, and names it.
      const on = rows.find(r => r.state === 'on')!
      const parts = on.family!.split('+')
      const mates = rows.filter(r => r !== on && r.gen === on.gen && r.family!.split('+').some(f => parts.includes(f)))
      for (const m of mates.filter(r => r.state === 'blocked' && r.badge === 'Blocked')) expect(m.why).toMatch(/^Shares a group with: /)
    })
  }

  // Clicking an essence-only row picks the essence that adds it (Guy, 16 Dec).
  const ess = (e: { essence: string }) => ({ id: 'essence', name: e.essence, game: 'poe2' as const, group: 'other' as const, takes: ['normal', 'magic', 'rare'] as const, op: 'essence' as const, text: '' })
  it('PoE 1: an essence-only row leads to its essences, best first', () => {
    const { item, pool } = p1.body
    const row = modRows(item, pool, 'suffix', null, null).find(r => r.state === 'special' && /Dexterity/.test(r.text))!
    const found = essencesForRow(row.key, pool)
    expect(found.length).toBeGreaterThan(0)
    expect(found.every(e => /Essence of Sorrow$/.test(e.essence))).toBe(true)
    expect(found.map(e => e.level)).toEqual([...found.map(e => e.level)].sort((a, b) => b - a))
  })

  it('PoE 2 rare: the essence a row picks is one a rare takes (Perfect, or a special one like the Abyss)', () => {
    const { item, pool } = p2.ring
    expect(item.rarity).toBe('rare')
    const rows = [...modRows(item, pool, 'prefix', null, null), ...modRows(item, pool, 'suffix', null, null)].filter(r => r.state === 'special')
    expect(rows.length).toBeGreaterThan(0)
    let picked = 0
    for (const row of rows) {
      const found = essencesForRow(row.key, pool)
      expect(found.length).toBeGreaterThan(0)
      const usable = found.filter(e => essenceOutcome(item, pool, e, ess(e) as never, []).ok)
      for (const e of usable) expect(e.essence).not.toMatch(/^(Lesser|Greater) /)
      picked += usable.length ? 1 : 0
    }
    expect(picked).toBeGreaterThan(0)
  })
})

describe('one essence modifier per item', () => {
  const ess = (e: { essence: string }) => ({ id: 'essence', name: e.essence, game: 'poe2' as const, group: 'other' as const, takes: ['normal', 'magic', 'rare'] as const, op: 'essence' as const, text: '' })
  it('PoE 2: once an essence went on, no other essence takes the item (Guy, 17 Dec)', () => {
    const { item, pool } = p2.ring
    const first = pool.essences.find(e => essenceOutcome(item, pool, e, ess(e) as never, []).ok)!
    expect(first).toBeTruthy()
    const r = pressEssence(item, pool, first, ess(first) as never, [], seeded(11))!
    expect(r).toBeTruthy()
    for (const e of pool.essences) {
      const o = essenceOutcome(r.item, pool, e, ess(e) as never, [])
      expect(o.ok).toBe(false)
      if (!/corrupted|mirrored/.test(o.why ?? '')) expect(o.why).toMatch(/already has an essence or alloy modifier/)
    }
  })

  it('PoE 1: an essence reforges the item, so one already on it stops nothing', () => {
    const { item, pool } = p1.body
    const greed = pool.essences.find(e => e.essence === 'Screaming Essence of Greed')!
    const r = pressEssence(item, pool, greed, { id: 'essence', name: greed.essence, game: 'poe1', group: 'other', takes: ['normal', 'rare'], op: 'essence', text: '' }, [], seeded(12))!
    expect(essenceOutcome(r.item, pool, greed, { id: 'essence', name: greed.essence, game: 'poe1', group: 'other', takes: ['normal', 'rare'], op: 'essence', text: '' }, []).ok).toBe(true)
  })
})

describe('Defences and the Divine Orb', () => {
  const allLines = (r: Read) => [...r.item.mods.filter(m => !m.unrevealed).flatMap(m => m.lines.map(cleanLine)), ...r.item.runeLines]

  it('PoE 1: works a body armour\'s Energy Shield back from its copy and puts it back', () => {
    const d = defenceBaseOf(p1.body.text, allLines(p1.body), [])!
    expect(d.has).toEqual(['es'])
    expect(Math.abs(defenceWith(d, allLines(p1.body)).es - 1050)).toBeLessThanOrEqual(1)
    // Without its 96% increased Energy Shield the piece has less.
    expect(defenceWith(d, allLines(p1.body).filter(l => !/increased Energy Shield/.test(l))).es).toBeLessThan(1050)
  })

  it('PoE 2: Armour with a rune\'s hybrid line, flat and increased Armour', () => {
    const r = read('poe2', poe2File, 'poe2/ArmourHighValueRareItem.txt')
    const d = defenceBaseOf(r.text, allLines(r), [])!
    expect(d.has).toContain('ar')
    expect(Math.abs(defenceWith(d, allLines(r)).ar - 3075)).toBeLessThanOrEqual(2)
  })

  it('PoE 1: each number\'s place in its tier, and what a Divine does to Energy Shield', () => {
    const row = rollRows(p1.body.item).find(x => /increased Energy Shield/.test(x.text))!
    expect(row.values[0]).toEqual({ now: 96, lo: 92, hi: 100 })
    expect(rollPlace(row.values[0])).toBeCloseTo(0.5)
    const d = defenceBaseOf(p1.body.text, allLines(p1.body), [])!
    const out = divineOutcome(p1.body.item, i => [{ key: 'es', label: 'Energy Shield', value: defenceWith(d, allLines({ ...p1.body, item: i })).es }], seeded(4))
    const es = out[0]
    expect(es.worst).toBeLessThanOrEqual(es.typical)
    expect(es.typical).toBeLessThanOrEqual(es.best)
    expect(es.worst).toBeLessThan(1050)
    expect(es.best).toBeGreaterThan(1050)
    expect(es.beat).toBeGreaterThan(0)
    expect(es.beat).toBeLessThan(1)
  })

  it('PoE 2: a crossbow\'s DPS after a Divine, and a ring\'s life and resistances', () => {
    const w = weaponBaseOf(p2.xbow.text, allLines(p2.xbow))!
    const out = divineOutcome(p2.xbow.item, i => [{ key: 'dps', label: 'DPS', value: weaponWith(w, allLines({ ...p2.xbow, item: i }))!.dps }], seeded(9))
    expect(out[0].worst).toBeLessThanOrEqual(out[0].now + 0.01)
    expect(out[0].best).toBeGreaterThanOrEqual(out[0].now - 0.01)
    const totals = lineTotals(allLines(p2.ring))
    expect(totals.find(t => t.key === 'res')!.value).toBeGreaterThan(0)
    expect(totals.find(t => t.key === 'life')!.value).toBeGreaterThan(0)
  })
})

describe('Orb of Scouring', () => {
  it("PoE 1: the rare's own name goes with its mods", () => {
    const { item, pool } = p1.body
    expect(item.name).not.toBe(item.base)
    const r = press(item, pool, act(POE1_ACTIONS, 'scour'), [], seeded(1), { game: 'poe1' })!
    expect(r.item).toMatchObject({ rarity: 'normal', name: item.base, mods: [] })
  })
  it('PoE 2 has none', () => {
    expect(POE2_ACTIONS.some(a => a.op === 'clear')).toBe(false)
  })
})
