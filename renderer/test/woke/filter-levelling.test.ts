// Levelling (levelling.ts, Guy's picks 2026-11-28): the Loot tab's rules
// apply everywhere by default, the hideout (area level 60) too, and below
// maps a leveller's supplies, gems and uniques never hide by price.
import { afterAll, beforeAll, describe, it, expect } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { CURRENCY_TYPE, defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { gateConds, isLvDefault, lvAdded, lvConds, lvCurrencyOf, lvGate, lvOn, lvSocketTest, lvSockets, setLvCurrency, setLvEssences, setLvGate, setLvOn, setLvSockets } from '@/web/woke/loot-filter/levelling'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../helpers/poe2/poe2-filter'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'
import { insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { DEF_ALL, DEF_AR, DEF_ES, DEF_EV, LV_GEAR_TYPE, levellingGearBlocks, lvDefences, questlikeBlocks, retireNeverSinkLevelling, setLvDefences } from '@/web/woke/loot-filter/levelling-gear'
import type { Presets } from '@/web/woke/loot-filter/presets'

const SEMI = neverSink('2-SEMI-STRICT')
const PRICES: Record<string, number> = {
  'Divine Orb': 160,
  'Chaos Orb': 1,
  'Orb of Alchemy': 0.3,
  'Orb of Transmutation': 0.05,
  'Scroll of Wisdom': 0.02,
  'Portal Scroll': 0.02,
  'Orb of Augmentation': 0.03,
  'Orb of Scouring': 0.4,
  'Simple Robe': 0.05,
  'Leather Belt': 9000
}
const lookup: PriceLookup = (_g, base) => PRICES[base] != null ? { chaos: PRICES[base], thin: false } : null
const on = (f?: (c: CurrencySettings) => void): CurrencySettings => {
  const c = defaultCurrency()
  c.on = true
  // Price rules alone: no keep-every-currency floor (strictness test picks).
  c.keep = -1
  c.line = 1
  f?.(c)
  return c
}
const pile = (name: string, stackSize: number, areaLevel: number): ItemFacts => ({
  name, baseType: name, itemClass: 'Stackable Currency', stackSize, areaLevel, influences: [], explicitModNames: []
})
const unique = (baseType: string, areaLevel: number): ItemFacts => ({
  name: baseType, baseType, itemClass: 'Body Armours', rarity: 'Unique', areaLevel, influences: [], explicitModNames: [], foulborn: false
} as ItemFacts)
const step = (doc: ReturnType<typeof parseFilter>, f: ItemFacts) => {
  const m = matchItem(doc, f)
  return m.visibility === 'Hide' ? 0 : Number(m.final?.block.tier?.slice(1)) || 0
}

describe('levelling', () => {
  it('reads the gate and the layer switch from catMode, everywhere and on by default', () => {
    const c = defaultCurrency()
    expect(lvGate(c)).toBe(2)
    expect(lvOn(c)).toBe(true)
    expect(gateConds(c)).toEqual([])
    expect(lvConds(c)?.map(x => `${x.key} ${x.op} ${x.values[0]}`)).toEqual(['AreaLevel >= 2', 'AreaLevel <= 67'])
    setLvGate(c, 1)
    expect(gateConds(c).map(x => `${x.op} ${x.values[0]}`)).toEqual(['>= 60'])
    expect(lvConds(c)?.map(x => `${x.op} ${x.values[0]}`)).toEqual(['>= 60', '<= 67'])
    // Before Act 4 is under the hideout: nothing there with this gate.
    expect(lvConds(c, 33)).toBeNull()
    setLvGate(c, 0)
    expect(gateConds(c).map(x => `${x.op} ${x.values[0]}`)).toEqual(['>= 68'])
    expect(lvConds(c)).toBeNull()
    setLvGate(c, 2)
    setLvOn(c, false)
    expect(lvConds(c)).toBeNull()
  })

  it('a currency item can be added to the floor or taken off it', () => {
    const c = defaultCurrency()
    expect(lvCurrencyOf(c, 'Scroll of Wisdom')).toMatchObject({ step: 2 })
    expect(lvCurrencyOf(c, 'Weeping Essence of Greed')).toMatchObject({ step: 2 })
    expect(lvCurrencyOf(c, 'Orb of Scouring')).toBeNull()
    setLvCurrency(c, 'Orb of Scouring', true)
    setLvCurrency(c, 'Scroll of Wisdom', false)
    expect(lvCurrencyOf(c, 'Orb of Scouring')).toMatchObject({ step: 2 })
    expect(lvCurrencyOf(c, 'Scroll of Wisdom')).toBeNull()
    expect(lvAdded(c)).toEqual(['Orb of Scouring'])
    // Back to the list's own choice: the key goes.
    setLvCurrency(c, 'Scroll of Wisdom', true)
    expect(Object.keys(c.catMode)).toEqual(['lv:Orb of Scouring'])
    expect(isLvDefault('Portal Scroll', c)).toBe(true)
  })

  // Bug hunt 13 Dec (L4): with the low essences switched off, adding one by
  // hand took the "list's own choice" path and wrote nothing, so it stayed off.
  for (const [game, essence] of [['poe1', 'Weeping Essence of Greed'], ['poe2', 'Lesser Essence of Battle']] as const) {
    it(`${game}: a low essence added by hand stays on when the essences switch is off`, () => {
      lootGame.value = game
      try {
        const c = defaultCurrency()
        setLvEssences(c, false)
        expect(lvCurrencyOf(c, essence)).toBeNull()
        setLvCurrency(c, essence, true)
        expect(c.catMode).toMatchObject({ [`lv:${essence}`]: 1 })
        expect(lvCurrencyOf(c, essence)).toMatchObject({ step: game === 'poe2' ? 1 : 2 })
        expect(lvAdded(c)).toEqual([essence])
        // Taken off again: back to the switch's choice, the key goes.
        setLvCurrency(c, essence, false)
        expect(Object.keys(c.catMode).filter(k => k.startsWith('lv:'))).toEqual([])
        // Switch on: the list has it, so on writes nothing and off writes 0.
        setLvEssences(c, true)
        setLvCurrency(c, essence, true)
        expect(Object.keys(c.catMode).filter(k => k.startsWith('lv:'))).toEqual([])
        setLvCurrency(c, essence, false)
        expect(c.catMode).toMatchObject({ [`lv:${essence}`]: 0 })
        expect(lvCurrencyOf(c, essence)).toBeNull()
      } finally {
        lootGame.value = 'poe1'
      }
    })
  }

  it('keeps a leveller\'s supplies visible below maps, the hideout too, and hides them by price in maps', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(), lookup)
    for (const name of ['Scroll of Wisdom', 'Portal Scroll', 'Orb of Transmutation', 'Orb of Augmentation']) {
      expect(matchItem(doc, pile(name, 1, 83)).visibility, `${name} in maps`).toBe('Hide')
      for (const area of [2, 40, 60, 67]) {
        expect(matchItem(doc, pile(name, 1, area)).final?.block.type, `${name} at ${area}`).toBe(CURRENCY_TYPE)
        expect(step(doc, pile(name, 1, area)), `${name} at ${area}`).toBe(2)
      }
    }
    // A pile of orbs one step louder; wisdom stays Normal.
    expect(step(doc, pile('Orb of Transmutation', 3, 20))).toBe(3)
    expect(step(doc, pile('Scroll of Wisdom', 10, 20))).toBe(2)
    // Worth more than the floor: its own step.
    expect(step(doc, pile('Divine Orb', 1, 20))).toBe(step(doc, pile('Divine Orb', 1, 83)))
    expect(step(doc, pile('Divine Orb', 1, 20))).toBeGreaterThan(2)
    // Not on the list: the price decides, levelling too.
    expect(matchItem(doc, pile('Orb of Scouring', 1, 20)).visibility).toBe('Hide')
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
  })

  it('an item taken off the floor hides by price while levelling; one added shows', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(c => { setLvCurrency(c, 'Scroll of Wisdom', false); setLvCurrency(c, 'Orb of Scouring', true) }), lookup)
    expect(matchItem(doc, pile('Scroll of Wisdom', 1, 20)).visibility).toBe('Hide')
    expect(step(doc, pile('Orb of Scouring', 1, 20))).toBe(2)
  })

  it('from the hideout: the hideout gets the Loot looks, Act 1 stays NeverSink\'s', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(c => setLvGate(c, 1)), lookup)
    expect(step(doc, pile('Portal Scroll', 1, 60))).toBe(2)
    expect(matchItem(doc, pile('Chaos Orb', 1, 60)).final?.block.type).toBe(CURRENCY_TYPE)
    expect(matchItem(doc, pile('Chaos Orb', 1, 20)).final?.block.type).not.toBe(CURRENCY_TYPE)
  })

  it('maps only: below area level 68 NeverSink decides, as before', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(c => setLvGate(c, 0)), lookup)
    for (const area of [20, 60]) expect(matchItem(doc, pile('Chaos Orb', 1, area)).final?.block.type).not.toBe(CURRENCY_TYPE)
    expect(doc.blocks.some(b => b.comment.includes('levelling:'))).toBe(false)
  })

  it('every unique shows at least Normal below maps; in maps a cheap one hides', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(), lookup)
    expect(matchItem(doc, unique('Simple Robe', 83)).visibility).toBe('Hide')
    expect(step(doc, unique('Simple Robe', 20))).toBe(2)
    expect(step(doc, unique('Simple Robe', 60))).toBe(2)
    // A valuable one keeps its own, louder step.
    expect(step(doc, { ...unique('Leather Belt', 20), itemClass: 'Belts' })).toBeGreaterThan(2)
  })

  it('the layer off: below maps prices alone decide', () => {
    const doc = parseFilter(SEMI)
    applyCurrency(doc, on(c => setLvOn(c, false)), lookup)
    expect(matchItem(doc, pile('Portal Scroll', 1, 20)).visibility).toBe('Hide')
    expect(matchItem(doc, unique('Simple Robe', 20)).visibility).toBe('Hide')
  })
})

describe('levelling gear', () => {
  beforeAll(() => loadGameData(), 60_000)
  const gearDoc = (f?: (c: CurrencySettings) => void, archetype: Presets['weapons']['archetype'] = 'caster') => {
    const doc = parseFilter(SEMI)
    const cfg = on(f)
    applyCurrency(doc, cfg, lookup)
    insertBuildBlocks(doc, levellingGearBlocks(cfg, { on: false, archetype, classes: [] }, null))
    return doc
  }
  const gear = (itemClass: string, baseType: string, rarity: string, areaLevel: number, more: Partial<ItemFacts> = {}): ItemFacts => ({
    name: baseType, baseType, itemClass, rarity, areaLevel, itemLevel: areaLevel, influences: [], explicitModNames: [], identified: true, ...more
  } as ItemFacts)
  const lv = (doc: ReturnType<typeof parseFilter>, f: ItemFacts) => {
    const m = matchItem(doc, f)
    return m.final?.block.type === LV_GEAR_TYPE ? (m.visibility === 'Hide' ? 0 : Number(m.final.block.tier?.slice(1))) : null
  }

  it('links: 3-links until Act 3, 4-links until maps, 5-links loud', () => {
    const doc = gearDoc()
    const wand = (area: number, groups: string[]) => gear('Wands', 'Driftwood Wand', 'Normal', area, { socketGroups: groups, dropLevel: 1, width: 1, height: 3 })
    expect(lv(doc, wand(20, ['RRB']))).toBe(2)
    expect(lv(doc, wand(40, ['RRB']))).not.toBe(2)
    expect(lv(doc, wand(50, ['RRBB']))).toBe(3)
    expect(lv(doc, wand(50, ['RRBBG']))).toBe(4)
    expect(lv(doc, wand(70, ['RRBB']))).toBeNull()
  })

  it('movement speed boots: 10 to 15% until Act 5, 20%+ until maps', () => {
    const doc = gearDoc()
    const boots = (area: number, mod: string) => gear('Boots', 'Leather Boots', 'Magic', area, { explicitModNames: [mod], dropLevel: 1, width: 2, height: 2 })
    expect(lv(doc, boots(30, "Runner's"))).toBe(3)
    expect(lv(doc, boots(50, "Runner's"))).not.toBe(3)
    expect(lv(doc, boots(50, "Stallion's"))).toBe(3)
  })

  it('weapons of your type on a new base show; other types hide', () => {
    const doc = gearDoc()
    expect(lv(doc, gear('Wands', 'Driftwood Wand', 'Normal', 3, { dropLevel: 1, width: 1, height: 3 }))).toBe(2)
    expect(lv(doc, gear('Wands', 'Driftwood Wand', 'Normal', 30, { dropLevel: 1, width: 1, height: 3 }))).toBeNull()
    expect(lv(doc, gear('Wands', 'Carved Wand', 'Magic', 30, { dropLevel: 27, width: 1, height: 3 }))).toBe(2)
    expect(lv(doc, gear('Two Hand Axes', 'Stone Axe', 'Normal', 30, { dropLevel: 30, width: 2, height: 4 }))).toBe(0)
    // Bows have quivers; casters don't.
    expect(lv(doc, gear('Quivers', 'Serrated Arrow Quiver', 'Normal', 30, { dropLevel: 30, width: 2, height: 3 }))).toBe(0)
    const bow = gearDoc(undefined, 'bow')
    expect(lv(bow, gear('Bows', 'Recurve Bow', 'Normal', 20, { dropLevel: 18, width: 2, height: 4 }))).toBe(2)
    expect(lv(bow, gear('Wands', 'Carved Wand', 'Magic', 30, { dropLevel: 27, width: 1, height: 3 }))).toBe(0)
  })

  it('rares: every one until Act 3, then recent bases louder; big ones quieter; boots and jewellery always', () => {
    const doc = gearDoc()
    const helm = (area: number, dropLevel: number) => gear('Helmets', 'Vine Circlet', 'Rare', area, { dropLevel, width: 2, height: 2 })
    expect(lv(doc, helm(20, 5))).toBe(2)
    expect(lv(doc, helm(50, 45))).toBe(2)
    expect(lv(doc, helm(50, 5))).toBe(1)
    expect(lv(doc, gear('Body Armours', 'Simple Robe', 'Rare', 20, { dropLevel: 1, width: 2, height: 3 }))).toBe(1)
    expect(lv(doc, gear('Rings', 'Iron Ring', 'Rare', 60, { dropLevel: 1, width: 1, height: 1 }))).toBe(2)
    expect(lv(doc, gear('Two Hand Axes', 'Stone Axe', 'Rare', 20, { dropLevel: 1, width: 2, height: 4 }))).toBe(1)
  })

  it('armour in other defences: rares dimmed after Act 3, whites hidden after Act 1', () => {
    const doc = gearDoc()
    // A caster keeps energy shield; Iron Hat is armour.
    expect(lv(doc, gear('Helmets', 'Iron Hat', 'Rare', 50, { dropLevel: 1, width: 2, height: 2 }))).toBe(1)
    expect(lv(doc, gear('Helmets', 'Iron Hat', 'Normal', 30, { dropLevel: 1, width: 2, height: 2 }))).toBe(0)
    expect(lv(doc, gear('Helmets', 'Iron Hat', 'Normal', 5, { dropLevel: 1, width: 2, height: 2 }))).not.toBe(0)
    // Your own defences pick: armour kept.
    const ar = gearDoc(c => setLvDefences(c, DEF_AR | DEF_ES))
    expect(lv(ar, gear('Helmets', 'Iron Hat', 'Normal', 30, { dropLevel: 1, width: 2, height: 2 }))).not.toBe(0)
  })

  it('exotic bases (base ranks x1, x2) never hide for other builds or defences', () => {
    const doc = gearDoc()
    expect(lv(doc, gear('Two Hand Axes', 'Psychotic Axe', 'Normal', 45, { dropLevel: 45, width: 2, height: 4 }))).not.toBe(0)
    expect(lv(doc, gear('Boots', 'Basemetal Treads', 'Magic', 45, { dropLevel: 45, width: 2, height: 2 }))).not.toBe(0)
    expect(lv(doc, gear('Two Hand Axes', 'Stone Axe', 'Normal', 45, { dropLevel: 30, width: 2, height: 4 }))).toBe(0)
  })

  it('jewellery: every white and blue until Act 2, useful bases until Act 6', () => {
    const doc = gearDoc()
    expect(lv(doc, gear('Rings', 'Iron Ring', 'Normal', 10, { dropLevel: 1, width: 1, height: 1 }))).toBe(2)
    expect(lv(doc, gear('Rings', 'Iron Ring', 'Normal', 30, { dropLevel: 1, width: 1, height: 1 }))).toBeNull()
    expect(lv(doc, gear('Rings', 'Ruby Ring', 'Magic', 50, { dropLevel: 1, width: 1, height: 1 }))).toBe(2)
  })

  it('writes a valid filter, and nothing with the layer off or maps only', () => {
    const doc = gearDoc()
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
    expect(levellingGearBlocks(on(c => setLvOn(c, false)), { on: false, archetype: 'auto', classes: [] }, null)).toEqual([])
    expect(levellingGearBlocks(on(c => setLvGate(c, 0)), { on: false, archetype: 'auto', classes: [] }, null)).toEqual([])
    // Template defaults and picks.
    expect(lvDefences(defaultCurrency(), { on: false, archetype: 'bow', classes: [] })).toBe(DEF_EV)
    expect(lvDefences(defaultCurrency(), { on: false, archetype: 'auto', classes: [] })).toBe(DEF_ALL)
  })
})

describe('levelling flasks', () => {
  beforeAll(() => loadGameData(), 60_000)
  const doc = (() => {
    const d = parseFilter(SEMI)
    const cfg = on()
    applyCurrency(d, cfg, lookup)
    insertBuildBlocks(d, levellingGearBlocks(cfg, { on: false, archetype: 'auto', classes: [] }, null))
    return d
  })()
  const flask = (itemClass: string, baseType: string, areaLevel: number, quality = 0): ItemFacts => ({
    name: baseType, baseType, itemClass, rarity: 'Normal', areaLevel, itemLevel: areaLevel, quality, influences: [], explicitModNames: [], width: 1, height: 2
  } as ItemFacts)
  const lvStep = (f: ItemFacts) => {
    const m = matchItem(doc, f)
    return m.final?.block.type === LV_GEAR_TYPE ? (m.visibility === 'Hide' ? 0 : Number(m.final.block.tier?.slice(1))) : null
  }

  it('two newest sizes show, the newest louder; older ones without quality hide', () => {
    // Area 20: Grand (18) is newest, Greater (12) second, Large (6) old.
    expect(lvStep(flask('Life Flasks', 'Grand Life Flask', 20))).toBe(3)
    expect(lvStep(flask('Life Flasks', 'Greater Life Flask', 20))).toBe(2)
    expect(lvStep(flask('Life Flasks', 'Large Life Flask', 20))).toBe(0)
    expect(lvStep(flask('Life Flasks', 'Large Life Flask', 20, 10))).toBeNull()
    expect(lvStep(flask('Mana Flasks', 'Eternal Mana Flask', 66))).toBe(3)
    expect(lvStep(flask('Hybrid Flasks', 'Medium Hybrid Flask', 25))).toBe(3)
    expect(lvStep(flask('Life Flasks', 'Grand Life Flask', 70))).toBeNull()
  })

  // Guy 2026-12-14: the gear's white hexagon on a flask was loud and read as
  // gear; flasks get a small grey raindrop and no sound (picks B, B).
  it('a loud levelling flask gets the small grey raindrop and no sound, never the gear hexagon', () => {
    const sound = (f: ItemFacts) => matchItem(doc, f).final?.block.actions.some(x => x.key === 'PlayAlertSound')
    expect(sound(flask('Life Flasks', 'Grand Life Flask', 20))).toBe(false)
    expect(sound(flask('Utility Flasks', 'Quicksilver Flask', 30))).toBe(false)
    const icon = (f: ItemFacts) => matchItem(doc, f).final?.block.actions.find(x => x.key === 'MinimapIcon')?.args
    expect(icon(flask('Life Flasks', 'Grand Life Flask', 20))).toEqual(['2', 'Grey', 'Raindrop'])
    expect(icon(flask('Mana Flasks', 'Eternal Mana Flask', 66))).toEqual(['2', 'Grey', 'Raindrop'])
    expect(icon(flask('Utility Flasks', 'Quicksilver Flask', 30))).toEqual(['2', 'Grey', 'Raindrop'])
    const flaskIcons = doc.blocks.filter(b => b.kind === 'block' && b.type === LV_GEAR_TYPE && b.conditions.some(c => c.key === 'Class' && c.values.some(v => /Flasks|Tinctures/.test(v))))
      .flatMap(b => b.kind === 'block' ? b.actions.filter(x => x.key === 'MinimapIcon').map(x => x.args[2]) : [])
    expect(flaskIcons.length).toBeGreaterThan(0)
    expect(new Set(flaskIcons)).toEqual(new Set(['Raindrop']))
  })

  it('utility flasks until maps, Quicksilver louder', () => {
    expect(lvStep(flask('Utility Flasks', 'Quicksilver Flask', 30))).toBe(3)
    expect(lvStep(flask('Utility Flasks', 'Ruby Flask', 30))).toBe(2)
    expect(lvStep(flask('Utility Flasks', 'Ruby Flask', 70))).toBeNull()
  })
})

describe('NeverSink levelling retired, quest-like items', () => {
  beforeAll(() => loadGameData(), 60_000)
  const build = (f?: (c: CurrencySettings) => void) => {
    const d = parseFilter(SEMI)
    const cfg = on(f)
    applyCurrency(d, cfg, lookup)
    const n = retireNeverSinkLevelling(d, cfg)
    insertBuildBlocks(d, [...questlikeBlocks(), ...levellingGearBlocks(cfg, { on: false, archetype: 'caster', classes: [] }, null)])
    return { d, n }
  }
  const item = (itemClass: string, baseType: string, rarity: string, areaLevel: number, more: Partial<ItemFacts> = {}): ItemFacts => ({
    name: baseType, baseType, itemClass, rarity, areaLevel, itemLevel: areaLevel, influences: [], explicitModNames: [], identified: true, ...more
  } as ItemFacts)

  it('turns NeverSink\'s levelling sections off, but keeps its last layers', () => {
    const { d, n } = build()
    expect(n).toBeGreaterThan(100)
    const ns = d.blocks.filter(b => !b.added && /Leveling - /.test(b.section))
    expect(ns.some(b => !b.disabled && /Hide All known/i.test(b.subsection))).toBe(true)
    expect(ns.filter(b => !b.disabled && !/Hide All known|Show All unknown/i.test(b.subsection))).toEqual([])
    expect(validateFilter(parseFilter(serializeFilter(d))).map(p => p.message)).toEqual([])
  })

  it('what our rules don\'t show below maps hides; your Act 1 armour shows', () => {
    const { d } = build()
    // An old energy shield helmet in Act 6 hides; a new one shows Small.
    expect(matchItem(d, item('Helmets', 'Vine Circlet', 'Normal', 50, { dropLevel: 1, width: 2, height: 2 })).visibility).toBe('Hide')
    expect(matchItem(d, item('Helmets', 'Vine Circlet', 'Normal', 50, { dropLevel: 48, width: 2, height: 2 })).final?.block.type).toBe(LV_GEAR_TYPE)
    expect(matchItem(d, item('Body Armours', 'Plate Vest', 'Normal', 5, { dropLevel: 1, width: 2, height: 3 })).visibility).toBe('Show')
  })

  it('from the hideout: NeverSink keeps acts 1 to 8', () => {
    const { d, n } = build(c => setLvGate(c, 1))
    expect(n).toBeGreaterThan(100)
    const kept = d.blocks.filter(b => !b.added && !b.disabled && /Leveling - Rules/.test(b.section))
    expect(kept.length).toBeGreaterThan(10)
    expect(kept.every(b => b.conditions.some(x => x.key === 'AreaLevel' && x.op === '<' && x.values[0] === '60'))).toBe(true)
    expect(build(c => setLvGate(c, 0)).n).toBe(0)
    expect(build(c => setLvOn(c, false)).n).toBe(0)
  })

  it('quest-like items are green with the moon icon everywhere', () => {
    const { d } = build()
    for (const area of [10, 80]) {
      const m = matchItem(d, item('Labyrinth Trinkets', 'Dummy', 'Normal', area))
      expect(m.final?.block.actions.find(x => x.key === 'MinimapIcon')?.args).toEqual(['0', 'Green', 'Moon'])
    }
  })
})

describe('soul cores and runes switch in PoE 1', () => {
  it('poe1: the switch changes nothing', () => {
    const plain = parseFilter(SEMI)
    applyCurrency(plain, on(), lookup)
    const off = parseFilter(SEMI)
    applyCurrency(off, on(c => setLvSockets(c, false)), lookup)
    expect(serializeFilter(off)).toBe(serializeFilter(plain))
    const c = defaultCurrency()
    setLvCurrency(c, 'Scroll of Wisdom', false)
    setLvSockets(c, true)
    expect(c.catMode).toMatchObject({ 'lv:Scroll of Wisdom': 0 })
    expect(lvSocketTest('Lesser Iron Rune')).toBe(false)
  })
})

// Bug hunt 13 Dec, pick A (lv-cores): PoE 2's soul cores and runes are
// levelling defaults (#1512) but the Levelling page had no row for them, so
// one taken off on its Alt+F card could only come back from that card. The
// page's "Soul cores and runes" switch (PoE 2 only, on by default) decides
// them all and drops their own `lv:` keys.
describe('soul cores and runes switch', () => {
  beforeAll(setupPoe2Filter, 60000)
  afterAll(teardownPoe2Filter)
  const aug = (n: string) => ['Item Class: Augment', 'Rarity: Currency', n, '--------', 'Stack Size: 1/10']
  const CORES = ['Soul Core of Opiloti', 'Lesser Iron Rune', 'Lesser Mind Rune']
  const levelling = (p: (c: CurrencySettings) => void = () => {}) => {
    const doc = poe2Filter('5-UBER-STRICT', x => p(x.currency))
    return (n: string, area = 30) => verdict(doc, aug(n), area)
  }

  it('poe2: on by default, each soul core and rune keeps its levelling floor', () => {
    lootGame.value = 'poe2'
    const c = defaultCurrency()
    expect(lvSockets(c)).toBe(true)
    const at = levelling()
    for (const n of CORES) {
      expect(isLvDefault(n, c), n).toBe(true)
      // At least Small; one worth currency's Normal (0.25c) shows Normal.
      expect(at(n), n).toMatchObject({ visibility: 'Show' })
      expect(['s1', 's2'], n).toContain(at(n).tier)
      // One with no price now or last league shows from its own row first (Guy 18 Dec).
      expect(at(n).note, n).toMatch(/levelling|^(small|normal): (runes2|cores2)$/)
    }
  })

  it('poe2: switched off, no soul core or rune gets the levelling floor; one added by hand still does', () => {
    lootGame.value = 'poe2'
    const at = levelling(c => setLvSockets(c, false))
    for (const n of CORES) expect(at(n).note, n).not.toMatch(/levelling/)
    const c = defaultCurrency()
    setLvSockets(c, false)
    expect(c.catMode).toMatchObject({ lvsock: 0 })
    for (const n of CORES) expect(lvCurrencyOf(c, n), n).toBeNull()
    // Added by hand with the switch off: writes its own key and shows.
    setLvCurrency(c, 'Lesser Iron Rune', true)
    expect(c.catMode).toMatchObject({ 'lv:Lesser Iron Rune': 1 })
    expect(lvCurrencyOf(c, 'Lesser Iron Rune')).toMatchObject({ step: 1 })
  })

  it('poe2: one taken off on its Alt+F card comes back when the switch is turned on again', () => {
    lootGame.value = 'poe2'
    const c = defaultCurrency()
    setLvCurrency(c, 'Lesser Iron Rune', false)
    setLvCurrency(c, 'Scroll of Wisdom', true)
    expect(lvCurrencyOf(c, 'Lesser Iron Rune')).toBeNull()
    // The page shows the switch on; switching it off and on clears the card's key.
    setLvSockets(c, false)
    setLvSockets(c, true)
    expect(Object.keys(c.catMode).filter(k => k.startsWith('lv:') || k === 'lvsock')).toEqual(['lv:Scroll of Wisdom'])
    expect(lvCurrencyOf(c, 'Lesser Iron Rune')).toMatchObject({ step: 1 })
    const at = levelling(x => { setLvCurrency(x, 'Lesser Iron Rune', false); setLvSockets(x, false); setLvSockets(x, true) })
    // Back on: its levelling floor, or louder when it's worth currency's Normal.
    expect(at('Lesser Iron Rune').note).toMatch(/levelling|^normal: runes2$/)
  })
})

// Guy 2026-12-14: in PoE 2 an Orb of Transmutation showed in Normal's tan
// label, the same step and look as a Chaos Orb. The levelling floor (PoE 1's
// Normal, 3+ Decent) was ported as is; PoE 2's cheap orbs are worth a few
// hundredths of an Exalted Orb, so their floor is Small and only their price
// makes them louder. PoE 1 keeps Normal.
describe('PoE 2 levelling floor is Small', () => {
  beforeAll(setupPoe2Filter, 60000)
  afterAll(teardownPoe2Filter)
  const cur = (n: string, stack = 1) => ['Item Class: Stackable Currency', 'Rarity: Currency', n, '--------', `Stack Size: ${stack}/40`]
  const CHEAP = ['Orb of Transmutation', 'Orb of Augmentation', 'Regal Orb', "Lesser Jeweller's Orb", "Arcanist's Etcher"]
  const step = (v: { visibility: string, tier?: string | null }) => v.visibility === 'Hide' ? 0 : Number(v.tier?.slice(1)) || 0

  it('poe2: cheap orbs show Small while levelling, one or a pile, at every level', () => {
    for (const level of ['1-SOFT', '2-SEMI-STRICT', '3-STRICT', '5-UBER-STRICT']) {
      const doc = poe2Filter(level)
      for (const n of CHEAP) {
        // One Orb of Transmutation or Augmentation: Small, never hidden and
        // never louder (worth a few hundredths of an Exalted Orb).
        if (/Transmutation|Augmentation/.test(n)) expect(verdict(doc, cur(n), 30), `${level} ${n}`).toMatchObject({ visibility: 'Show', tier: 's1' })
        // Any of them, one or a pile: at least Small; louder only by its
        // price, never by the levelling floor (it was Normal, 3+ Decent).
        for (const stack of [1, 3, 5]) {
          const v = verdict(doc, cur(n, stack), 30)
          expect(step(v), `${level} ${n} x${stack}`).toBeGreaterThanOrEqual(1)
          if (step(v) > 1) expect(v.note, `${level} ${n} x${stack}`).not.toMatch(/levelling/)
        }
      }
    }
  })

  it('poe2: a Chaos Orb stays louder than an Orb of Transmutation', () => {
    const doc = poe2Filter('2-SEMI-STRICT')
    expect(step(verdict(doc, cur('Chaos Orb'), 30))).toBeGreaterThan(step(verdict(doc, cur('Orb of Transmutation'), 30)))
  })

  it('poe2: the floor and an Alt+F add are Small; poe1 keeps Normal', () => {
    lootGame.value = 'poe2'
    const c = defaultCurrency()
    for (const n of CHEAP) expect(lvCurrencyOf(c, n), n).toEqual({ name: n, step: 1 })
    setLvCurrency(c, 'Vaal Orb', true)
    expect(lvCurrencyOf(c, 'Vaal Orb')).toMatchObject({ step: 1 })
    lootGame.value = 'poe1'
    const c1 = defaultCurrency()
    expect(lvCurrencyOf(c1, 'Orb of Transmutation')).toEqual({ name: 'Orb of Transmutation', step: 2, stack: 3 })
    setLvCurrency(c1, 'Orb of Scouring', true)
    expect(lvCurrencyOf(c1, 'Orb of Scouring')).toMatchObject({ step: 2 })
    lootGame.value = 'poe2'
  })
})
