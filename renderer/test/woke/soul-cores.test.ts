// Imbue it?: which supports a Soul Core can roll on a skill (built from the
// game's files), the odds, and the average against real poe.ninja prices.
import { describe, expect, it } from 'vitest'
import data from '../../public/data/soul-cores.json'
import { coreResult, CORES, imbueResults, MIN_LISTINGS, rankSkills, readImbuedLines, rollGroups, type SoulCoreData } from '@/web/woke/soul-cores/imbue'
import { cleanLevel20 } from '@/web/woke/soul-cores/clean-price'
import { matchTypes, supports, NEVER_DROP } from '../../scripts/build-soul-cores.mjs'
import gemSources from '@/web/woke/pob-builds/gem-sources.json'
import ninja from './fixtures/ninja-imbued-cyclone-clarity.json'

const DATA = data as SoulCoreData
const BAD = ['Constriction', 'Destitution', 'Diminishment', 'Disempower', 'Encumbrance', 'Impotence', 'Lethargy', 'Mediocrity', 'Nullification', 'Penance', 'Poverty', 'Taxation']
const fits = (skill: string) => DATA.skills[skill].s.map(i => DATA.supports[i])
const names = (skill: string) => fits(skill).map(s => s.name)
const core = (id: string) => CORES.find(c => c.id === id)!

// poe.ninja on 2026-12-05 (Covens): the cores in chaos, Cyclone and Clarity's imbued rows.
const PRICES = readImbuedLines(ninja.lines)
const CORE_PRICES = { instability: 987.3, might: 3678, finesse: 3048, intellect: 2969 }

describe('soul core data from the game files', () => {
  it('has the twelve bad outcomes, colourless, and no exceptional or skill-granting supports', () => {
    expect(DATA.supports.filter(s => s.bad).map(s => s.name.replace(/ Support$/, '')).sort()).toEqual(BAD)
    expect(DATA.supports.filter(s => s.bad).every(s => s.colour === 'w')).toBe(true)
    const all = DATA.supports.map(s => s.name)
    for (const never of ['Empower Support', 'Enlighten Support', 'Awakened Spell Echo Support', 'Living Lightning Support', 'Predator Support', 'Flamewood Support', 'Cast when Damage Taken Support', ...NEVER_DROP]) {
      expect(all).not.toContain(never)
    }
    expect(new Set(all).size).toBe(all.length)
  })

  it('every support it rolls is one a quest or vendor hands out (so it drops)', () => {
    const sources = gemSources as Record<string, { s: unknown[] }>
    const unsourced = DATA.supports.filter(s => !s.bad && !(sources[s.name]?.s.length)).map(s => s.name)
    expect(unsourced).toEqual([])
  })

  it('fits supports by the link rules: Cyclone takes melee supports, not spell ones', () => {
    const c = names('Cyclone')
    expect(c).toEqual(expect.arrayContaining(['Fortify Support', 'Melee Physical Damage Support', 'Cast while Channelling Support', 'Increased Critical Damage Support']))
    expect(c).not.toContain('Spell Echo Support')
    expect(c).not.toContain('Iron Will Support')
    expect(fits('Cyclone').filter(s => s.bad)).toHaveLength(12)
  })

  it('bad outcomes follow the link rules too: an aura can only roll 7 of the 12', () => {
    const bad = fits('Clarity').filter(s => s.bad).map(s => s.name.replace(/ Support$/, ''))
    expect(bad.sort()).toEqual(['Constriction', 'Diminishment', 'Disempower', 'Encumbrance', 'Lethargy', 'Penance', 'Taxation'])
  })

  it('has transfigured gems under their own names', () => {
    expect(DATA.skills['Cyclone of Tumult']).toBeDefined()
    expect(DATA.skills['Shock Nova of Procession']).toBeDefined()
  })

  it('reads postfix skill type lists the way the game does', () => {
    const t = (...x: string[]) => new Set(x)
    // Iron Will: DegenOnlySpellDamage, ThresholdJewelSpellDamage, Spell AND Damage.
    const iw = ['DegenOnlySpellDamage', 'ThresholdJewelSpellDamage', 'Spell', 'Damage', 'AND']
    expect(matchTypes(iw, t('Spell', 'Damage'))).toBe(true)
    expect(matchTypes(iw, t('Spell'))).toBe(false)
    expect(matchTypes(iw, t('Attack', 'Damage'))).toBe(false)
    // Multistrike excludes "CreatesMinion NOT ... AND" style lists.
    expect(matchTypes(['Vaal', 'NonRepeatable', 'CreatesMinion', 'NOT', 'AND'], t('Vaal'))).toBe(true)
    expect(supports({ allowed: ['Attack'], excluded: [], ignoreMinion: false, notMelee: false }, { types: ['Spell', 'Minion'], minionTypes: ['Attack'] })).toBe(true)
    expect(supports({ allowed: ['Attack'], excluded: [], ignoreMinion: true, notMelee: false }, { types: ['Spell', 'Minion'], minionTypes: ['Attack'] })).toBe(false)
    expect(supports({ allowed: [], excluded: [], ignoreMinion: false, notMelee: true }, { types: ['Attack', 'Melee'], minionTypes: [] })).toBe(false)
  })
})

describe('imbue odds and prices', () => {
  const input = { skill: 'Cyclone', data: DATA, prices: PRICES, corePrices: CORE_PRICES, cleanGem: 127 }

  it('gives each core its own pool: bad rolls are 12 of the supports that fit', () => {
    const might = coreResult(input, core('might'))!
    expect(might.bad).toBe(12)
    expect(might.outcomes.filter(o => !o.bad).every(o => DATA.supports.find(s => s.name === `${o.support} Support`)?.colour === 'r')).toBe(true)
    expect(might.badChance).toBeCloseTo(12 / (might.good + 12))
    const inst = coreResult(input, core('instability'))!
    expect(inst.good).toBeGreaterThan(might.good * 2)
    expect(inst.badChance).toBeLessThan(0.15)
    expect(might.badChance).toBeGreaterThan(0.25)
  })

  it('prices outcomes from poe.ninja, and rows with too few listings count as 0', () => {
    const inst = coreResult(input, core('instability'))!
    const by = Object.fromEntries(inst.outcomes.map(o => [o.support, o]))
    expect(by.Fortify.chaos).toBe(26374)
    // Endurance Charge on Melee Stun: 2 listings at 78,408c, a joke ask.
    expect((ninja.lines.find((l: { name: string, variant: string }) => l.name === 'Cyclone' && l.variant === 'Endurance Charge on Melee Stun') as { listingCount: number }).listingCount).toBeLessThan(MIN_LISTINGS)
    expect(PRICES.has('Cyclone|Endurance Charge on Melee Stun')).toBe(false)
    expect(by['Endurance Charge on Melee Stun'].chaos).toBeNull()
    expect(inst.outcomes[0].support).toBe('Fortify')
    expect(inst.outcomes.at(-1)!.bad).toBe(true)
    const sum = inst.outcomes.reduce((a, o) => a + o.chance * (o.chaos ?? 0), 0)
    expect(inst.average).toBeCloseTo(sum)
    expect(inst.profit).toBeCloseTo(inst.average - 987.3 - 127)
    const spend = 987.3 + 127
    expect(inst.profitChance).toBeCloseTo(inst.outcomes.filter(o => (o.chaos ?? 0) > spend).length / inst.outcomes.length)
  })

  it('ranks the cores by profit: Instability pays on Cyclone today, the colour cores lose', () => {
    const r = imbueResults(input)
    expect(r.map(x => x.core)[0]).toBe('instability')
    expect(r[0].profit!).toBeGreaterThan(0)
    expect(r.slice(1).every(x => x.profit! < 0)).toBe(true)
  })

  it('a core with no price still lists its odds, ranked last', () => {
    const r = imbueResults({ ...input, corePrices: { might: 3678 } })
    expect(r[0].core).toBe('might')
    expect(r.slice(1).every(x => x.profit == null && x.profitChance == null)).toBe(true)
  })

  it('has nothing for a skill it does not know', () => {
    expect(imbueResults({ ...input, skill: 'Not A Gem' })).toEqual([])
  })

  it('values the clean gem at your quality, else the closest under it', () => {
    const v = (level: number, quality: number, chaos: number, corrupted = false) => ({ key: '', vaal: false, level, quality, corrupted, chaos, own: false })
    const rows = [v(20, 0, 70), v(20, 20, 127), v(20, 20, 300, true), v(1, 20, 5)]
    expect(cleanLevel20(rows, 20)).toBe(127)
    expect(cleanLevel20(rows, 15)).toBe(70)
    expect(cleanLevel20(rows, 23)).toBe(127)
    expect(cleanLevel20([v(1, 0, 1)], 20)).toBeNull()
  })

  it('ranks skills for one core: priced ones by profit, a skill with no clean price last', () => {
    const clean = (skill: string) => skill === 'Cyclone' ? 127 : skill === 'Clarity' ? null : 1
    const rows = rankSkills({ data: DATA, prices: PRICES, corePrices: CORE_PRICES }, 'instability', clean)
    // Only Cyclone has imbued prices in the fixture: it pays, the rest average 0 and lose.
    expect(rows[0].skill).toBe('Cyclone')
    expect(rows[0].result.profit!).toBeGreaterThan(0)
    expect(rows[0].result.profit).toBeCloseTo(coreResult(input, core('instability'))!.profit!)
    const clarity = rows.find(r => r.skill === 'Clarity')!
    expect(clarity.clean).toBeNull()
    expect(clarity.result.profit).toBeNull()
    expect(rows.indexOf(clarity)).toBeGreaterThan(rows.findLastIndex(r => r.result.profit != null))
    expect(rows.length).toBe(Object.keys(DATA.skills).length)
    // Might rolls only red supports: a blue skill with no red support that fits drops out.
    const might = rankSkills({ data: DATA, prices: PRICES, corePrices: CORE_PRICES }, 'might', clean)
    expect(might.length).toBeLessThanOrEqual(rows.length)
    expect(might.every(r => r.result.core === 'might')).toBe(true)
  })
})

describe('an opened row\'s rolls (soul-rolls A)', () => {
  it('shows the first good supports, folds the rest and lists every bad one as a chip', () => {
    const outcomes = coreResult({ skill: 'Cyclone', data: DATA, prices: PRICES, corePrices: CORE_PRICES, cleanGem: 127 }, core('instability'))!.outcomes
    const good = outcomes.filter(o => !o.bad)
    const shut = rollGroups(outcomes, 6, false)
    expect(shut.good.map(o => o.support)).toEqual(good.slice(0, 6).map(o => o.support))
    expect(shut.more).toBe(good.length - 6)
    expect(shut.bad.map(o => o.support).sort()).toEqual(BAD)
    // Open: every good support in place, the fold count unchanged.
    const open = rollGroups(outcomes, 6, true)
    expect(open.good.length).toBe(good.length)
    expect(open.more).toBe(shut.more)
  })

  it('has no fold when every good support fits', () => {
    const outcomes = [{ support: 'Empower', colour: 'r' as const, bad: false, chance: 0.5, chaos: null }, { support: 'Lethargy', colour: 'r' as const, bad: true, chance: 0.5, chaos: null }]
    expect(rollGroups(outcomes, 6, false)).toMatchObject({ more: 0, good: [{ support: 'Empower' }], bad: [{ support: 'Lethargy' }] })
  })
})
