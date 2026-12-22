// PoE 2 lineage supports on the Loot tab (Guy 2026-12-22: a 4 div one looked
// like trash). They had no row, so every one fell to the filter's plain gem
// rule (woke->rest gems). Now each is a priced row in "Lineage supports",
// on the price ladder like any other loot, and shown when unpriced.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { OWN_REST_TYPE } from '@/web/woke/loot-filter/own-base'
import { ownTables2, isLineage2, listRows2 } from '@/web/woke/loot-filter/own-lists2'
import type { GemText2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'
import { fixture } from '../../helpers/game-data'
import { readStyle } from '@/web/woke/loot-filter/edits'
import { LINEAGE_EDGE } from '@/web/woke/loot-filter/gem-classes'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const NAMES = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const TEXT = JSON.parse(fs.readFileSync(path.join(DATA, 'item-text.json'), 'utf8')) as { gems: Record<string, GemText2> }
const gem = (name: string) => Object.prototype.hasOwnProperty.call(TEXT.gems, name) ? TEXT.gems[name] : undefined

// poe.ninja's lineage page on 2026-12-22, in divines (27.56 chaos each;
// the Loot tab counts in chaos, loot-numbers2.ts).
const DIV_CHAOS = 27.56
const LINEAGE_DIV: Record<string, number> = {
  "Uul-Netol's Embrace": 206.4,
  "Silas' Hunger": 129.2,
  "Sevira's Devotion": 3.55,
  "Lundara's Gale": 0.497,
  "Uhtred's Rite": 0.098,
  "Ahn's Citadel": 0.053,
  "Darktongue's Reproach": 0.026,
  "Arjun's Medal": 0.002
}

let own: OwnTables
let items: Poe2DataItem[]
beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  lootGame.value = 'poe2'
  items = [...Data.ITEMS_ITERATOR('"namespace":"')] as unknown as Poe2DataItem[]
  own = ownTables2(items, [], ownRules, null, gem)!
}, 60000)
afterAll(() => { lootGame.value = 'poe1' })

function compose (level = '3-STRICT') {
  const p = defaultPresets()
  p.currency.on = true
  p.weights.on = true
  const l = lookups2({
    exalt: 1,
    item: name => name in LINEAGE_DIV ? LINEAGE_DIV[name] * DIV_CHAOS : null,
    unique: () => null,
    uniquesOn: () => []
  })
  return composeFilter(`#TYPE: ${level}`, {
    presets: p,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    moves: [],
    safetyNet: { on: true, minChaos: 20 },
    prices: { lookup: l.lookup, loot: l.loot, safety: null, breakdown: null },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own,
    ownBase: true,
    game: 'poe2',
    gameNames: d => keepGameNames(d, NAMES)
  })
}

const gemCopy = (name: string) => ['Item Class: Support Gems', 'Rarity: Gem', name, '--------', 'Support, Lineage', '--------', 'Requires: Level 65'].join('\n')
const at = (doc: ReturnType<typeof compose>['doc'], text: string, area = 80) => matchItem(doc, { ...itemFacts(text, null), areaLevel: area })

describe('PoE 2 lineage supports', () => {
  it('knows every lineage support poe.ninja prices, and no support an uncut gem cuts', () => {
    const lineage = new Set(items.filter(it => isLineage2(it, gem)).map(it => it.name))
    // poe.ninja's LineageSupportGems page, 2026-12-22 (the game data doesn't
    // tag three of them, and its art doesn't sit in Lineage/ for eleven).
    for (const n of ["Uul-Netol's Embrace", "Silas' Hunger", "Seraph's Heart", 'Her Declaration', 'Prototype Seventeen', 'Mórrigan\'s Insight', 'Oisín\'s Oath', "Lundara's Gale", "Zarokh's Revolt", "Bhatair's Vengeance", "Sevira's Devotion"]) {
      expect(lineage.has(n), n).toBe(true)
    }
    // Cut from an Uncut Support Gem, though the name reads like a person's.
    expect(lineage.has("Master's Will")).toBe(false)
    expect(lineage.size).toBeGreaterThan(80)
    expect(lineage.size).toBeLessThan(100)
  })

  it('without the game data, the art alone still finds most of them', () => {
    const lineage = items.filter(it => isLineage2(it))
    expect(lineage.length).toBeGreaterThan(70)
    expect(lineage.some(it => it.name === "Master's Will")).toBe(false)
  })

  it('lists them as Support Gems rows in their own section', () => {
    const row = listRows2(items, gem).find(r => r[0] === "Uul-Netol's Embrace")
    expect(row).toEqual(["Uul-Netol's Embrace", 'Support Gems', 'p2->gemlineage2'])
  })

  it('puts a real copy on the price ladder, not the plain gem rule', () => {
    for (const level of ['1-REGULAR', '3-STRICT', '5-UBER-STRICT']) {
      const doc = compose(level).doc
      expect(validateFilter(doc).map(p => p.message)).toEqual([])
      // Silas' Hunger, copied in game (1.0), at 129 div: the top step.
      const silas = at(doc, fixture('poe2/LineageSupportGem-1.0.txt'))
      expect([level, silas.visibility, silas.final?.block.type, silas.final?.block.tier]).toEqual([level, 'Show', 'woke->currency', 's5'])
      // The plain gem rule is never what shows one.
      for (const name of Object.keys(LINEAGE_DIV)) {
        const m = at(doc, gemCopy(name))
        expect([level, name, m.final?.block.type === OWN_REST_TYPE]).toEqual([level, name, false])
      }
    }
  })

  it('louder the dearer, on the loot steps (Tink from 10c)', () => {
    const doc = compose('3-STRICT').doc
    const step = (name: string) => Number(/s(\d)/.exec(at(doc, gemCopy(name)).final?.block.tier ?? '')?.[1] ?? -1)
    // 4 div and up is Tink, like the one Guy found.
    for (const n of ["Uul-Netol's Embrace", "Sevira's Devotion", "Lundara's Gale"]) expect([n, step(n)]).toEqual([n, 5])
    // 2.7c, 1.5c, 0.7c: a step down each way, and none below Normal.
    expect(step("Uhtred's Rite")).toBe(4)
    expect(step("Ahn's Citadel")).toBeLessThanOrEqual(4)
    expect(step("Darktongue's Reproach")).toBeLessThanOrEqual(step("Ahn's Citadel"))
    expect(step("Darktongue's Reproach")).toBeLessThan(4)
    // Never under Decent (Guy's pick F2), even at a fraction of a chaos.
    expect(step("Darktongue's Reproach")).toBeGreaterThanOrEqual(3)
    expect(step("Arjun's Medal")).toBe(3)
  })

  it('never under Decent, at any strictness, priced or not (pick F2)', () => {
    for (const level of ['1-REGULAR', '3-STRICT', '5-UBER-STRICT']) {
      const doc = compose(level).doc
      for (const name of ["Arjun's Medal", "Darktongue's Reproach", "Brutus' Brain"]) {
        const m = at(doc, gemCopy(name))
        const s = Number(/s(\d)/.exec(m.final?.block.tier ?? '')?.[1] ?? -1)
        expect([level, name, m.visibility, s >= 3]).toEqual([level, name, 'Show', true])
      }
    }
  })

  it('a gold edge and a star on the map on every step, Tink too (pick B + note)', () => {
    const doc = compose('3-STRICT').doc
    const gold = [...LINEAGE_EDGE, 255]
    for (const name of ["Uul-Netol's Embrace", "Uhtred's Rite", "Arjun's Medal"]) {
      const look = readStyle(at(doc, gemCopy(name)).final!.block.actions)
      expect([name, look.border, look.icon?.shape]).toEqual([name, gold, 'Star'])
    }
    // Tink keeps red text on white.
    const tink = readStyle(at(doc, gemCopy("Uul-Netol's Embrace")).final!.block.actions)
    expect(tink.text?.slice(0, 3)).toEqual([255, 0, 0])
    // An uncut support gem keeps the plain gem look.
    const uncut = at(doc, ['Item Class: Support Gems', 'Rarity: Gem', 'Uncut Support Gem', '--------', 'Level: 5', '--------'].join('\n'))
    if (uncut.final) {
      const u = readStyle(uncut.final.block.actions)
      expect(u.border).not.toEqual(gold)
      expect(u.icon?.shape).not.toBe('Star')
    }
  })

  it('shows one with no price (Always by default), never hidden at Uber strict', () => {
    const doc = compose('5-UBER-STRICT').doc
    const m = at(doc, gemCopy("Brutus' Brain"))
    expect(m.visibility).toBe('Show')
    expect(m.final?.block.type).not.toBe(OWN_REST_TYPE)
  })
})
