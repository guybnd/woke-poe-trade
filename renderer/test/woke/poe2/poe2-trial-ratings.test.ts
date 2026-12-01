import { describe, it, expect, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import {
  afflictionRating, chaosKey, chaosRating, sekhemasKey, trialRatingOf, trialsLookup, withTrialRating
} from '@/web/woke/search/poe2/trials-guide'
import type { TrialRating, TrialsFile } from '@/web/woke/search/poe2/trials-guide'
import { defaultPoe2State, poe2State } from '@/web/woke/map-mods/poe2/state'
import type { Poe2MapModsState } from '@/web/woke/map-mods/poe2/state'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const file = JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/trials.json'), 'utf8')) as TrialsFile
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: null, now: 0, league: null }

describe('PoE 2 trial ratings', () => {
  it('defaults to the computed danger with no rating', () => {
    expect(chaosRating({ family: 'Monster Speed', tier: 5 })).toBe('Deadly')
    expect(chaosRating({ family: 'Monster Speed', tier: 1 }, 5, trialRatingOf({}))).toBe('Mild')
    expect(afflictionRating({ name: 'Veiled Sight', major: true })).toBe('Mild')
  })
  it('the player\'s rating wins, for every tier of the family; wagers stay Trade-off', () => {
    const of = trialRatingOf({ [chaosKey('Monster Speed')]: 'Mild', [sekhemasKey('Veiled Sight')]: 'Deadly', [chaosKey('Wager of Rarity')]: 'Deadly' })
    expect(chaosRating({ family: 'Monster Speed', tier: 5 }, 5, of)).toBe('Mild')
    expect(chaosRating({ family: 'Monster Speed', tier: 1 }, 5, of)).toBe('Mild')
    expect(chaosRating({ family: 'Reduced Resistances', tier: 5 }, 5, of)).toBe('Deadly')
    expect(chaosRating({ family: 'Wager of Rarity', tier: 1 }, 5, of)).toBe('Trade-off')
    expect(afflictionRating({ name: 'Veiled Sight', major: true }, of)).toBe('Deadly')
  })
  it('ignores junk a hand-edited config holds', () => {
    const of = trialRatingOf({ [chaosKey('Monster Speed')]: 'bad', x: 3 })
    expect(of(chaosKey('Monster Speed'))).toBeUndefined()
    expect(trialRatingOf(null)('x')).toBeUndefined()
  })
  it('keeps a pick even when it is the default; picking it again clears it', () => {
    const k = chaosKey('Monster Speed')
    const one = withTrialRating({}, k, 'Care')
    expect(one).toEqual({ [k]: 'Care' })
    // The default is the top tier's Deadly: saving it makes every tier Deadly.
    const deadly = withTrialRating(one, k, 'Deadly')
    expect(deadly).toEqual({ [k]: 'Deadly' })
    expect(chaosRating({ family: 'Monster Speed', tier: 1 }, 5, trialRatingOf(deadly))).toBe('Deadly')
    expect(withTrialRating(deadly, k, 'Deadly')).toEqual({})
    const other = sekhemasKey('Veiled Sight')
    expect(withTrialRating({ [other]: 'Mild', [k]: 'Care' }, k, 'Care')).toEqual({ [other]: 'Mild' })
  })
  it('fills a missing trials block so old configs stay valid', () => {
    const old = defaultPoe2State() as Partial<Poe2MapModsState>
    delete old.trials
    const owner = { poe2: old as Poe2MapModsState }
    expect(poe2State(owner).trials).toEqual({ ratings: {} })
    const bad = { poe2: { ...defaultPoe2State(), trials: { ratings: null }, tab: 'nope' } as unknown as Poe2MapModsState }
    expect(poe2State(bad).trials.ratings).toEqual({})
    expect(poe2State(bad).tab).toBe('waystone')
    expect(poe2State({ poe2: { ...defaultPoe2State(), tab: 'trials' } }).tab).toBe('trials')
  })
  it('Ctrl+Space cards use the player\'s ratings, read on every search', () => {
    const ratings: Record<string, TrialRating> = {}
    const look = trialsLookup(file, trialRatingOf(ratings))
    const dangerOf = () => look('reduced resist', ctx)[0].sections[0].table!.rows.map(r => r.cells[2])
    expect(dangerOf()).toContain('Deadly')
    ratings[chaosKey('Reduced Resistances')] = 'Mild'
    expect(dangerOf().every(c => c === 'Mild')).toBe(true)

    const overview = look('trial of chaos', ctx)[0].sections[1].table!.rows
    const row = overview.find(r => typeof r.cells[0] === 'object' && /^Reduced Resistances/.test((r.cells[0] as { text: string }).text))!
    expect(row.cells[2]).toBe('Mild')

    ratings[sekhemasKey('Veiled Sight')] = 'Deadly'
    expect(look('veiled sight', ctx)[0].sub).toContain('Deadly')
  })
  it('reads trials.json once for both readers, and again after a failed read', async () => {
    const { loadTrialsFile, trialsFile } = await import('@/web/woke/search/poe2/trials-data')
    let calls = 0
    let fail = true
    vi.stubGlobal('fetch', () => {
      calls++
      return Promise.resolve(fail ? { ok: false, status: 500 } : { ok: true, json: () => Promise.resolve(file) })
    })
    try {
      await expect(loadTrialsFile()).rejects.toThrow('500')
      expect(trialsFile.value).toBeNull()
      fail = false
      const a = loadTrialsFile()
      expect(loadTrialsFile()).toBe(a)
      expect(await a).toBe(file)
      expect(trialsFile.value).toBe(file)
      await loadTrialsFile()
      expect(calls).toBe(2)
    } finally { vi.unstubAllGlobals() }
  })
})
