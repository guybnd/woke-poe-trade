// The glance bar's per hour for the run going, from the glance Net worth
// saved: the same time as Net worth's own dock card (net-worth/runs.ts).
import { afterEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'

const { state } = vi.hoisted(() => ({ state: { glance: null as unknown, time: 'play' } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ leagueId: 'L', widgets: [], woke: { rateTime: state.time } }), saveConfig: () => {} }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => state.glance }))
vi.mock('@/web/woke/shared/net-worth-docs', () => ({ netWorthDocs: () => 'net-worth' }))
vi.mock('@/web/woke/shared/rate-time-now', () => ({ rateTime: () => state.time }))
vi.mock('@/web/woke/dock/dock', () => ({ tickWhile: () => () => {} }))
vi.mock('@/web/woke/session-story/nights', () => ({ useNightList: () => ({ shown: { value: null }, profitOf: () => null }) }))
vi.mock('@/web/woke/session-story/store', () => ({ useNights: () => ({ maps: { value: [] }, loadMaps: async () => {} }) }))
vi.mock('@/web/woke/session-story/GlanceSettings.vue', () => ({ default: {} }))
vi.mock('@/web/woke/ui/WIcon.vue', () => ({ default: {} }))
vi.mock('@/web/woke/ui/WPriceText.vue', () => ({ default: {} }))
vi.mock('@/web/woke/ui/game-icons', () => ({ logMechanic: () => null }))
vi.mock('@/web/woke/ui/drag-spot', () => ({ dragSpot () {} }))

const { default: GlanceBar } = await import('@/web/woke/session-story/GlanceBar.vue')
const { runPerHour } = await import('@/web/woke/net-worth/runs')

const MIN = 60_000
type Bindings = { runRate: { value: number | null } }
async function rate (glance: object): Promise<number | null> {
  state.glance = { league: 'L', name: 'Run', startAt: 0, at: 60 * MIN, timeTo: 60 * MIN, maps: 0, divine: null, ...glance }
  let bindings: Bindings | null = null
  const bar = GlanceBar as unknown as { setup: (props: object, ctx: object) => Bindings }
  const spied = { ...bar, setup: (props: object, ctx: object) => (bindings = bar.setup(props, ctx)) }
  await renderToString(createSSRApp(spied as unknown as Component, { map: null, since: 0, before: 0 }))
  await new Promise(resolve => setTimeout(resolve, 0))
  return bindings!.runRate.value
}
const split = (map: number, hub: number) => ({ map: map * MIN, play: 0, hub: hub * MIN, off: 0 })

afterEach(() => { state.time = 'play' })

describe("the glance bar's per hour for a run", () => {
  it('a crafting run on Play counts its hideout time', async () => {
    expect(await rate({ craft: true, profitChaos: 100, time: split(0, 60) })).toBe(100)
    // 10 min in a map between crafting: over the whole hour, not those 10 min.
    expect(await rate({ craft: true, profitChaos: 100, time: split(10, 50) })).toBe(100)
  })

  it('a run of maps leaves it out, unless the setting counts it', async () => {
    const run = { profitChaos: 100, time: split(30, 30) }
    expect(await rate(run)).toBe(200)
    expect(await rate(run)).toBe(runPerHour(100, 60 * MIN, run.time, 'play'))
    state.time = 'hub'
    expect(await rate(run)).toBe(100)
  })

  it('without Client.txt: the clock', async () => {
    expect(await rate({ profitChaos: 50 })).toBe(50)
  })
})
