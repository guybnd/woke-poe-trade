// PoE 2 parity with PoE 1's loot filter (WOKEPOET-952, the parity table Guy
// picked on 2026-12-12): each ported rule, on real PoE 2 items.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { DEF_ALL, LV_FLASK_SIZES2, LV_JEWELLERY_BASES2, setLvDefences } from '@/web/woke/loot-filter/levelling-gear'
import { LV_CURRENCY2 } from '@/web/woke/loot-filter/levelling'
import { baseInfo } from '@/web/woke/loot-filter/gear-bases'
import { WEIGHT_TYPE } from '@/web/woke/loot-filter/weight-settings'
import { CHARM_BASES, LIFE_MANA_BASES } from '@/web/woke/loot-filter/flask-weights'
import { poe2ConditionOk } from '@/web/woke/loot-filter/game-conditions'
import { baseRankTable } from '@/web/woke/loot-filter/base-ranks'
import { gearDrops2, realPile2, stepCounts, stepPile } from '@/web/woke/loot-filter/step-pile'
import { runDrops } from '@/web/woke/loot-filter/shower'
import { NAMES, drop, poe2, poe2Composed, poe2Filter, type Presets, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'
import { matchItem } from '@/web/woke/loot-filter/match'
import { safetyNet2 } from '@/web/woke/loot-filter/poe2/safety2'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import { parseFilter } from '@/web/woke/loot-filter/parse'

const DROPS = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/base-drops.json'), 'utf8')).drops as Record<string, number>

beforeAll(setupPoe2Filter, 60000)
afterAll(teardownPoe2Filter)

const gear = (cls: string, rarity: string, name: string, mods: string[] = []) => [`Item Class: ${cls}`, `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Grim Song'] : []), name, '--------', 'Item Level: 30', ...(mods.length ? ['--------', ...mods] : [])]
const stack = (name: string) => ['Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/40']

// Guy 2026-12-12, on nine flat Small jewel rows: "this seems awfully
// simplified too". Rows by rarity, Time-Lost and corruption, as PoE 1's.
describe('jewels in PoE 2', () => {
  const jewel = (rarity: string, base: string, extra: string[] = []) => ['Item Class: Jewels', `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Grim Eye'] : []), base, '--------', 'Item Level: 75', ...extra]
  it('a row per rarity, Time-Lost and corruption, each at its step', () => {
    const doc = poe2Filter('3-STRICT')
    const at = (lines: string[], area = 70) => verdict(doc, lines, area)
    expect(at(jewel('Rare', 'Sapphire'))).toMatchObject({ visibility: 'Show', tier: 's2' })
    expect(at(jewel('Magic', 'Sapphire'))).toMatchObject({ visibility: 'Show', tier: 's1' })
    expect(at(jewel('Magic', 'Ruby'), 30)).toMatchObject({ visibility: 'Show', tier: 's2' })
    expect(at(jewel('Rare', 'Time-Lost Ruby'))).toMatchObject({ visibility: 'Show', tier: 's3' })
    expect(at(jewel('Magic', 'Time-Lost Emerald'))).toMatchObject({ visibility: 'Show', tier: 's2' })
    expect(at(jewel('Rare', 'Emerald', ['--------', 'Corrupted']))).toMatchObject({ tier: 's2' })
  })
  it('a magic jewel hides from Uber strict; Time-Lost and rare ones still show', () => {
    const doc = poe2Filter('5-UBER-STRICT')
    expect(verdict(doc, jewel('Magic', 'Sapphire'), 70).visibility).toBe('Hide')
    expect(verdict(doc, jewel('Rare', 'Time-Lost Sapphire'), 70).visibility).toBe('Show')
  })
  it('unique-only bases (Diamond, Time-Lost Diamond, Timeless Jewel) are not jewel rows', () => {
    const doc = poe2Filter('3-STRICT')
    const rows = doc.blocks.filter(b => b.conditions.some(x => x.key === 'Class' && x.values.includes('Jewels')) && /jewels2/.test(b.comment ?? ''))
    expect(rows.length).toBeGreaterThan(4)
    for (const b of rows) {
      const bt = b.conditions.find(x => x.key === 'BaseType')
      for (const n of ['Diamond', 'Time-Lost Diamond', 'Timeless Jewel']) expect(bt?.values ?? []).not.toContain(n)
    }
  })
})

// Guy 2026-12-12: bases new in 1.0 are at least rank 3 until each gets a
// real rank, so nothing hides them by accident.
describe('new 1.0 bases in PoE 2', () => {
  it('an unranked new base is rank 3 (Runeforged and Runemastered are left to their own ranks)', async () => {
    const { baseRankTable } = await import('@/web/woke/loot-filter/base-ranks')
    const t = baseRankTable()
    for (const b of ['Basket Trap', 'Claymore', 'Gladiator Armour']) expect([...t.x1, ...t.x2, ...t.r1, ...t.r2, ...t.r3], b).toContain(b)
    expect(t.r3).not.toContain('Runeforged Adorned Coat')
  })
})

// Guy 2026-12-12: check the other PoE 2 pages against PoE 1. Waystones had
// only a floor and three tier bands, the same at every Strictness.
describe('waystones in PoE 2', () => {
  const way = (t: number, rarity = 'Normal', extra: string[] = []) => ['Item Class: Waystones', `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Dark Path'] : []), `Waystone (Tier ${t})`, '--------', `Waystone Tier: ${t}`, '--------', 'Item Level: 75', ...extra]
  it('an upgrade (tier above the map you are in) shows louder than the same tier at its own level', () => {
    const doc = poe2Filter('3-STRICT')
    expect(verdict(doc, way(12), 72).tier).toBe('mapsup12')
    expect(verdict(doc, way(12), 76).tier).toBe('maps11')
    // One tier under: a T12 is an upgrade in a T11 map (area 75), and louder than its band.
    expect(verdict(doc, way(12), 75).tier).toBe('mapsup12')
    const up = doc.blocks.find(b => b.tier === 'mapsup12')!
    expect(up.actions.some(a => a.key === 'PlayEffect')).toBe(true)
  })
  it('from Uber strict, plain waystones well under your map hide; rares and lower Strictness keep them', () => {
    expect(verdict(poe2Filter('5-UBER-STRICT'), way(10), 80).visibility).toBe('Hide')
    expect(verdict(poe2Filter('5-UBER-STRICT'), way(12), 80).visibility).toBe('Show')
    // 5 tiers under, not 4: in a T9 map (area 73) a T4 hides and a T5 shows.
    expect(verdict(poe2Filter('5-UBER-STRICT'), way(4), 73).visibility).toBe('Hide')
    expect(verdict(poe2Filter('5-UBER-STRICT'), way(5), 73).visibility).toBe('Show')
    expect(verdict(poe2Filter('5-UBER-STRICT'), way(10, 'Rare'), 80).visibility).toBe('Show')
    expect(verdict(poe2Filter('4-VERY-STRICT'), way(5), 80).visibility).toBe('Show')
  })
  it('a corrupted waystone with 7 mods, and an enchanted one, show even under the Waystones page floor', () => {
    const doc = poe2Filter('3-STRICT', p => { p.currency.on = true; p.currency.mapFrom = 17 })
    expect(verdict(doc, way(15, 'Rare'), 79).visibility).toBe('Hide')
    expect(verdict(doc, way(15, 'Rare', ['--------', 'Area contains an additional Strongbox (enchant)', '--------', 'Corrupted']), 79).tier).toBe('mapsenchanted')
  })
  it('the real corrupted 8-mod T15 waystone from PoE 2 gets the corrupted 7-mod rule', () => {
    const lines = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2/RareWaystoneT15Corrupted.txt'), 'utf8').split('\n').map(l => l.trimEnd())
    expect(verdict(poe2Filter('3-STRICT'), lines, 79).tier).toBe('mapscorrupt7')
  })
})

describe('levelling in PoE 2', () => {
  // Guy 2026-12-12: a soul core showed quieter than the crafting orbs the
  // levelling list lifts. Guy 2026-12-14: that floor is Small in PoE 2 ("under
  // ex stuff should be small"); a pricier one keeps its own louder step.
  it('soul cores and runes show at least Small below maps, even at Uber strict, and follow their price in maps', () => {
    const aug = (n: string) => ['Item Class: Augment', 'Rarity: Currency', n, '--------', 'Stack Size: 1/10']
    const uber = poe2Filter('5-UBER-STRICT')
    for (const n of ['Soul Core of Opiloti', 'Lesser Iron Rune', 'Lesser Mind Rune']) {
      // One with no price now or last league shows from its own row (Guy 18 Dec).
      const v = verdict(uber, aug(n), 30)
      // At least Small; one worth currency's Normal (0.25c) shows Normal.
      expect(v).toMatchObject({ visibility: 'Show' })
      expect(['s1', 's2'], n).toContain(v.tier)
      expect(v.note).toMatch(new RegExp(`^(small|normal): (levelling: )?${/Rune/.test(n) ? 'runes2' : 'cores2'}$`))
      expect(verdict(uber, aug(n), 75).note).not.toMatch(/levelling/)
    }
    // A pricier one keeps its own louder step: 10.5c is Tink on currency's
    // own steps (Tink from 10c, Guy 2026-12-19).
    expect(verdict(uber, aug("Xipocado's Soul Core of Dominion"), 30).tier).toBe('s5')
  })
  it('flask sizes and their drop levels are the game\'s', () => {
    for (const { sizes } of LV_FLASK_SIZES2) for (const [base, level] of sizes) expect([base, DROPS[base]]).toEqual([base, level])
  })
  it('the newest flask size shows loud, the one before it normal, older ones hide', () => {
    const doc = poe2Filter('3-STRICT')
    const at = (name: string, area: number) => verdict(doc, gear('Mana Flasks', 'Normal', name), area)
    // Area 5: Medium (4) is the newest size.
    expect(at('Medium Mana Flask', 5)).toMatchObject({ visibility: 'Show', type: 'woke->levelling', tier: 's3' })
    // Area 12: Greater (10) is newest, Medium the one before it.
    expect(at('Medium Mana Flask', 12)).toMatchObject({ visibility: 'Show', tier: 's2' })
    // Area 20: two newer sizes (Greater, Grand) drop: Medium hides.
    expect(at('Medium Mana Flask', 20)).toMatchObject({ visibility: 'Hide', type: 'woke->levelling' })
    expect(at('Grand Mana Flask', 20)).toMatchObject({ visibility: 'Show', tier: 's3' })
    // Its map icon is a small grey raindrop, not the gear hexagon, and it has
    // no sound (Guy's picks, 2026-12-14).
    expect(at('Grand Mana Flask', 20).block?.actions.some(x => x.key === 'PlayAlertSound')).toBe(false)
    expect(at('Grand Mana Flask', 20).block?.actions.find(x => x.key === 'MinimapIcon')?.args).toEqual(['2', 'Grey', 'Raindrop'])
    expect(verdict(doc, gear('Life Flasks', 'Magic', 'Lesser Life Flask'), 2).block?.actions.find(x => x.key === 'MinimapIcon')?.args).toEqual(['2', 'Grey', 'Raindrop'])
  })
  it('boots with movement speed show louder', () => {
    const doc = poe2Filter('3-STRICT')
    const v = verdict(doc, gear('Boots', 'Magic', "Sprinter's Iron Greaves", ['{ Prefix Modifier "Sprinter\'s" (Tier: 5) — Speed }', '15% increased Movement Speed']), 20)
    expect(v).toMatchObject({ visibility: 'Show', type: 'woke->levelling', tier: 's3' })
    expect(v.note).toContain('movement speed')
  })
  it('useful jewellery bases are PoE 2 bases and show until the end of the campaign', () => {
    for (const b of LV_JEWELLERY_BASES2) expect(NAMES.bases.has(b), b).toBe(true)
    const doc = poe2Filter('3-STRICT')
    expect(verdict(doc, gear('Rings', 'Normal', 'Sapphire Ring'), 50)).toMatchObject({ visibility: 'Show', type: 'woke->levelling' })
  })
  it('armour in other defences hides once you pick your own (caster: energy shield)', () => {
    expect(baseInfo('Pathfinder Coat')).toMatchObject({ cls: 'Body Armours', defence: 'EV', dropLevel: DROPS['Pathfinder Coat'] })
    const doc = poe2Filter('3-STRICT', p => { p.weapons.archetype = 'caster' })
    // An evasion coat after Act 1: hidden; an energy shield robe: shown.
    expect(verdict(doc, gear('Body Armours', 'Normal', 'Pathfinder Coat'), 25)).toMatchObject({ visibility: 'Hide', type: 'woke->levelling' })
    const es = poe2.items.find(i => (i as { armour?: { es?: unknown, ar?: unknown, ev?: unknown } }).armour?.es && !(i as { armour?: { ar?: unknown, ev?: unknown } }).armour?.ar && !(i as { armour?: { ev?: unknown } }).armour?.ev && i.craftable?.category === 'Body Armour' && (DROPS[i.name] ?? 99) <= 25 && (DROPS[i.name] ?? 0) >= 22)
    if (es) expect(verdict(doc, gear('Body Armours', 'Normal', es.name), 25).visibility).toBe('Show')
  })
  it('levelling currency is PoE 2\'s, and a Scroll of Wisdom goes by its price', () => {
    for (const c of LV_CURRENCY2) expect(NAMES.bases.has(c.name), c.name).toBe(true)
    const doc = poe2Filter('3-STRICT')
    // Small by its price at Strict; at Uber strict the levelling floor keeps it Small.
    expect(verdict(doc, stack('Orb of Augmentation'), 10)).toMatchObject({ visibility: 'Show', tier: 's1' })
    expect(verdict(poe2Filter('5-UBER-STRICT'), stack('Orb of Augmentation'), 10)).toMatchObject({ visibility: 'Show', tier: 's1', note: 'small: levelling: orbs2' })
    const wis = verdict(doc, stack('Scroll of Wisdom'), 10)
    expect(wis.note).not.toMatch(/levelling/)
    // Guy 2026-12-15: from Strict PoE 2's currency goes by price, from 1 exalted a slot.
    expect(wis.visibility).toBe('Hide')
    expect(verdict(poe2Filter('2-SEMI-STRICT'), stack('Scroll of Wisdom'), 10)).toMatchObject({ visibility: 'Show', tier: 's1' })
    // Guy 2026-12-12: "wisdom scroll should not be normal! small maximum",
    // at every strictness, area and stack size.
    for (const lv of ['1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT']) {
      const d = poe2Filter(lv)
      for (const area of [2, 10, 40, 64, 65, 80]) {
        for (const n of [1, 10, 40]) {
          const v = verdict(d, ['Item Class: Stackable Currency', 'Rarity: Currency', 'Scroll of Wisdom', '--------', `Stack Size: ${n}/40`], area)
          expect([lv, area, n, v.visibility === 'Hide' || v.tier === 's1']).toEqual([lv, area, n, true])
        }
      }
    }
  })
  it('quest-like items: trial keys show in quest green; trial coins, vault and pinnacle keys always show', () => {
    for (const lv of ['3-STRICT', '5-UBER-STRICT']) {
      const doc = poe2Filter(lv)
      for (const area of [20, 70]) {
        expect(verdict(doc, ['Item Class: Instance Local Items', 'Rarity: Normal', 'Bronze Key'], area)).toMatchObject({ visibility: 'Show', tier: 'questitems' })
        for (const [cls, name] of [['Trial Coins', 'Djinn Barya'], ['Vault Keys', 'Ancient Reliquary Key'], ['Pinnacle Keys', 'Key to Decay']]) {
          expect([name, verdict(doc, [`Item Class: ${cls}`, 'Rarity: Normal', name], area).visibility]).toEqual([name, 'Show'])
        }
      }
    }
  })
})

describe('the Gear tab in PoE 2', () => {
  const rare = (cls: string, name: string, ilvl: number, extra: string[] = []) => [`Item Class: ${cls}`, 'Rarity: Rare', 'Grim Song', name, '--------', `Item Level: ${ilvl}`, ...extra, '--------', 'Unidentified']
  it('writes rare gear and flask rules PoE 2 can load, none with a PoE 1-only condition', () => {
    const doc = poe2Filter('3-STRICT')
    const w = doc.blocks.filter(b => b.type === WEIGHT_TYPE)
    expect(w.length).toBeGreaterThan(20)
    // Sane size: PoE 1 writes thousands with links and influence. ~5,100 since
    // magic's drop tiers count like rare's and Strict splits ranks by drop tier
    // (Guy's PoE 2 defaults and rule, 2026-12-15).
    expect(w.length).toBeLessThan(6000)
    const bad = w.flatMap(b => b.conditions.filter(c => !poe2ConditionOk(c)).map(c => `${b.tier}: ${c.key}`))
    expect(bad).toEqual([])
    expect(w.filter(b => b.disabled)).toEqual([])
    // Every class it names is a PoE 2 class.
    const classes = new Set(w.flatMap(b => b.conditions.filter(c => c.key === 'Class').flatMap(c => c.values)))
    for (const c of classes) expect(NAMES.classes.has(c), c).toBe(true)
  })
  it('a top-ranked base outscores a plain one; an exotic shows loud', () => {
    const t = baseRankTable()
    expect(t.x1.length).toBeGreaterThan(10)
    expect(t.r1.length).toBeGreaterThan(30)
    const doc = poe2Filter('3-STRICT')
    const x1 = t.x1.find(n => baseInfo(n).cls === 'Body Armours' || baseInfo(n).cls === 'Helmets' || baseInfo(n).cls === 'Rings')!
    const v = verdict(doc, rare(baseInfo(x1).cls!, x1, 80), 80)
    expect(v).toMatchObject({ visibility: 'Show', type: WEIGHT_TYPE })
  })
  it('item level bands are PoE 2 ones: 82 counts as the top band', () => {
    const doc = poe2Filter('3-STRICT')
    const r1 = baseRankTable().r1.find(n => baseInfo(n).cls === 'Boots')!
    const top = verdict(doc, rare('Boots', r1, 82), 80)
    const low = verdict(doc, rare('Boots', r1, 66), 70)
    expect(top.type).toBe(WEIGHT_TYPE)
    expect(low.type).toBe(WEIGHT_TYPE)
    const step = (t: string | null) => Number(/(\d)$/.exec(t ?? '')?.[1] ?? -1)
    expect(step(top.tier)).toBeGreaterThanOrEqual(step(low.tier))
  })
  it('charms and life and mana flasks in maps go by rank, quality and item level', () => {
    for (const b of [...CHARM_BASES, ...LIFE_MANA_BASES]) expect(NAMES.bases.has(b), b).toBe(true)
    const doc = poe2Filter('3-STRICT')
    const charm = (name: string, q: number, ilvl: number) => verdict(doc, ['Item Class: Charms', 'Rarity: Magic', name, '--------', `Quality: +${q}%`, '--------', `Item Level: ${ilvl}`], 75)
    const good = charm('Silver Charm', 20, 82)
    expect(good).toMatchObject({ visibility: 'Show', type: WEIGHT_TYPE })
    expect(good.tier).toMatch(/^flaskcharm[1-4]$/)
    const flask = verdict(doc, ['Item Class: Life Flasks', 'Rarity: Normal', 'Lesser Life Flask', '--------', 'Item Level: 70'], 75)
    expect(flask).toMatchObject({ visibility: 'Hide', type: WEIGHT_TYPE })
    expect(verdict(doc, ['Item Class: Life Flasks', 'Rarity: Magic', 'Ultimate Life Flask', '--------', 'Quality: +20%', '--------', 'Item Level: 82'], 75).visibility).toBe('Show')
  })
})

describe('the Preview page in PoE 2', () => {
  it('Every step is a pile of PoE 2 drops, spread over the steps', () => {
    const c = poe2Composed('3-STRICT')
    for (const area of [15, 70]) {
      const pile = stepPile(c.doc, area, 7, c.currencyItems)
      expect(pile.length).toBeGreaterThan(15)
      const unknown = pile.filter(d => !NAMES.bases.has(d.facts.baseType ?? ''))
      expect(unknown.map(d => d.label)).toEqual([])
      const counts = stepCounts(runDrops(c.doc, pile))
      // Something hidden and something shown at three or more steps.
      expect(counts[0]).toBeGreaterThan(0)
      expect(counts.slice(1).filter(n => n > 0).length).toBeGreaterThanOrEqual(3)
    }
  })
  // #1579 added "Rune of Acrobatics" from the trade site; the game renamed it
  // "Rune of Liberation", so no pile drops it under its old name. Since the old
  // name is marked `gone` (the game and the trade site dropped it), the Loot
  // tab's item list doesn't have it at all.
  it('no pile drops an item under a name the game renamed', () => {
    const c = poe2Composed('3-STRICT')
    expect(c.currencyItems.some(i => i.name === 'Rune of Acrobatics')).toBe(false)
    expect(c.currencyItems.some(i => i.name === 'Rune of Liberation')).toBe(true)
    const labels = [15, 70].flatMap(a => [1, 2, 3, 4, 5, 6, 7].flatMap(s => stepPile(c.doc, a, s, c.currencyItems).map(d => d.facts.baseType)))
    expect(labels).not.toContain('Rune of Acrobatics')
    expect(realPile2(70, 3, 200, c.currencyItems).map(d => d.facts.baseType)).not.toContain('Rune of Acrobatics')
  })
  it('gear drops are PoE 2 bases at their drop levels, waystones in maps', () => {
    const early = gearDrops2(5)
    expect(early.some(d => d.facts.baseType === 'Medium Mana Flask')).toBe(true)
    expect(early.some(d => d.facts.baseType === 'Colossal Life Flask')).toBe(false)
    expect(early.some(d => d.facts.itemClass === 'Charms' && d.facts.rarity === 'Rare')).toBe(false)
    const maps = gearDrops2(70)
    expect(maps.some(d => d.facts.itemClass === 'Waystones' && d.facts.waystoneTier === 6)).toBe(true)
  })
  it('the Real pile is mostly white and magic gear, all PoE 2 items', () => {
    const c = poe2Composed('3-STRICT')
    const pile = realPile2(70, 3, 60, c.currencyItems)
    expect(pile.length).toBe(60)
    expect(pile.filter(d => !NAMES.bases.has(d.facts.baseType ?? '')).map(d => d.label)).toEqual([])
    expect(pile.filter(d => d.facts.rarity === 'Normal' || d.facts.rarity === 'Magic').length).toBeGreaterThan(25)
  })
})

describe('endgame rules in PoE 2', () => {
  const flask = (rarity: string, id: boolean, q = 0) => ['Item Class: Life Flasks', `Rarity: ${rarity}`, 'Ultimate Life Flask', '--------', ...(q ? [`Quality: +${q}%`, '--------'] : []), 'Item Level: 75', ...(id ? [] : ['--------', 'Unidentified'])]
  it('with the Gear score off, identified magic flasks show small and unidentified ones hide in maps', () => {
    const doc = poe2Filter('3-STRICT', p => { p.weights.on = false })
    expect(verdict(doc, flask('Magic', true), 75)).toMatchObject({ visibility: 'Show', tier: 'idflasks' })
    expect(verdict(doc, flask('Magic', false), 75)).toMatchObject({ visibility: 'Hide', tier: 'magicflasks' })
    // 20% quality still shows.
    expect(verdict(doc, flask('Magic', false, 20), 75).visibility).toBe('Show')
  })
  it('exotic bases show while levelling, above the plain gear rules', () => {
    const doc = poe2Filter('3-STRICT')
    const x = baseRankTable().x1.find(n => baseInfo(n).slot != null && (baseInfo(n).dropLevel ?? 99) <= 40)
    expect(x).toBeTruthy()
    expect(verdict(doc, ['Item Class: ' + baseInfo(x!).cls, 'Rarity: Normal', x!, '--------', 'Item Level: 40'], 40)).toMatchObject({ visibility: 'Show', tier: 'exoticgear' })
  })
  it('Vaal uniques and uniques with a Vaal mod show above the unique price rows', () => {
    const doc = poe2Filter('5-UBER-STRICT')
    const lines = ['Item Class: Body Armours', 'Rarity: Unique', 'Some Unique', 'Pathfinder Coat', '--------', 'Item Level: 80', '--------', 'Corrupted']
    const base = drop(lines, 80)
    expect(matchItem(doc, { ...base, vaalUnique: true, vaalUniqueMod: false }).final?.block.tier).toBe('vaaluniques')
    expect(matchItem(doc, { ...base, vaalUnique: false, vaalUniqueMod: true }).final?.block.tier).toBe('vaalmodunique')
    // An uncorrupted unique is neither (the copy can't say), and a plain one doesn't match.
    expect(drop(['Item Class: Body Armours', 'Rarity: Unique', 'Some Unique', 'Pathfinder Coat', '--------', 'Item Level: 80'], 80)).toMatchObject({ vaalUnique: false, vaalUniqueMod: false })
    expect(doc.blocks.filter(b => /vaal/.test(b.tier ?? '')).every(b => !b.disabled)).toBe(true)
  })
  it('unique tablets show at every Strictness, from their own Unique tablets rows (Guy 2026-12-18)', () => {
    const tablet = (rarity: string) => ['Item Class: Tablet', `Rarity: ${rarity}`, ...(rarity === 'Unique' ? ['Clear Skies'] : []), 'Delirium Tablet', '--------', 'Item Level: 80']
    for (const level of ['0-SOFT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']) {
      const doc = poe2Filter(level)
      expect(verdict(doc, tablet('Unique'), 80), level).toMatchObject({ visibility: 'Show' })
      expect(verdict(doc, tablet('Unique'), 80).note, level).toMatch(/uniqtablet2$/)
      // A plain one goes by its own row, in Precursor tablets.
      expect(verdict(doc, tablet('Normal'), 80), level).toMatchObject({ visibility: 'Show' })
      expect(verdict(doc, tablet('Normal'), 80).note, level).toMatch(/tablets2$/)
      expect(verdict(doc, tablet('Normal'), 80).note, level).not.toMatch(/uniq/)
    }
  })
})

describe('over-socketed gear in PoE 2 (pick oversock2 A, 13 Dec)', () => {
  const socketed = (cls: string, rarity: string, name: string, sockets: number, corrupted = false) => [
    `Item Class: ${cls}`, `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Grim Song'] : []), name, '--------',
    `Sockets: ${Array(sockets).fill('S').join(' ')}`, '--------', 'Item Level: 80', ...(corrupted ? ['--------', 'Corrupted'] : [])]
  it('one-slot classes show from 2 sockets, two-slot classes and traps from 3, above the gear rows', () => {
    // Rare weights off: the fixed red rule. On (Guy 2026-12-15), their Extra
    // socket row scores it, pinned, so it still shows at Uber strict.
    const fixed = poe2Filter('5-UBER-STRICT', p => { p.weights.on = false })
    const doc = poe2Filter('5-UBER-STRICT')
    // A white Covert Hood with 2 sockets in a waystone (the pick page's example).
    expect(verdict(fixed, socketed('Helmets', 'Normal', 'Covert Hood', 2), 80)).toMatchObject({ visibility: 'Show', tier: 'oversocket2' })
    expect(verdict(fixed, socketed('Body Armours', 'Rare', 'Soldier Cuirass', 3), 80)).toMatchObject({ visibility: 'Show', tier: 'oversocket3' })
    expect(verdict(doc, socketed('Helmets', 'Normal', 'Covert Hood', 2), 80)).toMatchObject({ visibility: 'Show', type: 'woke->weights' })
    expect(verdict(doc, socketed('Helmets', 'Normal', 'Covert Hood', 2), 80).note).toMatch(/extra socket/)
    // An identified rare (weights score none in PoE 2): still the fixed rule.
    expect(verdict(doc, socketed('Body Armours', 'Rare', 'Soldier Cuirass', 3), 80)).toMatchObject({ visibility: 'Show', tier: 'oversocket3' })
    // Normal socket counts are left to the other rules.
    expect(verdict(doc, socketed('Helmets', 'Normal', 'Covert Hood', 1), 80).tier ?? '').not.toMatch(/oversocket/)
    expect(verdict(doc, socketed('Body Armours', 'Normal', 'Soldier Cuirass', 2), 80).tier ?? '').not.toMatch(/oversocket/)
    // Corrupted ones are already spent: no highlight.
    expect(verdict(doc, socketed('Helmets', 'Magic', 'Covert Hood', 2, true), 80).tier ?? '').not.toMatch(/oversocket/)
  })
  it('names only classes PoE 2 knows, and every gear class is on one list', async () => {
    const { OVERSOCKET_2, OVERSOCKET_3, oversocketBlocks2, GEAR_CLASSES_2 } = await import('@/web/woke/loot-filter/own-base2')
    for (const c of [...OVERSOCKET_2, ...OVERSOCKET_3]) expect(GEAR_CLASSES_2).toContain(c)
    expect(OVERSOCKET_3).toContain('Traps')
    expect(OVERSOCKET_2.filter(c => OVERSOCKET_3.includes(c))).toEqual([])
    for (const b of oversocketBlocks2()) for (const c of b.conditions) expect(poe2ConditionOk(c)).toBe(true)
  })
})

describe('the safety net in PoE 2', () => {
  it("lists what our own skeleton hides that poe.ninja prices over the line, never the Loot tab's priced hides", () => {
    const doc = poe2Filter('5-UBER-STRICT')
    const lists = readLists2(poe2.items)
    const target = lists.omens[0]
    // A skeleton hide (woke->rest) for it, at the top.
    const extra = parseFilter(`Hide # $type->woke->rest $tier->test
\tBaseType == "${target}"
`).blocks
    const withHide = { ...doc, blocks: [...extra, ...doc.blocks] }
    const prices = { divine: 100, item: (n: string) => n === target ? 50 : null, unique: () => null }
    expect(safetyNet2(withHide, { lists, line: { on: true, minDiv: 0.1 }, prices }).plain).toContain(target)
    // The same hide as a Loot tab row (woke->currency): your Lowest step, left alone.
    const loot = parseFilter(`Hide # $type->woke->currency $tier->test
\tBaseType == "${target}"
`).blocks
    expect(safetyNet2({ ...doc, blocks: [...loot, ...doc.blocks] }, { lists, line: { on: true, minDiv: 0.1 }, prices }).plain).not.toContain(target)
  })
  it("compose writes the net's rules on top, and none without prices", () => {
    const c = poe2Composed('5-UBER-STRICT', undefined, null, () => ({ plain: ['Divine Orb'], unique: [] }))
    expect(c.netCount).toBe(1)
    const net = c.doc.blocks.filter(b => b.type === SAFETY_RULE_TYPE)
    expect(net.some(b => b.conditions.some(x => x.key === 'BaseType' && x.values.includes('Divine Orb')))).toBe(true)
    expect(poe2Composed('5-UBER-STRICT').doc.blocks.some(b => b.type === SAFETY_RULE_TYPE)).toBe(false)
  })
})

describe('levelling off-hands in PoE 2', () => {
  const white = (cls: string, base: string, area: number) => ['Item Class: ' + cls, 'Rarity: Normal', base, '--------', `Item Level: ${area}`]
  const lv = (weapons: Presets['weapons']) => poe2Filter('3-STRICT', p => { p.weapons = weapons })
  it('follow the weapons: a focus for a caster, a shield for melee, a quiver for a bow', () => {
    const caster = lv({ on: false, archetype: 'caster', classes: [] })
    expect(verdict(caster, white('Foci', 'Antler Focus', 12), 12).visibility).toBe('Show')
    expect(verdict(caster, white('Tower Shields', 'Barricade Tower Shield', 18), 18).visibility).toBe('Hide')
    expect(verdict(caster, white('Quivers', 'Fire Quiver', 10), 10).visibility).toBe('Hide')
    const melee = lv({ on: false, archetype: 'melee', classes: [] })
    expect(verdict(melee, white('Tower Shields', 'Barricade Tower Shield', 18), 18).visibility).toBe('Show')
    expect(verdict(melee, white('Foci', 'Antler Focus', 12), 12).visibility).toBe('Hide')
    const bow = lv({ on: false, archetype: 'bow', classes: [] })
    expect(verdict(bow, white('Quivers', 'Fire Quiver', 10), 10).visibility).toBe('Show')
  })
  it('picked by hand: a caster that picks shields sees shields and no foci', () => {
    // Every defence, so the shield's armour doesn't hide it on its own.
    const doc = poe2Filter('3-STRICT', p => { p.weapons = { on: false, archetype: 'caster', classes: [], offHands: ['Shields'] }; setLvDefences(p.currency, DEF_ALL) })
    expect(verdict(doc, white('Tower Shields', 'Barricade Tower Shield', 18), 18).visibility).toBe('Show')
    expect(verdict(doc, white('Foci', 'Antler Focus', 12), 12).visibility).toBe('Hide')
  })
})

describe('the Waystones page in PoE 2', () => {
  const way = (t: number) => ['Item Class: Waystones', 'Rarity: Normal', `Waystone (Tier ${t})`, '--------', `Waystone Tier: ${t}`, '--------', 'Item Level: 80']
  it('hides waystones under the tier you pick, and every one past 16', () => {
    const doc = poe2Filter('3-STRICT', p => { p.currency.mapFrom = 10 })
    expect(verdict(doc, way(9), 79)).toMatchObject({ visibility: 'Hide', tier: 'mapsbelow' })
    expect(verdict(doc, way(10), 79).visibility).toBe('Show')
    const none = poe2Filter('3-STRICT', p => { p.currency.mapFrom = 17 })
    expect(verdict(none, way(16), 80).visibility).toBe('Hide')
    // Every tier by default.
    expect(verdict(poe2Filter('3-STRICT'), way(1), 65).visibility).toBe('Show')
  })
})
