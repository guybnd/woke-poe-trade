// PoE 1's loot filter running in PoE 2: its own settings per game, PoE 2's
// skeleton and item lists, prices in exalts, and the Alt+F matcher on real
// PoE 2 items. PoE 1's filter is checked unchanged by its own tests
// (filter-own-base.test.ts and the rest).
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES, CATEGORY_CLASSES2, WEAPON_CLASSES2 } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { ALL_CATEGORIES, kindOf } from '@/web/woke/loot-filter/loot-sections'
import { CURRENCY_TYPE } from '@/web/woke/loot-filter/currency-settings'
import { OWN_REST_TYPE } from '@/web/woke/loot-filter/own-base'
import { LV_GEAR_TYPE } from '@/web/woke/loot-filter/levelling-gear'
import { ALL_CLASSES_2, ownBaseText2 } from '@/web/woke/loot-filter/own-base2'
import { ownTables2, category2, listRows2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { formatCondition, parseFilter } from '@/web/woke/loot-filter/parse'
import { keepPoe2Conditions, poe2ConditionOk } from '@/web/woke/loot-filter/game-conditions'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { freshLootFields, swapLootGameFields } from '@/web/woke/loot-filter/game-fields'
import type { LootGameFieldsWidget } from '@/web/woke/loot-filter/game-fields'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { Poe2DataItem } from '@/web/woke/loot-filter/item-lists2'
import { gearClassOf } from '@/web/woke/loot-filter/gear-classes2'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'
import { fixture, fixtureFiles } from '../../helpers/game-data'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const NAMES = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const DAY1 = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number]> }

let own: OwnTables
let items: Poe2DataItem[]
beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init()
  lootGame.value = 'poe2'
  items = [...Data.ITEMS_ITERATOR('"namespace":"')] as unknown as Poe2DataItem[]
  own = ownTables2(items, DAY1.items, ownRules, DAY1.divineChaos)!
}, 60000)
afterAll(() => { lootGame.value = 'poe1' })

const UNIQUES = JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8')) as { uniques: Record<string, { base: string, restricted?: true }> }
const restricted = (name: string) => Boolean(UNIQUES.uniques[name]?.restricted)

// Unique prices for the unique tests, in chaos (real uniques on real bases).
const UNIQUE_EX: Record<string, number> = {
  // Amethyst Ring: three world uniques, Original Sin dear but not Mythic, and
  // Veilpiercer (boss only).
  'Blackflame': 5,
  "Ming's Heart": 3,
  'Original Sin': 400,
  'Veilpiercer': 40,
  // Heavy Belt: Headhunter (Mythic) and one other world unique, and Zerphi's
  // Genesis (boss only). The old price test needed three uniques, so it never
  // found Headhunter.
  'Headhunter': 800,
  'Waistgate': 20,
  "Zerphi's Genesis": 60,
  // Utility Belt: Mageblood (Mythic) with no price yet is still a chase.
  'Mageblood': 0,
  "Cat O' Nine Tails": 10,
  // Golden Charm: only Rite of Passage, a drop from possessed monsters, Mythic.
  'Rite of Passage': 50,
  // Solar Amulet: world uniques and Immaculate Adherence (boss only), no chase.
  'Beacon of Azis': 4,
  'Fireflower': 6,
  'Immaculate Adherence': 30,
  // Grand Cuisses: only Ab Aeterno, the Arbiter of Ash's.
  'Ab Aeterno': 25
}

// poe.ninja as the day-one table has it, in chaos (lookups2 turns it into exalts).
function prices (uniqueEx: Record<string, number> = {}) {
  const div = new Map(DAY1.items.filter(r => !r[2]).map(r => [r[1], r[3]]))
  const chaos = (name: string) => div.has(name) ? div.get(name)! * DAY1.divineChaos : null
  return lookups2({
    // The Loot tab counts in chaos (loot-numbers2.ts).
    exalt: 1,
    item: chaos,
    unique: name => name in uniqueEx ? uniqueEx[name] : chaos(name),
    uniquesOn: b => own.bases?.().get(b) ?? [],
    restricted
  })
}

function compose (level = '3-STRICT', uniqueEx: Record<string, number> = {}, tweak?: (p: ReturnType<typeof defaultPresets>) => void) {
  const p = defaultPresets()
  p.currency.on = true
  p.weights.on = true
  tweak?.(p)
  const l = prices(uniqueEx)
  return composeFilter(`#TYPE: ${level}`, {
    presets: p,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    safetyNet: { on: true, minChaos: 20 },
    prices: { lookup: l.lookup, loot: l.loot, safety: null },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own,
    game: 'poe2',
    gameNames: d => keepGameNames(d, NAMES)
  })
}

const copy = (lines: string[]) => lines.join('\n')
const facts = (text: string, areaLevel = 80) => ({ ...itemFacts(text, null), areaLevel })

describe('settings per game', () => {
  it('keeps PoE 1\'s filter aside in PoE 2 and starts PoE 2 on our own filter', () => {
    const w = { wmType: 'woke-loot-filter', edits: [{ id: 1 }], ownBase: true, presets: { currency: { on: true } }, sourceName: '' } as unknown as LootGameFieldsWidget
    expect(swapLootGameFields(w, 'poe2')).toBe(true)
    expect(w.fieldsGame).toBe('poe2')
    expect(w.edits).toBeUndefined()
    expect(w.presets).toBeUndefined()
    expect({ ownBase: w.ownBase, lootFresh: w.lootFresh }).toEqual(freshLootFields())
    expect(w.byGame?.poe1?.edits).toEqual([{ id: 1 }])
    // PoE 2's own changes stay PoE 2's; PoE 1's come back as they were.
    w.edits = [{ id: 9 }]
    expect(swapLootGameFields(w, 'poe1')).toBe(true)
    expect(w.fieldsGame).toBeUndefined()
    expect(w.edits).toEqual([{ id: 1 }])
    expect(w.byGame?.poe2?.edits).toEqual([{ id: 9 }])
    expect(swapLootGameFields(w, 'poe1')).toBe(false)
  })
})

describe('PoE 2 skeleton', () => {
  it('names only classes PoE 2 knows, and keeps the strictness header', () => {
    for (const c of ALL_CLASSES_2) expect(NAMES.classes.has(c), c).toBe(true)
    const doc = parseFilter(ownBaseText2('4-VERY-STRICT'))
    expect(doc.strictness).toBe('4-VERY-STRICT')
    expect(doc.blocks.every(b => b.type === OWN_REST_TYPE)).toBe(true)
    const named = doc.blocks.flatMap(b => b.conditions.filter(c => c.key === 'Class').flatMap(c => c.values))
    expect(named.filter(c => !NAMES.classes.has(c))).toEqual([])
  })
})

describe('PoE 2 item lists', () => {
  it('sorts PoE 2 currency into its own sections', () => {
    expect(category2('Currency', 'Divine Orb')).toBe('orbs2')
    expect(category2('Currency', 'Essence of Battle')).toBe('essences2')
    expect(category2('Currency', 'Diluted Liquid Ire')).toBe('emotions2')
    expect(category2('Omen', "Olroth's Saga")).toBe('keys2')
    expect(category2('SoulCore', 'Soul Core of Tacati')).toBe('cores2')
    expect(own.lists.find(r => r[0] === 'Divine Orb')?.[1]).toBe('Stackable Currency')
    expect(own.lists.find(r => r[0] === 'Omen of Light')?.[1]).toBe('Omen')
    // Prices in chaos: a Divine Orb is its chaos price.
    expect(own.guesses.get('Divine Orb')).toBeCloseTo(DAY1.divineChaos)
    expect(own.guesses.get('Exalted Orb')!).toBeGreaterThan(0)
  })
})

describe('PoE 2 filter from the Loot tab', () => {
  it('writes Loot rows for PoE 2 items and only names the game knows', () => {
    const c = compose()
    const names = c.currencyItems.map(i => i.name)
    expect(names).toEqual(expect.arrayContaining(['Divine Orb', 'Exalted Orb', 'Omen of Light']))
    expect(c.currencyItems.find(i => i.name === 'Divine Orb')?.cat).toBe('orbs2')
    // PoE 1's own rules aren't written in PoE 2.
    expect(c.weightRules).toBe(0)
    expect(c.netCount).toBe(0)
    const bad = c.doc.blocks.filter(b => !b.disabled).flatMap(b => b.conditions.filter(x => x.key === 'BaseType' || x.key === 'Class').flatMap(x => x.values.map(v => [x.key, v] as const)))
      .filter(([k, v]) => k === 'Class' ? !NAMES.classes.has(v) : !NAMES.bases.has(v) && !/\((Tier|Level) \d+\)$/.test(v) && v !== 'Gold')
    expect(bad).toEqual([])
    expect(validateFilter(c.doc).map(p => p.message)).toEqual([])
  })

  it('Alt+F finds the rule for real PoE 2 items', () => {
    const doc = compose().doc
    const divine = matchItem(doc, facts(copy(['Item Class: Stackable Currency', 'Rarity: Currency', 'Divine Orb', '--------', 'Stack Size: 1/20'])))
    expect([divine.final?.block.type, divine.visibility]).toEqual([CURRENCY_TYPE, 'Show'])
    const waystone = matchItem(doc, facts(fixture('poe2/RareMap.txt')))
    expect(waystone.final?.block.tier).toMatch(/^maps\d+$/)
    const plain = matchItem(doc, facts(fixture('poe2/NormalItem.txt'), 80))
    expect(plain.visibility).toBe('Hide')
    const rare = matchItem(doc, facts(fixture('poe2/RareItem.txt')))
    expect([rare.final?.block.tier, rare.visibility]).toEqual(['rares', 'Show'])
  })
})

// Bug hunt 13 Dec (L1-L3): real PoE 2 copies the filter's classes missed.
// Baryas copy as "Trial Coins" and the Inscribed Ultimatum as "Inscribed
// Ultimatums" (the game's list: "Inscribed Ultimatum"), but their Loot rows
// said "Misc Map Items"; the skeleton left out "Coin" (Prospero's Coin).
const REAL2 = { barya: fixture('poe2/DjinnBarya.txt'), ultimatum: fixture('poe2/InscribedUltimatum.txt') }
// Prospero's Coin: no real copy yet, so its class as the game's list names it.
const COIN2 = copy(['Item Class: Coin', 'Rarity: Normal', "Prospero's Coin"])
const isPink2 = (b: { type: string | null, tier: string | null } | undefined) => !b || (b.type === OWN_REST_TYPE && b.tier === 'unknown')

describe('PoE 2 item classes from real copies', () => {
  it('each Loot row\'s Class covers its real copy\'s Item Class', () => {
    for (const [what, text] of Object.entries(REAL2)) {
      const f = facts(text)
      const row = own.lists.find(r => r[0] === f.baseType)
      expect(row?.[1], what).toBe(f.itemClass)
      expect(NAMES.classes.has(row![1]), what).toBe(true)
      // The copy reaches its Loot row in the written filter, not the skeleton.
      expect(matchItem(compose().doc, f).final?.block.type, what).toBe(CURRENCY_TYPE)
    }
  })

  it('writes the game\'s own class names on their rows: Trial Coins, Inscribed Ultimatum', () => {
    const doc = compose().doc
    const classesOf = (name: string) => doc.blocks.filter(b => !b.disabled && b.type === CURRENCY_TYPE && b.conditions.some(c => c.key === 'BaseType' && c.values.includes(name)))
      .flatMap(b => b.conditions.filter(c => c.key === 'Class').flatMap(c => c.values))
    expect(classesOf('Djinn Barya')).toContain('Trial Coins')
    expect(classesOf('Inscribed Ultimatum')).toContain('Inscribed Ultimatum')
    expect(facts(REAL2.ultimatum).itemClass).toBe('Inscribed Ultimatum')
  })

  it('the skeleton gives the Inscribed Ultimatum and Prospero\'s Coin a rule of ours, not the pink catch-all', () => {
    for (const level of ['0-SOFT', '2-SEMI-STRICT', '6-UBER-PLUS-STRICT']) {
      const doc = parseFilter(ownBaseText2(level))
      expect(matchItem(doc, facts(REAL2.ultimatum)).final?.block.tier, level).toBe('currency')
      expect(matchItem(doc, facts(COIN2)).final?.block.tier, level).toBe('other')
    }
  })

  it('no real PoE 2 copy falls to the skeleton\'s pink catch-all', () => {
    const doc = parseFilter(ownBaseText2('2-SEMI-STRICT'))
    const files = fixtureFiles('poe2', '.txt')
    expect(files.length).toBeGreaterThan(40)
    // A copy with no Item Class line (MetaSkillGem.txt) can't be told.
    const pink = files.map(n => fixture(`poe2/${n}`)).filter(t => t.startsWith('Item Class:'))
      .map(t => facts(t)).filter(f => isPink2(matchItem(doc, f).final?.block)).map(f => `${f.baseType} (${f.itemClass})`)
    expect(pink).toEqual([])
  })
})

describe('PoE 2 uniques sort like PoE 1 uniques', () => {
  const UNIQUE = { ninja: ['UniqueAccessory'], unique: true } as unknown as Parameters<ReturnType<typeof lookups2>['loot']>[0]

  it('prices a base by its world uniques, with the boss unique left out; a dear unique that is not Mythic counts', () => {
    for (const n of ['Blackflame', "Ming's Heart", 'Original Sin', 'Veilpiercer']) expect(own.bases?.().get('Amethyst Ring')).toContain(n)
    const p = prices(UNIQUE_EX).loot(UNIQUE, 'Amethyst Ring')!
    expect(p.chaos).toBeCloseTo((5 + 3 + 400) / 3)
    expect(p.note).toBe('average of 3')
    expect(p.boss).toBe(true)
    expect(p.drop?.chase).toEqual([])
    expect(p.drop?.uniques.find(u => u.name === 'Veilpiercer')).toMatchObject({ boss: true, counted: false })
  })

  // A chase is a Mythic unique (mythic2.ts), never a price test.
  it('makes a Mythic unique a chase on a base with one other world unique', () => {
    for (const n of ['Headhunter', 'Waistgate', "Zerphi's Genesis"]) expect(own.bases?.().get('Heavy Belt')).toContain(n)
    const p = prices(UNIQUE_EX).loot(UNIQUE, 'Heavy Belt')!
    expect(p.drop?.chase.map(x => x.name)).toEqual(['Headhunter'])
    expect(p.chaos).toBeCloseTo(20)
    expect(p.note).toBe('Waistgate')
    expect(p.drop?.uniques.find(u => u.name === 'Headhunter')).toMatchObject({ chase: true, counted: false })
  })

  it('makes a Mythic unique a chase before poe.ninja prices it', () => {
    const p = prices(UNIQUE_EX).loot(UNIQUE, 'Utility Belt')!
    expect(p.drop?.chase).toEqual([{ name: 'Mageblood', chaos: 0 }])
    expect(p.chaos).toBeCloseTo(10)
    expect(p.drop?.uniques.find(u => u.name === 'Mageblood')).toMatchObject({ chase: true, chaos: 0 })
  })

  it('makes a base with only a Mythic boss or league unique a chase base', () => {
    const p = prices(UNIQUE_EX).loot(UNIQUE, 'Golden Charm')!
    expect(p).toMatchObject({ noWorld: true, chaos: 50 })
    expect(p.drop?.chase.map(x => x.name)).toEqual(['Rite of Passage'])
    // The list is what decides, not the price: an empty one has no chases.
    const none = lookups2({ exalt: 1, item: () => null, unique: n => UNIQUE_EX[n] ?? null, uniquesOn: b => own.bases?.().get(b) ?? [], restricted, mythic: new Set() })
    expect(none.loot(UNIQUE, 'Heavy Belt')!.drop?.chase).toEqual([])
    expect(none.loot(UNIQUE, 'Golden Charm')!.drop).toBeUndefined()
  })

  it('counts a boss unique you ticked, and leaves out one you unticked', () => {
    const l = lookups2({
      exalt: 1,
      item: () => null,
      unique: n => UNIQUE_EX[n] ?? null,
      uniquesOn: b => own.bases?.().get(b) ?? [],
      restricted,
      bossIn: new Set(['Veilpiercer']),
      notAvg: new Set(['Blackflame'])
    })
    const p = l.loot(UNIQUE, 'Amethyst Ring')!
    // Original Sin isn't Mythic, so it counts too.
    expect(p.chaos).toBeCloseTo((3 + 400 + 40) / 3)
    expect(p.drop?.uniques.find(u => u.name === 'Blackflame')?.out).toBe(true)
  })

  it('prices a boss-only base by its best unique', () => {
    const p = prices(UNIQUE_EX).loot(UNIQUE, 'Grand Cuisses')!
    expect(p).toMatchObject({ noWorld: true, note: 'Ab Aeterno' })
    expect(p.chaos).toBeCloseTo(25) // A base with no uniques at all isn't a boss base.
    expect(prices(UNIQUE_EX).loot(UNIQUE, 'Not A Base')).toBeNull()
  })

  it('puts PoE 2 unique bases in the PoE 1 sections on the Loot tab', () => {
    const c = compose('3-STRICT', UNIQUE_EX)
    const cat = (base: string) => c.currencyItems.find(i => i.name === base && i.type === 'uniques')?.cat
    expect(cat('Heavy Belt')).toBe('uniqchase')
    expect(cat('Utility Belt')).toBe('uniqchase')
    expect(cat('Golden Charm')).toBe('uniqchase')
    expect(cat('Amethyst Ring')).not.toBe('uniqchase')
    expect(cat('Grand Cuisses')).toBe('uniqboss')
    expect(cat('Amethyst Ring')).toBe('uniqbossmix')
    // Fireflower, picked for its top roll, wins over the boss uniques there.
    expect(cat('Solar Amulet')).toBe('uniqvar')
    const belt = c.currencyItems.find(i => i.name === 'Heavy Belt' && i.type === 'uniques')!
    expect(belt.chase?.map(x => x.name)).toEqual(['Headhunter'])
    expect(validateFilter(c.doc).map(p => p.message)).toEqual([])
  })

  // WOKEPOET-1005: nobody finds a Runeforged or Runemastered base on the
  // ground (crafted2.ts), so a priced unique on one goes to its own section,
  // never Chase or Boss drops, and the plain base keeps its own.
  it('puts uniques on Runeforged and Runemastered bases in their own section, and the filter still validates', () => {
    const on = (base: string) => own.bases?.().get(base) ?? []
    expect(on('Runeforged Fur Plate')).toContain('Blackbraid')
    expect(on('Runemastered Grand Cuisses')).toContain('Ab Aeterno')
    const c = compose('3-STRICT', { ...UNIQUE_EX, Blackbraid: 900 })
    const cat = (base: string) => c.currencyItems.find(i => i.name === base && i.type === 'uniques')?.cat
    expect(cat('Runeforged Fur Plate')).toBe('uniqcraft2')
    expect(cat('Runemastered Grand Cuisses')).toBe('uniqcraft2')
    expect(cat('Grand Cuisses')).toBe('uniqboss')
    expect(cat('Heavy Belt')).toBe('uniqchase')
    const legacy = c.currencyItems.filter(i => /^Legacy of /.test(i.name))
    expect(legacy.length).toBeGreaterThan(60)
    expect(new Set(legacy.map(i => i.cat))).toEqual(new Set(['legacy2']))
    expect(validateFilter(c.doc).map(p => p.message)).toEqual([])
  })
})

describe('PoE 2 levelling: the PoE 1 build template on PoE 2 weapon classes', () => {
  it('knows every weapon class in the PoE 2 item data, and only ones the game knows', () => {
    // Weapons by their tags (a wand is "onehand" only; trap tools are "weapon").
    const OFF_HANDS = new Set(['Buckler', 'Shield', 'Focus', 'Quiver'])
    const cats = new Set(items
      .filter(it => it.namespace === 'ITEM' && (it as { tags?: string[] }).tags?.some(t => t === 'weapon' || t === 'onehand' || t === 'twohand'))
      .map(it => (it as { craftable?: { category?: string } }).craftable?.category)
      .filter((c): c is string => !!c && !OFF_HANDS.has(c)))
    expect(cats.size).toBeGreaterThan(10)
    const missing = [...cats].filter(c => !(CATEGORY_CLASSES2[c] ?? []).every(x => WEAPON_CLASSES2.includes(x)) || !CATEGORY_CLASSES2[c])
    expect(missing).toEqual([])
    expect(WEAPON_CLASSES2).toContain('Traps')
    for (const c of WEAPON_CLASSES2) expect(NAMES.classes.has(c), c).toBe(true)
  })

  const caster = (p: ReturnType<typeof defaultPresets>) => { p.weapons = { on: true, archetype: 'caster', classes: [] } }

  it('hides white and blue weapons of other builds in the campaign, and keeps yours', () => {
    const doc = compose('3-STRICT', {}, caster).doc
    const hide = doc.blocks.find(b => b.type === LV_GEAR_TYPE && b.visibility === 'Hide' && /other builds/.test(b.comment))!
    const classes = hide.conditions.find(c => c.key === 'Class')!.values
    expect(classes).toEqual(expect.arrayContaining(['Crossbows', 'Spears', 'Two Hand Maces', 'Quivers']))
    expect(classes).not.toContain('Wands')
    // PoE 1's classes never go in a PoE 2 filter.
    expect(classes).not.toContain('Claws')
    expect(hide.conditions.find(c => c.key === 'AreaLevel' && c.op === '<=')?.values).toEqual(['64'])
    // A real PoE 2 magic two-hand mace in Act 2 hides; at a waystone it doesn't meet this rule.
    const mace = matchItem(doc, facts(fixture('poe2/MagicItem.txt'), 20))
    expect([mace.final?.block.type, mace.visibility]).toEqual([LV_GEAR_TYPE, 'Hide'])
    expect(matchItem(doc, facts(fixture('poe2/MagicItem.txt'), 70)).final?.block.type).not.toBe(LV_GEAR_TYPE)
    const wand = matchItem(doc, facts(copy(['Item Class: Wands', 'Rarity: Normal', 'Withered Wand', '--------', 'Item Level: 20']), 20))
    expect(wand.visibility).toBe('Show')
    // A rare for another build shows, dimmed.
    const spear = matchItem(doc, facts(fixture('poe2/RareSpear.txt'), 20))
    expect([spear.final?.block.type, spear.final?.block.tier, spear.visibility]).toEqual([LV_GEAR_TYPE, 's1', 'Show'])
    expect(validateFilter(doc).map(p => p.message)).toEqual([])
  })

  it('never writes a PoE 1 weapon class from a shared custom pick', () => {
    const doc = compose('3-STRICT', {}, p => { p.weapons = { on: true, archetype: 'custom', classes: ['Warstaves', 'Rune Daggers', 'Wands'] } }).doc
    const named = doc.blocks.filter(b => b.type === LV_GEAR_TYPE).flatMap(b => b.conditions.filter(c => c.key === 'Class').flatMap(c => c.values))
    expect(named).not.toContain('Warstaves')
    expect(named).not.toContain('Rune Daggers')
    expect(named.filter(c => !NAMES.classes.has(c))).toEqual([])
  })

  it('writes no PoE 1-only levelling rules (links, socket colours); flasks go by PoE 2 sizes', () => {
    const doc = compose('3-STRICT', {}, caster).doc
    const keys = doc.blocks.filter(b => b.type === LV_GEAR_TYPE).flatMap(b => b.conditions.map(c => c.key))
    for (const k of ['LinkedSockets', 'SocketGroup', 'HasInfluence', 'SynthesisedItem']) expect(keys).not.toContain(k)
    const flasks = doc.blocks.filter(b => b.type === LV_GEAR_TYPE && /Flask/.test(b.comment))
    expect(flasks.length).toBeGreaterThan(0)
    expect(flasks.some(b => /Hybrid|Quicksilver|Tincture/.test(b.comment + JSON.stringify(b.conditions)))).toBe(false)
  })
})

describe('PoE 2 loads the whole filter: no condition it cannot parse', () => {
  // PoE 2 refused the whole file over one PoE 1 abyss-socket rule
  // ("Invalid Socket description AA"), so check every live rule's conditions.
  for (const level of ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']) {
    it(`at ${level}, with uniques priced and every build option on`, () => {
      const doc = compose(level, UNIQUE_EX, p => { p.weapons = { on: true, archetype: 'caster', classes: [] } }).doc
      const bad = doc.blocks.filter(b => !b.disabled)
        .flatMap(b => b.conditions.filter(c => !poe2ConditionOk(c)).map(c => `${b.type}/${b.tier}: ${formatCondition(c)}`))
      expect(bad).toEqual([])
    })
  }
})

describe('keepPoe2Conditions', () => {
  it('drops an always-true PoE 1 condition, turns off rules that need PoE 1 items, keeps PoE 2 rules', () => {
    const doc = parseFilter([
      'Show', '\tRarity Unique', '\tFoulborn False', '\tSetFontSize 40', '',
      'Show', '\tRarity Unique', '\tSockets >= AA', '',
      'Show', '\tRarity Unique', '\tReplica True', '',
      'Show', '\tClass == "Wands"', '\tSockets >= 2', '\tTwiceCorrupted True', ''
    ].join('\n'))
    const shared = doc.blocks[0].conditions
    expect(keepPoe2Conditions(doc)).toBe(3)
    expect(doc.blocks.map(b => !!b.disabled)).toEqual([false, true, true, false])
    expect(doc.blocks[0].conditions.map(c => c.key)).toEqual(['Rarity'])
    expect(shared.map(c => c.key)).toEqual(['Rarity', 'Foulborn'])
  })
})

describe('PoE 2 sections come from its own item classes and poe.ninja categories', () => {
  const GEAR = new Set(['Amulet', 'Ring', 'Belt', 'Body Armour', 'Boots', 'Gloves', 'Helmet', 'Buckler', 'Shield', 'Focus', 'Quiver',
    'Bow', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Sceptre', 'Spear', 'Staff', 'Talisman',
    'TrapTool', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Wand', 'Warstaff'])
  // Gear has its own rules; waystones the tier rules; gems with skills in
  // them, quest items and Prospero's Coin aren't loot rows. Charms and
  // flasks stay with the filter's own rules (by quality and area).
  const NOT_ROWS = new Set(['Map', 'QuestItem', 'Support Skill Gem', 'Active Skill Gem', 'MetaSkillGem', 'AssassinCoin', 'Charm', 'Flask'])
  const loot = () => items.filter(it => it.namespace === 'ITEM' && it.craftable?.category && !GEAR.has(it.craftable.category) && !NOT_ROWS.has(it.craftable.category) && !/^\[DNT\]/.test(it.name))

  it('gives every PoE 2 loot item class a section', () => {
    const missing = [...new Set(loot().filter(it => category2(it.craftable!.category!, it.name) == null).map(it => it.craftable!.category!))]
    expect(missing).toEqual([])
  })

  it('sorts poe.ninja\'s PoE 2 pages into their own sections, with little left in Other', () => {
    const at = (name: string) => { const it = items.find(i => i.namespace === 'ITEM' && i.name === name)!; return category2(it.craftable!.category!, name) }
    expect(at('Greater Orb of Augmentation')).toBe('orbs2')
    expect(at('Mirror of Kalandra')).toBe('orbs2')
    expect(at('Liquid Despair')).toBe('emotions2')
    expect(at('Liquid Verisium')).toBe('verisium2')
    expect(at('Sanguar Thread')).toBe('forge2')
    expect(at('Bloodvial of Komaki')).toBe('forge2')
    expect(at('Sovereign Alloy')).toBe('alloys2')
    expect(at('Thaumaturgic Flux (Level 12)')).toBe('alloys2')
    expect(at('Black Scythe Artifact')).toBe('exped2')
    expect(at('Adept Rune')).toBe('runes2')
    expect(at("Atziri's Soul Core of Alacrity")).toBe('cores2')
    expect(at('Bear Idol')).toBe('idols2')
    expect(at('Uncut Spirit Gem (Level 10)')).toBe('gemspirit2')
    expect(at('Sapphire')).toBe('jewels2')
    expect(at('Urn Relic')).toBe('relics2')
    const other = loot().filter(it => it.craftable!.category === 'Currency' && category2('Currency', it.name) === 'currother2')
    expect(other.length).toBeLessThan(30)
  })

  it('every section a PoE 2 row lands in is a real section on its page, and its class is one PoE 2 knows', () => {
    const rows = listRows2(items)
    const ids = new Set(ALL_CATEGORIES.map(c => c.id))
    expect(rows.map(r => r[2].slice(4)).filter(id => !ids.has(id))).toEqual([])
    expect([...new Set(rows.flatMap(r => r[1].split('|')))].filter(c => !NAMES.classes.has(c))).toEqual([])
    // Jewels come from JEWEL_ROWS2 (rows by rarity and corruption), not one row per base.
    expect(new Set(rows.map(r => kindOf(r[2].slice(4))))).toEqual(new Set(['currency', 'fragments', 'gems', 'league']))
  })

  it('writes uncut gems, jewels and relics into the PoE 2 filter, and every rule still parses', () => {
    const doc = compose('3-STRICT').doc
    const live = doc.blocks.filter(b => !b.disabled)
    const named = (cls: string) => live.some(b => b.conditions.some(c => c.key === 'Class' && c.values.includes(cls)))
    for (const cls of ['Uncut Skill Gems', 'Uncut Support Gems', 'Jewels', 'Relics']) expect(named(cls), cls).toBe(true)
    expect(validateFilter(doc).map(p => p.message)).toEqual([])
  })

  it('never hides a charm or flask in the campaign with the loot rules', () => {
    for (const level of ['1-REGULAR', '3-STRICT', '5-UBER-STRICT']) {
      const doc = compose(level).doc
      const charm = matchItem(doc, facts(fixture('poe2/CharmQuality.txt'), 10))
      expect([level, charm.final?.block.type === CURRENCY_TYPE && charm.visibility === 'Hide']).toEqual([level, false])
      const flask = matchItem(doc, facts(copy(['Item Class: Life Flasks', 'Rarity: Normal', 'Lesser Life Flask', '--------', 'Item Level: 5']), 5))
      expect([level, flask.visibility]).toEqual([level, 'Show'])
    }
  })
})

describe('no PoE 2 drop falls to the unknown look', () => {
  // A white Pathfinder Coat in Act 2 showed magenta: plain gear below
  // waystones had no rule. Every base the game drops, at each rarity, in
  // the campaign and in maps, must meet a real rule.
  it('every gear and flask base, normal, magic and rare, in Act 2 and at a waystone', () => {
    const bases = items.filter(it => it.namespace === 'ITEM' && !/^\[DNT\]/.test(it.name))
      .map(it => ({ name: it.name, cls: gearClassOf(it.craftable?.category, it.name, (it as { tags?: string[] }).tags ?? []) }))
      .filter((b): b is { name: string, cls: string } => b.cls != null)
    expect(bases.length).toBeGreaterThan(1000)
    for (const level of ['1-REGULAR', '3-STRICT']) {
      const doc = compose(level).doc
      const unknown: string[] = []
      for (const b of bases) {
        // Flasks don't roll rare in PoE 2.
        for (const rarity of /Flasks$/.test(b.cls) ? ['Normal', 'Magic'] : ['Normal', 'Magic', 'Rare']) {
          for (const area of [20, 70]) {
            const m = matchItem(doc, facts(copy([`Item Class: ${b.cls}`, `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Grim Song'] : []), b.name, '--------', `Item Level: ${area}`]), area))
            if (m.final?.block.tier === 'unknown') unknown.push(`${level} ${rarity} ${b.name} (${b.cls}) @${area}`)
          }
        }
      }
      expect(unknown.slice(0, 10)).toEqual([])
    }
  })
  it('every currency, fragment, gem, jewel and relic row item, in Act 2 and at a waystone', () => {
    const doc = compose('3-STRICT').doc
    const unknown = listRows2(items).flatMap(([name, all]) => all.split('|').map(cls => [name, cls])).flatMap(([name, cls]) => [20, 70]
      .filter(area => matchItem(doc, facts(copy([`Item Class: ${cls}`, 'Rarity: Normal', name, '--------', `Item Level: ${area}`]), area)).final?.block.tier === 'unknown')
      .map(area => `${name} (${cls}) @${area}`))
    expect(unknown.slice(0, 10)).toEqual([])
  })
  it('quest items show in quest green, in the campaign and at a waystone', () => {
    const doc = compose('5-UBER-STRICT').doc
    for (const area of [20, 70]) {
      for (const [cls, name] of [['Quest Items', 'Kabala Clan Relic'], ['Quest Items', 'Book of Specialisation'], ['Instance Local Items', 'Book of Specialisation']]) {
        const m = matchItem(doc, facts(copy([`Item Class: ${cls}`, 'Rarity: Normal', name, '--------']), area))
        expect([name, m.final?.block.tier, m.visibility]).toEqual([name, 'questitems', 'Show'])
      }
    }
  })
  it('Brazier Trap and Iron Greaves in Act 2 meet a real rule', () => {
    const doc = compose('3-STRICT').doc
    // The Medium Mana Flask in Act 1 (area 5): the newest flask size. By area
    // 20 two newer sizes drop and the levelling rules hide it, as in PoE 1.
    for (const [cls, name, area] of [['Traps', 'Brazier Trap', 20], ['Boots', 'Iron Greaves', 20], ['Mana Flasks', 'Medium Mana Flask', 5]] as const) {
      for (const rarity of ['Normal', 'Magic']) {
        const m = matchItem(doc, facts(copy([`Item Class: ${cls}`, `Rarity: ${rarity}`, name, '--------', 'Item Level: 20']), area))
        expect([name, rarity, m.final?.block.tier === 'unknown', m.visibility]).toEqual([name, rarity, false, 'Show'])
      }
    }
  })
  it('a white Pathfinder Coat in Act 2 shows in plain colours', () => {
    const m = matchItem(compose('3-STRICT').doc, facts(copy(['Item Class: Body Armours', 'Rarity: Normal', 'Pathfinder Coat', '--------', 'Item Level: 22']), 22))
    expect([m.final?.block.tier, m.visibility]).toEqual(['campaigngear', 'Show'])
  })
})
