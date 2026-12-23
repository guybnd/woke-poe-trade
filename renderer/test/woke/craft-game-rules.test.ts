// Craft against the shipped game text and mod data, both games: each rule is
// checked beside the item text that states it.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, familyParts, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, enchantLines, type KindOf } from '@/web/woke/craft/item'
import { POE1_ACTIONS, POE2_ACTIONS, POE2_OMENS, essenceActionFor, omensOf } from '@/web/woke/craft/actions'
import { corruptOutcomes, corruptShape, press, pressEssence, simItemOf, rolledMod, type SimItem } from '@/web/woke/craft/sim'
import { upgradeOf } from '@/web/woke/craft/special'
import { outcomeOf, essenceOutcome } from '@/web/woke/craft/engine'
import { weaponBaseOf, weaponWith, cleanLine } from '@/web/woke/craft/weapon'
import { baseCopy, craftBases, itemClassOf, poe2StatsOf } from '@/web/woke/craft/setup'

const J = (p: string) => JSON.parse(readFileSync(join(__dirname, '../../public/data', p), 'utf8'))
const f1 = J('craft-mods.json') as CraftModFile
const f2 = J('poe2/mod-tiers.json') as CraftModFile
const text2 = J('poe2/item-text.json').stackables as Record<string, { text: string }>
const keywords2 = J('poe2/keywords.json').k as Record<string, [string, string]>
const special2 = J('poe2/corruption-special.json')
const enchants2 = J('poe2/corruption.json').enchants as Array<{ text: string, on: Record<string, unknown> }>
const tips1 = J('tips/items.json')
const use1 = (n: string): string => (tips1.k ?? tips1.items ?? tips1)[n]?.u ?? ''

function seeded (seed: number) {
  let a = seed
  return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296 }
}
function read (game: 'poe1' | 'poe2', rel: string) {
  const text = fixture(rel)
  const parsed = parseItem(text)
  const file = game === 'poe2' ? f2 : f1
  const raw = readCraftItem(game, text, parsed, file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: simItemOf(matchMods(raw, pool), parsed.runeSockets ?? 0, parsed.runeMods ?? []), pool, text }
}
type Read = ReturnType<typeof read>
const a1 = (id: string) => POE1_ACTIONS.find(a => a.id === id)!
const a2 = (id: string) => POE2_ACTIONS.find(a => a.id === id)!
const ess = (p: ModPool, name: string) => p.essences.find(e => e.essence === name)!
const JAWBONE = 'bone:preserved-jawbone'

let poe2KindOf: KindOf
let body1: Read, magic1: Read
let bow: Read, ring2: Read, magic2: Read, dagger: Read, flail: Read
beforeAll(async () => {
  Data.useGameData('poe1'); await Data.init('en')
  body1 = read('poe1', 'items/rare-body-armour-tiers.txt')
  magic1 = { ...body1, item: { ...body1.item, rarity: 'magic', mods: body1.item.mods.slice(0, 1) } }
  Data.useGameData('poe2'); await Data.init('en')
  useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  bow = read('poe2', 'poe2/RareItem.txt')
  ring2 = read('poe2', 'poe2/RareRingResLife.txt')
  magic2 = read('poe2', 'poe2/MagicRingLifeCast.txt')
  dagger = read('poe2', 'poe2/FracturedCraftedDagger.txt')
  flail = read('poe2', 'poe2/RareFlail.txt')
})

describe('PoE 1', () => {
  it('each essence takes the rarities its own text names (below Screaming: Normal only)', () => {
    const wrong: string[] = []
    let low = 0
    for (const e of body1.pool.essences) {
      const use = use1(e.essence)
      expect(use, e.essence).toMatch(/left click a normal (?:or rare )?item/)
      const rare = /normal or rare item/.test(use)
      if (!rare) low++
      if (essenceOutcome(body1.item, body1.pool, e, essenceActionFor(e, 'poe1')).ok !== rare) wrong.push(e.essence)
    }
    expect(wrong).toEqual([])
    expect(low).toBeGreaterThan(10)
  })

  it('an essence never adds a second mod of a fractured mod\'s family', () => {
    const e = ess(body1.pool, 'Deafening Essence of Greed')
    const life = body1.pool.mods.find(m => m.family === e.family && m.gen === e.gen)!
    const item: SimItem = { ...body1.item, fractured: true, mods: [rolledMod(life, seeded(1), { fractured: true })] }
    const r = pressEssence(item, body1.pool, e, essenceActionFor(e, 'poe1'), [], seeded(2))
    const fam = (r?.item ?? item).mods.flatMap(m => familyParts(m.mod!.family))
    expect(fam.length).toBe(new Set(fam).size)
  })

  it('a copied mod only an essence gives is matched to the grade its number falls in', () => {
    const { item } = read('poe1', 'items/rare-belt-catalysed.txt')
    expect(item.mods.find(m => /to Dexterity$/.test(m.lines[0]))).toMatchObject({ lines: ['+47(30-50) to Dexterity'], mod: { name: 'Shrieking Essence of Sorrow', text: '+(43-50) to Dexterity' } })
  })

  it('Orb of Alchemy still takes a Normal item only', () => {
    expect(outcomeOf(magic1.item, magic1.pool, a1('alch')).ok).toBe(false)
  })

  it('a Vaal Orb rerolls sockets on gear that has them, never on jewellery, jewels or quivers', () => {
    // A game copy lists its sockets: this ring's has none, this body armour's has.
    expect(fixture('items/rare-ring-fractured.txt')).not.toMatch(/^Sockets:/m)
    expect(fixture('items/rare-body-armour-tiers.txt')).toMatch(/^Sockets:/m)
    const ids = (c: string) => corruptOutcomes('poe1', [], corruptShape(c, 'rare', false)).map(o => o.id)
    for (const c of ['Rings', 'Amulets', 'Belts', 'Quivers', 'Jewels', 'Abyss Jewels']) expect(ids(c), c).toEqual(['none', 'implicit', 'brick'])
    for (const c of ['Body Armours', 'Helmets', 'Wands', 'Two Hand Axes']) expect(ids(c), c).toContain('sockets')
  })
})

describe('PoE 2', () => {
  it('Orb of Alchemy takes a Normal or Magic item, and makes a Rare with 4 mods', () => {
    expect(text2['Orb of Alchemy'].text).toMatch(/^Upgrades a Normal or Magic item to a Rare item with 4 random modifiers/)
    const r = press(magic2.item, magic2.pool, a2('alch'), [], seeded(3), { game: 'poe2' })!
    expect(r.item.rarity).toBe('rare')
    expect(r.item.mods).toHaveLength(4)
  })

  it('Essence of the Breach swaps a mod of a Rare item for a fractured crafted one', () => {
    const e = ess(ring2.pool, 'Essence of the Breach')
    expect(text2[e.essence].text).toMatch(/^Removes a random modifier and augments a Rare item with a new guaranteed Fractured Crafted modifier/)
    const action = essenceActionFor(e, 'poe2')
    expect(essenceOutcome(magic2.item, magic2.pool, e, action).ok).toBe(false)
    const r = pressEssence(ring2.item, ring2.pool, e, action, [], seeded(4))!
    const added = r.item.mods.find(m => m.name === e.essence)!
    expect(added).toMatchObject({ fractured: true, crafted: true })
    expect(r.item.fractured).toBe(true)
    expect(r.item.mods).toHaveLength(ring2.item.mods.length)
  })

  it('an item with a desecrated mod can\'t be desecrated again', () => {
    expect(keywords2.Abyssalify[1]).toMatch(/Items with Desecrated Modifiers cannot be Desecrated again/)
    const once = press(flail.item, flail.pool, a2(JAWBONE), [], seeded(1), { game: 'poe2' })!
    expect(once.item.mods.filter(m => m.desecrated)).toHaveLength(1)
    expect(outcomeOf(once.item, flail.pool, a2(JAWBONE)).ok).toBe(false)
  })

  it('a Fracturing Orb never fractures a desecrated mod, nor counts it to its 4', () => {
    expect(keywords2.Abyssalify[1]).toMatch(/Desecrated Modifiers cannot be \[Fracture/)
    expect(text2['Fracturing Orb'].text).toMatch(/at least 4 Fracturable modifiers/)
    const plain = ring2.item.mods.map(m => ({ ...m, desecrated: false }))
    const item: SimItem = { ...ring2.item, mods: plain.map((m, i) => i === 0 ? { ...m, desecrated: true } : m) }
    expect(item.mods.length).toBeGreaterThan(4)
    for (let s = 1; s <= 40; s++) {
      const r = press(item, ring2.pool, a2('fracture'), [], seeded(s), { game: 'poe2' })!
      expect(r.item.mods[0].fractured, `seed ${s}`).toBe(false)
      expect(r.item.mods.filter(m => m.fractured)).toHaveLength(1)
    }
    expect(outcomeOf({ ...item, mods: item.mods.slice(0, 4) }, ring2.pool, a2('fracture')).ok).toBe(false)
    expect(outcomeOf({ ...item, mods: plain.slice(0, 4) }, ring2.pool, a2('fracture')).ok).toBe(true)
  })

  it('desecrating an item with the Mark of the Abyssal Lord always replaces the Mark', () => {
    expect(keywords2.MarkofAbyssalLord[1]).toMatch(/always removes that modifier, replacing it with an Unrevealed Desecrated modifier/)
    const e = ess(bow.pool, 'Essence of the Abyss')
    for (let s = 1; s <= 30; s++) {
      const rnd = seeded(s)
      const marked = pressEssence(bow.item, bow.pool, e, essenceActionFor(e, 'poe2'), [], rnd)!.item
      const mark = marked.mods.find(m => m.name === e.essence)!
      expect(outcomeOf(marked, bow.pool, a2(JAWBONE)).removes.map(r => r.mod)).toEqual([mark])
      const r = press(marked, bow.pool, a2(JAWBONE), [], rnd, { game: 'poe2' })!
      expect(r.item.mods).not.toContain(mark)
      expect(r.item.mods).toHaveLength(marked.mods.length)
      expect(r.item.mods.filter(m => m.unrevealed).map(m => m.gen)).toEqual([mark.gen])
    }
  })

  it('the lord omens change Weapon and Jewellery bones only', () => {
    for (const lord of POE2_OMENS.filter(o => o.lord)) expect(text2[lord.name].text).toMatch(/next Weapon or Jewellery Desecration/)
    const lords = (id: string) => omensOf(a2(id), POE2_OMENS).filter(o => o.lord).length
    expect(lords('bone:preserved-rib')).toBe(0)
    expect(lords(JAWBONE)).toBe(3)
    expect(lords('bone:preserved-collarbone')).toBe(3)
  })

  it('an Orb of Sacrifice gives the enchantment of the item\'s own class, or none', () => {
    const attack = '(40-50)% increased Elemental Damage with Attacks'
    for (const c of ['Two Hand Maces', 'Two Hand Axes', 'Two Hand Swords', 'Quarterstaves', 'Crossbows', 'Talismans', 'Traps']) {
      expect(upgradeOf(special2, attack, c), c).toBe('(120-150)% increased Elemental Damage with Attacks')
    }
    for (const c of ['One Hand Maces', 'One Hand Axes', 'One Hand Swords', 'Bows', 'Daggers', 'Spears', 'Flails']) {
      expect(upgradeOf(special2, '(20-30)% increased Elemental Damage with Attacks', c), c).toBe('(60-90)% increased Elemental Damage with Attacks')
    }
    // The upgraded one is on weapons only; no row for armour.
    expect(upgradeOf(special2, '(10-20)% reduced Attribute Requirements', 'Helmets')).toBeNull()
    expect(upgradeOf(special2, '(10-20)% reduced Attribute Requirements', 'Two Hand Axes')).toBe('(30-50)% reduced Attribute Requirements')
  })

  it('a Tower Shield, Targe or Crest Shield takes what shields take: runes, bones, its Orb of Sacrifice', async () => {
    const { runesFor } = await import('@/web/woke/craft/poe2/runes')
    for (const [file, cls] of [['ExceptionalShield', 'Tower Shields'], ['RareGoldenTarge', 'Targes'], ['RareBlazonCrestShield', 'Crest Shields']]) {
      const { item, pool, text } = read('poe2', `poe2/${file}.txt`)
      expect(text).toMatch(new RegExp(`^Item Class: ${cls}$`, 'm'))
      expect(runesFor(item.itemClass).length, cls).toBeGreaterThan(20)
      const rare: SimItem = { ...item, rarity: 'rare', corrupted: false, mods: [] }
      expect(outcomeOf(rare, pool, a2('bone:preserved-rib')).why, cls).toBeUndefined()
      const vaaled: SimItem = { ...rare, corrupted: true, enchant: '25% increased Block chance' }
      expect(outcomeOf(vaaled, pool, a2('sacrifice-kopec')).why, cls).toBeUndefined()
      expect(upgradeOf(special2, '(10-15)% increased Block chance', item.itemClass), cls).toBe('(20-30)% increased Block chance')
    }
  })

  it('every corruption enchantment upgrades on every class it rolls on, but for those with no row', () => {
    const none = new Set<string>()
    for (const e of enchants2) for (const c of Object.keys(e.on)) if (!upgradeOf(special2, e.text, itemClassOf('poe2', c))) none.add(e.text)
    expect([...none].sort()).toEqual([
      '(10-20)% reduced Attribute Requirements', '(20-30)% increased Flammability Magnitude', '(20-30)% increased chance to Shock',
      'Cannot be Blinded', 'Corrupted Blood cannot be inflicted on you', 'Immune to Maim', 'You cannot be Hindered'
    ])
  })

  it('a corrupted item\'s enchantment is read off an advanced copy, an instilled notable is not', () => {
    const helmet = fixture('poe2/CorruptedHelmetVaalAdvanced.txt')
    const lines = enchantLines(helmet)
    expect(lines).toHaveLength(1)
    expect(helmet).toMatch(/\{ Corruption Enhancement/)
    expect(helmet).toContain(lines[0])
    expect(enchantLines(fixture('poe2/RareAmuletInstilled.txt'))).toEqual([])
    expect(enchantLines(fixture('poe2/ItemAllTheModifierTypes.txt'))).toEqual(['45% increased Elemental Damage with Attacks'])
  })

  it('an Architect\'s Orb never gives the enchantment an advanced copy already has', () => {
    const helmet = read('poe2', 'poe2/CorruptedHelmetVaalAdvanced.txt')
    const has = enchantLines(helmet.text)[0]
    const same = enchants2.find(e => e.text.replace(/\([\d.]+-[\d.]+\)|[\d.]+/g, '#') === has.replace(/[\d.]+(?:\([\d.]+-[\d.]+\))?/g, '#'))!
    const item: SimItem = { ...helmet.item, corrupted: true, enchant: has, enchant2: null }
    // Only that one to give: nothing left, so the item is lost either way.
    for (let s = 1; s <= 20; s++) {
      const r = press(item, helmet.pool, a2('architect'), [], seeded(s), { game: 'poe2', corruptions: [same.text] })
      expect(r?.item.enchant2 ?? null, `seed ${s}`).toBeNull()
    }
  })

  it('a Divine Orb leaves a copied essence mod with a fixed number as it is', () => {
    const { item, pool } = read('poe2', 'poe2/FracturedItem.txt')
    const fixed = item.mods.findIndex(m => m.lines[0] === '+3 to Level of all Attack Skills')
    // The data's own row now says +2.
    expect(item.mods[fixed].mod!.text).toBe('+2 to Level of all Attack Skills')
    const loose: SimItem = { ...item, corrupted: false, fractured: false, mods: item.mods.map(m => ({ ...m, fractured: false })) }
    const r = press(loose, pool, a2('divine'), [], seeded(1), { game: 'poe2' })!
    expect(r.item.mods[fixed].lines).toEqual(['+3 to Level of all Attack Skills'])
  })

  it('a copied crafted mod blocks its family', () => {
    // Its attack speed suffix taken off: one free suffix, crafted crit chance still there.
    const item: SimItem = { ...dagger.item, mods: dagger.item.mods.filter(m => !/Attack Speed/.test(m.lines[0])) }
    const o = outcomeOf(item, dagger.pool, a2('exalt'))
    expect(o.ok).toBe(true)
    expect(o.adds.suffix.map(l => l.text).filter(t => /Critical Hit Chance$/.test(t))).toEqual([])
  })

  it('a weapon keeps its base\'s own elemental damage: a copied Storm Dagger, a Molten Hammer from scratch', () => {
    const lines = [...dagger.item.mods.flatMap(m => m.lines.map(cleanLine)), ...dagger.item.runeLines]
    expect(dagger.text).toMatch(/^Lightning Damage: 16-246 \(lightning\)/m)
    const base = weaponBaseOf(dagger.text, lines)!
    expect(weaponWith(base, lines)!.damage.lightning).toEqual([16, 246])
    // Its lightning mod gone: the base's own is left.
    const own = J('poe2/base-drops.json').weapons['Storm Dagger'][4].lightning
    expect(weaponWith(base, lines.filter(l => !/Lightning Damage/.test(l)))!.damage.lightning).toEqual([expect.closeTo(own[0], -1), expect.closeTo(own[1], -1)])
    const [hammer] = craftBases('poe2', Data.ITEM_BY_REF('ITEM', 'Molten Hammer')!, f2, poe2StatsOf(J('poe2/base-drops.json')))
    expect(weaponWith(weaponBaseOf(baseCopy(hammer, 82), [])!, [])!.damage.fire).toEqual([37, 62])
  })

  it('a weapon whose elemental damage is all from mods has none of its own', () => {
    const lines = bow.item.mods.flatMap(m => m.lines.map(cleanLine))
    expect(bow.text).toMatch(/^Elemental Damage: 27-36 \(fire\), 9-13 \(cold\), 5-82 \(lightning\)/m)
    expect(weaponBaseOf(bow.text, [...lines, ...bow.item.runeLines])!.own).toEqual([])
  })
})
