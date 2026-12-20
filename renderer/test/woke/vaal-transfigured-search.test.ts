// "vaal <gem>" for a transfigured gem: its Vaal form is poe.ninja's "Vaal Ice
// Nova (Ice Nova of Frostbolts)" row (real Covens rows). Before, only "Vaal
// Ice Nova of Frostbolts" was looked for, so the card said "no Vaal form".
import { describe, it, expect } from 'vitest'
import { PICKS_BLOCKS } from '../helpers/covens-picks-price'
import { isVaalTransfiguredOf, vaalGemLookup } from '@/web/woke/search/lookups/vaal-gem'

const items = PICKS_BLOCKS.filter(b => b.type === 'SkillGem')
  .flatMap(b => b.lines.map(l => ({ type: 'SkillGem', name: l.name, variant: l.variant ?? '', chaos: l.chaos })))
const ctx = { price: (name: string) => name === 'Vaal Orb' ? 1 : null, items, tools: new Set<string>(), divine: 234.4, now: 0, league: null }

describe('vaal it, transfigured gems', () => {
  it('finds the Vaal form of a transfigured gem', () => {
    const [card] = vaalGemLookup('vaal ice nova of frostbolts', ctx)
    expect(card.name).toBe('Ice Nova of Frostbolts 20/20: Vaal it?')
    const outcomes = card.sections[1].table!.rows.map(r => ({ label: (r.cells[0] as { text: string }).text, chaos: r.chaos }))
    // Vaal Ice Nova (Ice Nova of Frostbolts) 20/20c: 309.8c.
    expect(outcomes).toContainEqual({ label: 'Vaal form', chaos: 309.8 })
  })

  it('the plain gem keeps its own Vaal form only', () => {
    expect(isVaalTransfiguredOf('Vaal Ice Nova (Ice Nova of Frostbolts)', 'Ice Nova of Frostbolts')).toBe(true)
    expect(isVaalTransfiguredOf('Vaal Ice Nova (Ice Nova of Frostbolts)', 'Ice Nova')).toBe(false)
    expect(isVaalTransfiguredOf('Vaal Ice Nova', 'Ice Nova of Frostbolts')).toBe(false)
  })
})
