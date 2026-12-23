// Loot filter presets on NeverSink's real files: regressions from the bug hunt
// (custom sound volume, colour-blind build rules, tier conditions in words).
import { describe, it, expect } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { BUILD_RULE_TYPE, insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { addedBlock, describeCondition } from '@/web/woke/loot-filter/rules'
import { applyPresetChanges, presetBlocks } from '@/web/woke/loot-filter/preset-rules'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { neverSink } from '../helpers/neversink'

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
