import { describe, it, expect } from 'vitest'
import { nextBoss, pinnedReadouts, pinnedStep, pinsTick } from '@/web/woke/campaign/pins'
import type { PinInputs } from '@/web/woke/campaign/pins'
import type { CampaignRun } from '@/web/woke/campaign/run-timer'
import { migrateCampaign } from '@/web/woke/campaign/widget'
import { areaHint, DEFAULT_ROUTE_OPTIONS } from '@/web/woke/campaign/route-parse'
import { bundledRoute } from '@/web/woke/campaign/route-data'
import type { CampaignWidget } from '@/web/woke/campaign/widget'

const NOW = 1_000_000_000

function run (over: Partial<CampaignRun> = {}): CampaignRun {
  return {
    id: 1, startedAt: 0, elapsedMs: 600_000, runningSince: null, act: 4, zone: 'Highgate', zoneSinceMs: 540_000,
    charName: 'A', className: 'Witch', level: 34, splits: [], finished: false, marks: [], ...over
  } as CampaignRun
}

function inputs (over: Partial<PinInputs>): PinInputs {
  return { pins: [], run: run(), cmp: null, bosses: true, now: NOW, delta: null, actMs: null, level: null, xp: null, step: null, ...over }
}

describe('campaign pinned readouts', () => {
  it('puts the step and its hint in the shelf line, not on the icon (pick 2)', () => {
    const real = { step: 'ascend late?: find corpses', hint: "Optional: Artificer's Orb in side-path nearby" }
    expect(pinnedReadouts(inputs({ pins: ['hint', 'step', 'level'], level: 25, ...real })).map(r => r.id)).toEqual(['level'])
    expect(pinnedStep({ pins: ['hint', 'step'], ...real })).toEqual({ text: real.step, sub: real.hint })
    expect(pinnedStep({ pins: ['step'], ...real })).toEqual({ text: real.step, sub: null })
    expect(pinnedStep({ pins: ['step', 'hint'], step: 'Kill Brutus', hint: null })).toEqual({ text: 'Kill Brutus', sub: null })
    expect(pinnedStep({ pins: ['hint'], ...real })).toBeNull()
  })

  it('keeps each time at a set width, so ticking moves nothing', () => {
    const out = pinnedReadouts(inputs({ pins: ['run', 'act', 'zone', 'level'], actMs: 5_814_000, level: 25, xp: { diff: -3, band: 'ok' } }))
    expect(out.map(r => [r.text, r.minCh])).toEqual([['10:00', 7], ['act 1:36:54', 11], ['zone 1:00', 9], ['Lv 25 −3', 8]])
    for (const r of out) expect(r.text.length).toBeLessThanOrEqual(r.minCh!)
  })

  it('pins the hint once for those who pin the step', () => {
    const w = { pins: ['level', 'step'] } as unknown as CampaignWidget
    migrateCampaign(w)
    expect(w.pins).toEqual(['level', 'step', 'hint'])
    w.pins = ['level', 'step']
    migrateCampaign(w)
    expect(w.pins).toEqual(['level', 'step'])
    const other = { pins: ['run'] } as unknown as CampaignWidget
    migrateCampaign(other)
    expect(other.pins).toEqual(['run'])
  })

  it('shows nothing unless pinned', () => {
    expect(pinnedReadouts(inputs({ delta: -5000, level: 34, step: 'x' }))).toEqual([])
  })

  it('keeps a fixed order, whatever order they were pinned in', () => {
    const out = pinnedReadouts(inputs({ pins: ['level', 'zone', 'run'], level: 3 }))
    expect(out.map(r => r.id)).toEqual(['run', 'zone', 'level'])
    expect(out[1].text).toBe('zone 1:00')
  })

  it('leaves out times with no run or a finished one, and keeps the rest', () => {
    for (const r of [null, run({ finished: true })]) {
      const out = pinnedReadouts(inputs({ pins: ['run', 'act', 'delta', 'boss', 'zone', 'level'], run: r, level: 34, delta: 1, actMs: 1 }))
      expect(out.map(x => x.id)).toEqual(['level'])
    }
  })

  it('colours the delta and the XP penalty', () => {
    expect(pinnedReadouts(inputs({ pins: ['delta'], delta: -65_000 }))[0].tone).toBe('up')
    expect(pinnedReadouts(inputs({ pins: ['delta'], delta: 65_000 }))[0].tone).toBe('down')
    const low = pinnedReadouts(inputs({ pins: ['level'], level: 30, xp: { diff: -9, band: 'penalty' } }))[0]
    expect(low.text).toBe('Lv 30 −9')
    expect(low.tone).toBe('down')
  })

  it('only ticks for time pins', () => {
    expect(pinsTick(['level', 'step'])).toBe(false)
    expect(pinsTick(['level', 'run'])).toBe(true)
  })
})

describe('campaign next boss', () => {
  it('is the first boss of the act not reached yet', () => {
    expect(nextBoss(run(), null, NOW)).toEqual({ label: 'Kaom', leftMs: null })
    expect(nextBoss(run({ marks: [{ id: 'kaom', totalMs: 1 }] }), null, NOW)?.label).toBe('Daresso')
  })

  it('counts down to your best run reaching it, and goes negative past it', () => {
    const cmp = run({ marks: [{ id: 'kaom', totalMs: 700_000 }] })
    expect(nextBoss(run(), cmp, NOW)?.leftMs).toBe(100_000)
    const out = pinnedReadouts(inputs({ pins: ['boss'], run: run({ elapsedMs: 760_000 }), cmp }))[0]
    expect(out.text).toBe('Kaom +1:00')
    expect(out.tone).toBe('down')
  })

  it('marks the ± and boss countdown ~ when racing a run timed before town and AFK were kept', () => {
    const cmp = run({ marks: [{ id: 'kaom', totalMs: 700_000 }] })
    const out = pinnedReadouts(inputs({ pins: ['delta', 'boss'], delta: -65_000, cmp, approx: true }))
    expect(out.map(o => o.text)).toEqual(['~−1:05', 'Kaom ~1:40'])
    expect(pinnedReadouts(inputs({ pins: ['delta'], delta: -65_000 }))[0].text).toBe('−1:05')
  })

  it('leaves the pin out when boss times are switched off', () => {
    expect(pinnedReadouts(inputs({ pins: ['boss'], bosses: false }))).toEqual([])
  })

  it('has none once the act has no bosses left', () => {
    expect(nextBoss(run({ act: 8, marks: [{ id: 'doedre8', totalMs: 1 }] }), null, NOW)).toBeNull()
  })
})

describe('area hint for the pill', () => {
  const route = bundledRoute(DEFAULT_ROUTE_OPTIONS)
  const hints = route.steps.map(areaHint)

  it('takes the where-to-go line', () => {
    expect(hints).toContain('Usually ↗')
  })

  it('never shows shopping, chat commands or level notes', () => {
    for (const h of hints) if (h) expect(h).not.toMatch(/^(Vendor|Buy|Put|Type|Farm Level|High chance)/)
  })
})
