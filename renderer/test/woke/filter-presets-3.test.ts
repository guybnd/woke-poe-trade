// Loot filter presets on NeverSink's real files: regressions from the bug hunt
// (custom sound volume, colour-blind build rules, tier conditions in words).
import { afterAll, beforeAll, describe, it, expect } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { BUILD_RULE_TYPE, insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { addedBlock, describeCondition } from '@/web/woke/loot-filter/rules'
import { applyPresetChanges, presetBlocks } from '@/web/woke/loot-filter/preset-rules'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { OWN_RULE_TYPE, readStyle } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { newRule, RULE_TYPE } from '@/web/woke/loot-filter/rules'
import { neverSink } from '../helpers/neversink'
import { LEVEL_TEXT, rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

function withPresets (doc: FilterDoc, patch: Partial<Presets>): FilterDoc {
  const p = normalizePresets({ ...defaultPresets(), ...patch })
  insertBuildBlocks(doc, presetBlocks(p))
  applyPresetChanges(doc, p)
  return doc
}

describe('drop sound volume (L4)', () => {
  it('turns down custom sounds too', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    const b = doc.blocks.find(x => !x.disabled && x.actions.some(a => a.key === 'PlayAlertSound'))!
    b.actions = [...b.actions.filter(a => a.key !== 'PlayAlertSound'), { key: 'CustomAlertSound', args: ['drop.mp3', '300'] }, { key: 'CustomAlertSoundOptional', args: ['other.mp3', '200'] }]
    withPresets(doc, { volume: { on: true, percent: 50 } })
    expect(b.actions.filter(a => a.key.startsWith('CustomAlertSound')).map(a => a.args)).toEqual([['drop.mp3', '150'], ['other.mp3', '100']])
  })
})

describe('colour-blind preset (L7)', () => {
  it('reaches build rules and the presets\' own, not your own rules', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    const build = addedBlock(BUILD_RULE_TYPE, 'b1', 'build', [{ key: 'BaseType', op: '==', count: null, values: ['Gold Ring'] }], 'Show', 'Build')
    build.actions = [{ key: 'PlayEffect', args: ['Brown'] }, { key: 'MinimapIcon', args: ['1', 'Green', 'Star'] }]
    const mine = addedBlock('woke->rule', 'r1', 'mine', [{ key: 'BaseType', op: '==', count: null, values: ['Iron Ring'] }], 'Show', 'Your rules')
    mine.actions = [{ key: 'PlayEffect', args: ['Brown'] }]
    insertBuildBlocks(doc, [mine, build])
    withPresets(doc, { colourBlind: { on: true } })
    expect(build.actions.map(a => a.args)).toEqual([['Yellow'], ['1', 'Blue', 'Star']])
    expect(mine.actions[0].args).toEqual(['Brown'])
  })
})

describe('tier conditions in words (L6)', () => {
  it('shows the compare', () => {
    expect(describeCondition({ key: 'UnidentifiedItemTier', op: '>=', count: null, values: ['4'] })).toBe('Item tier >= 4')
    expect(describeCondition({ key: 'UnidentifiedItemTier', op: '', count: null, values: ['3'] })).toBe('Item tier = 3')
  })
})

describe.each([
  { base: 'poe1' as const, mine: 'Gold Ring', other: 'Iron Hat' },
  { base: 'poe2' as const, mine: 'Gold Ring', other: 'Rusted Greathelm' }
])('bigger labels in our own filter, $base', ({ base, mine, other }) => {
  beforeAll(() => setupRows(base))
  afterAll(() => teardownRows(base))

  it.each([100, 60])('no shown label is under it with labels at %i%%, but your own rules', size => {
    const { input } = rowsCase(base)
    const from = composeFilter(`#TYPE: ${LEVEL_TEXT[3]}`, input).doc.blocks.find(b => b.type === 'woke->rest' && b.tier)!
    const edit = { id: 1, kind: 'item', type: from.type!, tier: from.tier!, base: other, visibility: 'Show', patch: { fontSize: 20 }, pin: true } as FilterEdit
    const rule = { ...newRule(1, 1), conditions: [{ key: 'BaseType', op: '==', count: null, values: [mine] }], patch: { fontSize: 20 } }
    const out = composeFilter(`#TYPE: ${LEVEL_TEXT[3]}`, { ...input, rules: [rule], edits: [edit], presets: { ...input.presets, bigger: { on: true, size: 45 }, look: { ...input.presets.look, on: true, size } } }).doc
    const shown = out.blocks.filter(b => !b.disabled && b.visibility !== 'Hide')
    const isMine = (b: { type: string | null }) => b.type === RULE_TYPE || b.type === OWN_RULE_TYPE
    expect(shown.length).toBeGreaterThan(1000)
    expect(shown.filter(b => !isMine(b) && !b.continue && (readStyle(b.actions).fontSize ?? 32) < 45).map(b => `${b.type} ${b.tier}`)).toEqual([])
    expect(shown.filter(isMine).map(b => readStyle(b.actions).fontSize)).toEqual([size === 100 ? 20 : 18, size === 100 ? 20 : 18])
    // Hidden ones stay as they were.
    expect(out.blocks.some(b => b.visibility === 'Hide' && (readStyle(b.actions).fontSize ?? 32) < 45)).toBe(true)
  })
  it('the colour-blind colours reach every rule too', () => {
    const { input } = rowsCase(base)
    const out = composeFilter(`#TYPE: ${LEVEL_TEXT[3]}`, { ...input, presets: { ...input.presets, colourBlind: { on: true } } }).doc
    const left = out.blocks.filter(b => !b.disabled && b.actions.some(a => ['PlayEffect', 'MinimapIcon'].includes(a.key) && a.args.some(x => ['Red', 'Green', 'Brown', 'Pink'].includes(x))))
    expect(left.map(b => `${b.type} ${b.tier}`)).toEqual([])
  })
})
