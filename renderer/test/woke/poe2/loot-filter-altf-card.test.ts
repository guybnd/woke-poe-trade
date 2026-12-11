// PoE 2's Alt+F card (Loot2Card.vue, pick altf A stage 1-2): the rule's
// conditions with ticks and crosses (PoE 1's rule-conds.ts), the item's row
// of the By strictness grid from each level's own file, a rare's gear rank
// and what an unidentified unique can be. Real PoE 2 items and NeverSink's
// PoE 2 filter; PoE 1's conditions read as before.
import { beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { evalBlock2, itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { readSections } from '@/web/woke/loot-filter/poe2/sections'
import { canBe2, gearRank2, hiddenFrom, itemLevelRow, placeOf2 } from '@/web/woke/loot-filter/poe2/card2'
import { nsRanks } from '@/web/woke/loot-filter/poe2/gear2'
import { conditionText, tri, unknownKeys } from '@/web/woke/loot-filter/rule-conds'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { fixture } from '../../helpers/game-data'

const TEXT = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8')
const NS2 = parseFilter(TEXT)
const sections = readSections(NS2)
const item = (file: string, areaLevel = 80) => ({ ...itemFacts2(fixture(`poe2/${file}.txt`), null), areaLevel })
const DIVINE = { ...itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', 'Divine Orb', '--------', 'Stack Size: 1/20'].join('\n'), null), areaLevel: 80 }
const REGAL = { ...itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', 'Regal Orb', '--------', 'Stack Size: 1/20'].join('\n'), null), areaLevel: 80 }

// NeverSink's file at each strictness, as the e2e seed makes it: a %H<n>
// step hides from level n up.
const levelDoc = (l: number): FilterDoc => parseFilter(TEXT.replace(/^Show # %H(\d)/gm, (all, n: string) => l >= Number(n) ? `Hide # %H${n}` : all))

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('why: the rule and its conditions', () => {
  it('names the step of a currency item and ticks what it meets', () => {
    const m = matchItem2(NS2, DIVINE)
    expect(m.final?.block.type).toBe('currency')
    expect(placeOf2(m, sections)).toMatch(/›/)
    const lines = m.final!.conditions.map(c => `${tri(c.result).icon} ${conditionText(c.condition, 'Divine Orb')}`)
    // The long item list names the item first.
    expect(lines.some(l => /^✓ Item: Divine Orb and \d+ more$/.test(l))).toBe(true)
    expect(lines.every(l => l.startsWith('✓'))).toBe(true)
  })

  it('says ✗ for what a rare fails and ? for what its copy can\'t tell', () => {
    const rare = item('RareItem')
    const [block] = parseFilter([
      'Show # $type->rr $tier->t1_top',
      '\tRarity Rare',
      '\tClass == "Bows"',
      '\tItemLevel >= 82',
      '\tAlwaysShow True',
      ''
    ].join('\n')).blocks
    const m = evalBlock2(block, rare)
    expect(m.conditions.map(c => `${tri(c.result).icon} ${conditionText(c.condition, rare.baseType!)}`)).toEqual([
      '✓ Rarity: Rare', '✓ Class: Bows', '✗ Item level 82+', '? Always show'
    ])
    expect(unknownKeys(m)).toEqual(['AlwaysShow'])
  })

  it('names your own rule and a plain label', () => {
    expect(placeOf2(null, sections)).toMatch(/no rule/)
  })
})

describe('by strictness', () => {
  it('reads each level\'s file: Regal Orb shows up to Very strict and hides from Uber strict', () => {
    const row = itemLevelRow([0, 1, 2, 3, 4, 5, 6].map(l => matchItem2(levelDoc(l), REGAL)), sections)!
    expect(row.states).toEqual(['shows', 'shows', 'shows', 'shows', 'shows', 'hidden', 'hidden'])
    expect(row.titles![5]).toMatch(/^Uber strict: hidden, .*›/)
    expect(hiddenFrom(row, 1)).toBe('Uber strict')
    expect(hiddenFrom(row, 5)).toBeNull()
  })

  it('a Divine Orb shows at every level', () => {
    const row = itemLevelRow([0, 1, 2, 3, 4, 5, 6].map(l => matchItem2(levelDoc(l), DIVINE)), sections)!
    expect(row.states.every(s => s === 'shows')).toBe(true)
    expect(hiddenFrom(row, 0)).toBeNull()
  })

  it('waits for every level, and marks one it couldn\'t read', () => {
    const m = matchItem2(NS2, DIVINE)
    expect(itemLevelRow([m, m, undefined, m, m, m, m], sections)).toBeNull()
    const row = itemLevelRow([m, m, null, m, m, m, m], sections)!
    expect(row.states[2]).toBe('off')
    expect(row.titles![2]).toMatch(/couldn't read/)
  })
})

describe('gear rank of a rare', () => {
  it('is NeverSink\'s rank, else T5, and yours when you set one', () => {
    const bow = item('RareItem')
    expect(bow.rarity).toBe('Rare')
    const rr = parseFilter([
      'Show # $type->rr $tier->t2_good',
      '\tRarity Rare',
      `\tBaseType == "${bow.baseType}"`,
      ''
    ].join('\n'))
    expect(gearRank2(bow.baseType!, nsRanks(rr), {})).toEqual({ rank: 2, mine: false, ns: 2 })
    expect(gearRank2(bow.baseType!, nsRanks(NS2), {})).toEqual({ rank: 5, mine: false, ns: 5 })
    expect(gearRank2(bow.baseType!, nsRanks(rr), { [bow.baseType!]: 1 })).toEqual({ rank: 1, mine: true, ns: 2 })
  })
})

describe('an unidentified unique: what it can be', () => {
  it('lists every PoE 2 unique on its base, priced first', () => {
    const belt = item('UnidentifiedUnique')
    expect(belt).toMatchObject({ rarity: 'Unique', identified: false, baseType: 'Utility Belt' })
    const names = uniquesOnBase('Utility Belt')
    expect(names).toEqual(expect.arrayContaining(['Mageblood', 'Ingenuity']))
    const rows = canBe2(names, n => n === 'Mageblood' ? 50000 : n === 'Ingenuity' ? 20 : null)
    expect(rows[0]).toEqual({ name: 'Mageblood', chaos: 50000 })
    expect(rows[1]).toEqual({ name: 'Ingenuity', chaos: 20 })
    expect(rows.slice(2).every(r => r.chaos == null)).toBe(true)
  })
})

describe('PoE 1: the conditions read as before', () => {
  it('names a PoE 1 item first in a long list', () => {
    const doc = parseFilter([
      'Show # $type->currency $tier->t1',
      '\tClass == "Stackable Currency"',
      '\tBaseType == "Mirror of Kalandra" "Divine Orb" "Exalted Orb" "Chaos Orb"',
      ''
    ].join('\n'))
    const facts = itemFacts(['Item Class: Stackable Currency', 'Rarity: Currency', 'Chaos Orb', '--------', 'Stack Size: 3/20'].join('\n'), null)
    const m = matchItem(doc, facts)
    const lines = m.final!.conditions.map(c => `${tri(c.result).icon} ${conditionText(c.condition, 'Chaos Orb')}`)
    expect(lines).toEqual(['✓ Class: Stackable Currency', '✓ Item: Chaos Orb and 3 more'])
  })
})
