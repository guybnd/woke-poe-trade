// Transfigured gem colours for the Divine Font, built from RePoE's gems.json
// (scripts/build-gem-colors.mjs) instead of GemCheck's list.
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/build-gem-colors.mjs'
import { TRANSFIGURED_GEMS } from '@/web/woke/lab-gems/gem-colors'

const { transfiguredByColor } = script as any

describe('transfiguredByColor', () => {
  // Stand-ins for the game's SkillGems, GemEffects and BaseItemTypes rows.
  const bases = [{ Name: 'Frost Wall' }, { Name: 'Heavy Strike' }, { Name: 'Chain Hook' }, { Name: 'Fireball' }]
  const effects = [
    { Name: '' }, { Name: 'Frost Wall of Encroachment' },
    { Name: 'Heavy Strike of Trarthus' },
    { Name: 'Chain Hook of Angling' }, { Name: 'Chain Hook' },
    { Name: '[DNT] FireballAltY' }
  ]
  const gems = [
    { BaseItemTypesKey: 0, GemColour: 3, GemVariants: [0, 1] },
    { BaseItemTypesKey: 1, GemColour: 1, GemVariants: [2] },
    { BaseItemTypesKey: 2, GemColour: 1, GemVariants: [3, 4] },
    { BaseItemTypesKey: 3, GemColour: 3, GemVariants: [5] }
  ]

  it('keeps transfigured gems by colour and leaves out the rest', () => {
    // Out: the plain variants, an "of Trarthus" gem, an unreleased [DNT] placeholder.
    expect(transfiguredByColor(gems, effects, bases)).toEqual({ r: ['Chain Hook of Angling'], g: [], b: ['Frost Wall of Encroachment'] })
  })
})

describe('the shipped gem colours', () => {
  it('has every Divine Font gem, with the colours GemCheck and poedb had', () => {
    expect(TRANSFIGURED_GEMS.r.length + TRANSFIGURED_GEMS.g.length + TRANSFIGURED_GEMS.b.length).toBeGreaterThan(190)
    // The ones GemCheck lacked and we once added by hand from poedb.
    for (const n of ['Chain Hook of Angling', 'Divine Blast of Radiance', 'Holy Hammers of Spirals', 'Holy Sweep of Hammerfalls', 'Reap of Butchery']) expect(TRANSFIGURED_GEMS.r).toContain(n)
    expect(TRANSFIGURED_GEMS.b).toContain('Frost Wall of Encroachment')
    const all = [...TRANSFIGURED_GEMS.r, ...TRANSFIGURED_GEMS.g, ...TRANSFIGURED_GEMS.b]
    expect(all.filter(n => / of Trarthus$/.test(n))).toEqual([])
    expect(new Set(all).size).toBe(all.length)
  })
})
