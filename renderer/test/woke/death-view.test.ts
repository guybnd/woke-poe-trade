// Death recap's list as drawn: the pip, day headings, Mods you die to's counts
// and tick, and PoE 2's price check key cue.
import { describe, expect, it } from 'vitest'
import { barPercent, deathDays, modCountText, modPip, priceCheckKey } from '@/web/woke/death-recap/death-view'
import type { DeathRecord, RunRecord } from '@/web/woke/death-recap/death-log'

const run = (extra: Partial<RunRecord> = {}): RunRecord => ({ key: 'MapWorldsBeach:1', name: 'Beach', level: 83, at: 0, ...extra })

describe('modPip', () => {
  it('PoE 1: read from screen or exact is a full pip', () => {
    expect(modPip(run({ match: 'screen' }), true, false)).toMatchObject({ level: 'full', tip: expect.stringMatching(/^From screen/) })
    expect(modPip(run({ match: 'exact' }), true, false)).toMatchObject({ level: 'full', tip: expect.stringMatching(/^Exact/) })
  })
  it('PoE 1: likely is half, with "1 of 2" in the tip', () => {
    expect(modPip(run({ match: 'likely', candidates: 2 }), true, false)).toEqual({ level: 'half', tip: 'Likely, 1 of 2 maps that fit' })
    expect(modPip(run({ match: 'likely' }), true, false)?.level).toBe('half')
  })
  it('PoE 1: a map with no check is an empty pip, and no map has none', () => {
    expect(modPip(null, true, false)).toEqual({ level: 'none', tip: 'Mods unknown' })
    expect(modPip(null, false, false)).toBeNull()
  })
  it('PoE 2: a waystone matched by tier is half, its tip says why', () => {
    const pip = modPip(run({ match: 'exact', byTier: true }), true, true)
    expect(pip?.level).toBe('half')
    expect(pip?.tip).toMatch(/^Likely\. A waystone doesn't name its map/)
    expect(pip!.tip.length).toBeLessThanOrEqual(150)
    expect(modPip(run({ match: 'likely', candidates: 3 }), true, true)?.tip).toBe('Likely, 1 of 3 waystones that fit')
  })
})

describe('deathDays', () => {
  const now = new Date(2026, 11, 20, 23, 0).getTime()
  const death = (id: string, at: Date): DeathRecord => ({ id, at: at.getTime(), character: 'a', areaId: 'x', key: 'x', runKey: null, name: 'Beach', level: 83, nth: 1, sinceEnterMs: 0, returned: false, voice: null })
  const rows = [
    death('1', new Date(2026, 11, 20, 22, 33)),
    death('2', new Date(2026, 11, 20, 21, 20)),
    death('3', new Date(2026, 11, 19, 23, 14)),
    death('4', new Date(2026, 11, 17, 20, 0))
  ]
  it('groups newest first under Today, Yesterday and a date, with each day\'s count', () => {
    const days = deathDays(rows, rows, now)
    expect(days.map(d => d.title)).toEqual(['Today', 'Yesterday', expect.stringContaining('17')])
    expect(days.map(d => d.deaths)).toEqual([2, 1, 1])
    expect(days[0].rows.map(d => d.id)).toEqual(['1', '2'])
    expect(days[1].date).not.toBe('')
  })
  it('a day cut by paging still counts all its deaths', () => {
    const days = deathDays(rows.slice(0, 1), rows, now)
    expect(days).toHaveLength(1)
    expect(days[0]).toMatchObject({ title: 'Today', deaths: 2 })
  })
})

describe('Mods you die to', () => {
  it('counts read "3 / 5 maps", PoE 2 in waystones', () => {
    expect(modCountText(3, 5)).toBe('3 / 5 maps')
    expect(modCountText(2, 1)).toBe('2 / 1 map')
    expect(modCountText(2, 6, 'waystone')).toBe('2 / 6 waystones')
  })
  it('the usual tick sits at the rate, kept on the bar', () => {
    expect(barPercent(1 / 8)).toBe(12.5)
    expect(barPercent(3)).toBe(100)
    expect(barPercent(0)).toBe(0)
  })
})

describe('priceCheckKey (PoE 2 cue)', () => {
  it('hold key plus key, as set', () => {
    expect(priceCheckKey({ hotkey: 'D', hotkeyHold: 'Ctrl' })).toBe('Ctrl + D')
    expect(priceCheckKey({ hotkey: 'F', hotkeyHold: 'Alt' })).toBe('Alt + F')
  })
  it('no key: none to show', () => {
    expect(priceCheckKey({ hotkey: null, hotkeyHold: 'Ctrl' })).toBeNull()
    expect(priceCheckKey(undefined)).toBeNull()
  })
  it('only the key that stays open (the default): that one', () => {
    expect(priceCheckKey({ hotkey: null, hotkeyHold: 'Ctrl', hotkeyLocked: 'Ctrl + D' })).toBe('Ctrl + D')
  })
})
