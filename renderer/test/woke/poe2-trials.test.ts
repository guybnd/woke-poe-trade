import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { afflictionDanger, chaosDanger, chaosFamilies, trialsLookup, uniqueAfflictions } from '@/web/woke/search/poe2/trials-guide'
import type { TrialsFile } from '@/web/woke/search/poe2/trials-guide'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const file = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/trials.json'), 'utf8')) as TrialsFile
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: null, now: 0, league: null }
const look = trialsLookup(file)

describe('PoE 2 trial guide', () => {
  it('reads every Trial of Chaos modifier by family, tiers in order', () => {
    const fams = chaosFamilies(file.chaos)
    expect(fams.length).toBeGreaterThan(30)
    const res = fams.find(f => f.family === 'Reduced Resistances')!
    expect(res.tiers.map(t => t.tier)).toEqual([1, 2, 3, 4, 5])
    expect(file.chaos.every(m => !/[{}\r]/.test(m.text))).toBe(true)
  })
  it('rates by tier, wagers as rewards, majors as deadly', () => {
    expect(chaosDanger({ family: 'Drought', tier: 1 })).toBe('Mild')
    expect(chaosDanger({ family: 'Drought', tier: 3 })).toBe('Care')
    expect(chaosDanger({ family: 'Drought', tier: 5 })).toBe('Deadly')
    expect(chaosDanger({ family: 'Wager of Rarity', tier: 1 })).toBe('Reward')
    expect(afflictionDanger({ major: true })).toBe('Deadly')
  })
  it('keeps same-name afflictions that do different things, drops exact repeats', () => {
    const scythes = uniqueAfflictions(file.afflictions).filter(a => a.name === 'Ghastly Scythe')
    expect(scythes.length).toBe(new Set(scythes.map(a => a.text)).size)
    expect(file.afflictions.some(a => a.name === '[UNUSED]')).toBe(false)
  })
  it('"trial of chaos" lists the modifiers; a name gives its tiers', () => {
    expect(look('trial of chaos', ctx)[0].name).toBe('Trial of Chaos modifiers')
    expect(look('ultimatum', ctx)[0].name).toBe('Trial of Chaos modifiers')
    const [card] = look('reduced resist', ctx)
    expect(card.name).toBe('Reduced Resistances')
    expect(card.sections[0].table!.rows).toHaveLength(5)
  })
  it('"afflictions" and "barya" list the Sekhemas afflictions; a name gives one', () => {
    expect(look('afflictions', ctx)[0].name).toBe('Trial of the Sekhemas afflictions')
    expect(look('barya', ctx)[0].name).toBe('Trial of the Sekhemas afflictions')
    expect(look('corrosive', ctx)[0].sub).toBe('Major affliction · Deadly')
  })
  it('stays quiet on common words', () => {
    for (const q of ['chaos orb', 'chaos', 'fire', 'ice nova']) expect(look(q, ctx), q).toEqual([])
  })
})
