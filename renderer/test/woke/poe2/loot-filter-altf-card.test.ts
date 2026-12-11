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
import { canBe2, gearRank2, hiddenFrom, itemConditions2, itemLevelRow, placeOf2, savingCardUndo, stepNeighbours2, withItemRule2 } from '@/web/woke/loot-filter/poe2/card2'
import { applyEdits2, defaultPoe2Loot, editsSig } from '@/web/woke/loot-filter/poe2/edits'
import type { Poe2LootState } from '@/web/woke/loot-filter/poe2/edits'
import { changes2, snap2 } from '@/web/woke/loot-filter/poe2/history2'
import type { Snap2 } from '@/web/woke/loot-filter/poe2/history2'
import { useCardUndo } from '@/web/woke/loot-filter/card-undo'
import type { CardUndoHost } from '@/web/woke/loot-filter/card-undo'
import { RULE_TYPE } from '@/web/woke/loot-filter/rules'
import { computed, effectScope, nextTick, reactive } from 'vue'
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

describe('quick keys and its own rule (stage 3)', () => {
  it('an item\'s own rule asks for its class, base and gear rarity, and is changed in place by a later key', () => {
    const belt = item('UnidentifiedUnique')
    const first = withItemRule2([], 7, belt, 'Utility Belt', 'Hide', {})
    expect(first.id).toBe(7)
    expect(first.rules[0]).toMatchObject({ id: 7, name: 'Utility Belt (unique)', on: true, visibility: 'Hide' })
    expect(first.rules[0].conditions.map(c => `${c.key} ${c.op} ${c.values.join(',')}`)).toEqual(['Class == Belts', 'BaseType == Utility Belt', 'Rarity == Unique'])
    const again = withItemRule2(first.rules, 8, belt, 'Utility Belt', 'Show', { fontSize: 45 })
    expect(again.id).toBe(7)
    expect(again.rules).toHaveLength(1)
    expect(again.rules[0]).toMatchObject({ visibility: 'Show', patch: { fontSize: 45 } })
    // Currency is Normal to the game's filter too.
    expect(itemConditions2(DIVINE, 'Divine Orb').map(c => `${c.key} ${c.values.join(',')}`)).toEqual(['Class Stackable Currency', 'BaseType Divine Orb', 'Rarity Normal'])
    expect(withItemRule2([], 1, DIVINE, 'Divine Orb', 'Show', {}).rules[0].name).toBe('Divine Orb')
  })

  it('the rule it makes takes the item first, above NeverSink\'s', () => {
    const belt = item('UnidentifiedUnique')
    const { rules } = withItemRule2([], 1, belt, 'Utility Belt', 'Hide', {})
    const doc = applyEdits2(NS2, { ...defaultPoe2Loot(), rules }, [])
    const m = matchItem2(doc, belt)
    expect(m.final?.block.type).toBe(RULE_TYPE)
    expect(m.visibility).toBe('Hide')
    // Not a rare Utility Belt.
    expect(matchItem2(doc, { ...belt, rarity: 'Rare' }).final?.block.type).not.toBe(RULE_TYPE)
  })

  it('Lower and Raise walk the live steps that list items', () => {
    const cur = sections.find(s => s.type === 'currency')!
    const d = cur.steps.find(s => s.tier === 'd')!
    const { higher, lower } = stepNeighbours2(cur, d.tier)
    expect(higher?.tier).toBe('c')
    expect(lower?.tier).toBe('e')
    expect(stepNeighbours2(cur, 's').higher).toBeNull()
  })

  it('card Undo (PoE 1\'s card-undo.ts) takes back only the card\'s PoE 2 changes', async () => {
    const state = reactive({ ...defaultPoe2Loot() }) as Poe2LootState
    state.vis = { 'currency|e': 'Hide' } // a change from before the card opened
    const key = computed(() => editsSig(state))
    const host: CardUndoHost<Snap2> = {
      settleSteps: () => {},
      settingsNow: () => snap2(state),
      timeline: key,
      settingsRev: key,
      restoreSettings: (to) => { const c = snap2(to); state.vis = c.vis; state.moves = c.moves; state.rules = c.rules },
      describeChange: (a, b) => changes2(a, b, k => k).map(c => `${c.where}: ${c.what}`).join('; ')
    }
    const scope = effectScope()
    const undo = scope.run(() => useCardUndo(host, () => 'Regal Orb'))!
    expect(undo.canUndo.value).toBe(false)
    state.moves = [{ type: 'currency', base: 'Regal Orb', to: 'c' }]
    await nextTick()
    expect(undo.last.value).toBe('Regal Orb: moved to currency|c')
    undo.undo()
    expect(state.moves).toEqual([])
    // The change from before the card stays.
    expect(state.vis).toEqual({ 'currency|e': 'Hide' })
    expect(undo.canUndo.value).toBe(false)
    scope.stop()
  })

  // Bug hunt 2026-12-12 LF-3: with a filter saved before, a quick key saves at
  // once, so "unsaved" turned false and hid the card's Undo; Ctrl + Z then put
  // Regal Orb back in D on the card but never wrote the file.
  it('with a saved filter, Undo stays after the key save, and Undo and Redo save again', async () => {
    const state = reactive({ ...defaultPoe2Loot() }) as Poe2LootState
    const key = computed(() => editsSig(state))
    const host: CardUndoHost<Snap2> = {
      settleSteps: () => {},
      settingsNow: () => snap2(state),
      timeline: key,
      settingsRev: key,
      restoreSettings: (to) => { const c = snap2(to); state.vis = c.vis; state.moves = c.moves; state.rules = c.rules },
      describeChange: (a, b) => changes2(a, b, k => k).map(c => `${c.where}: ${c.what}`).join('; ')
    }
    const saves: string[] = []
    // The store's save: the file now matches the settings.
    const save = () => { state.savedSig = editsSig(state); saves.push(state.savedSig) }
    state.savedSig = editsSig(state)
    const scope = effectScope()
    const card = scope.run(() => savingCardUndo(useCardUndo(host, () => 'Regal Orb'), () => state.savedSig != null, save))!
    // Key 3, "D → C": the move, then afterFix saves at once.
    state.moves = [{ type: 'currency', base: 'Regal Orb', to: 'c' }]
    await nextTick()
    save()
    expect(card.canUndo.value).toBe(true)
    card.undo()
    expect(state.moves).toEqual([])
    expect(saves.length).toBe(2)
    expect(state.savedSig).toBe(editsSig(state))
    card.redo()
    expect(state.moves).toEqual([{ type: 'currency', base: 'Regal Orb', to: 'c' }])
    expect(saves.length).toBe(3)
    // Nothing left to take back: no save.
    card.redo()
    expect(saves.length).toBe(3)
    scope.stop()
  })

  it('with a filter never saved, the card Undo writes nothing', async () => {
    const state = reactive({ ...defaultPoe2Loot() }) as Poe2LootState
    const key = computed(() => editsSig(state))
    const host: CardUndoHost<Snap2> = {
      settleSteps: () => {},
      settingsNow: () => snap2(state),
      timeline: key,
      settingsRev: key,
      restoreSettings: (to) => { const c = snap2(to); state.moves = c.moves },
      describeChange: () => 'x'
    }
    let saves = 0
    const scope = effectScope()
    const card = scope.run(() => savingCardUndo(useCardUndo(host, () => 'Regal Orb'), () => state.savedSig != null, () => { saves++ }))!
    state.moves = [{ type: 'currency', base: 'Regal Orb', to: 'c' }]
    await nextTick()
    card.undo()
    expect(state.moves).toEqual([])
    expect(saves).toBe(0)
    scope.stop()
  })
})
