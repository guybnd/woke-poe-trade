// Transfigured gem colours for the Divine Font, built from RePoE's gems.json
// (scripts/build-gem-colors.mjs) instead of GemCheck's list.
import { describe, expect, it } from 'vitest'
// @ts-expect-error plain .mjs build script
import { transfiguredByColor } from '../../scripts/build-gem-colors.mjs'
import { TRANSFIGURED_GEMS } from '@/web/woke/lab-gems/gem-colors'

describe('transfiguredByColor', () => {
  const gem = (name: string, base: string, color: string, extra: Record<string, unknown> = {}) =>
    ({ display_name: name, color, base_item: { display_name: base, release_state: 'released' }, ...extra })

  it('keeps transfigured gems by colour and leaves out the rest', () => {
    const out = transfiguredByColor({
      a: gem('Frost Wall of Encroachment', 'Frost Wall', 'b'),
      b: gem('Frost Wall', 'Frost Wall', 'b'),
      c: gem('Heavy Strike of Trarthus', 'Heavy Strike', 'r'),
      d: gem('Blade Trap of Greatswords', 'Blade Trap', 'g', { base_item: { display_name: 'Blade Trap', release_state: 'unreleased' } }),
      e: gem('Added Fire of Something', 'Added Fire', 'r', { is_support: true }),
      f: gem('Chain Hook of Angling', 'Chain Hook', 'r')
    })
    expect(out).toEqual({ r: ['Chain Hook of Angling'], g: [], b: ['Frost Wall of Encroachment'] })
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
