// A strategy run counts device maps only (run-store.ts readRunDays leaves
// logbooks out). The glance bar's count for the same run must not add them.
// The real GlanceBar, with the saved docs as stand-ins.
import { describe, expect, it, vi } from 'vitest'

const T = Date.now() - 3_600_000
const MIN = 60_000
const rec = (key: string, name: string, from: number, to: number) => ({ key, name, areaLevel: 83, enteredAt: T + from * MIN, leftAt: T + to * MIN, mapMs: (to - from) * MIN, deaths: 0, npcs: [], char: null, className: null, charLevel: null, levelsGained: 0 })
const strand = rec('MapWorldsStrand:11', 'Strand', 5, 10)
let recent: unknown[] = []
// Saved at the stash read after Strand: one map.
const glance = { league: 'L', name: 'Strand farm', startAt: T, at: T + 12 * MIN, profitChaos: 100, maps: 1, perHourChaos: null, costPerMapChaos: null, divine: 200, lastMapAt: strand.enteredAt }

const el = (): any => ({ style: { setProperty () {}, removeProperty () {} }, classList: { add () {}, remove () {}, toggle () {} }, dataset: {}, setAttribute () {}, appendChild () {}, addEventListener () {}, removeEventListener () {}, querySelector: () => null, querySelectorAll: () => [] })
vi.stubGlobal('Element', class {})
vi.stubGlobal('window', { innerHeight: 1080, innerWidth: 1920, devicePixelRatio: 1, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {}, removeEventListener () {} }) })
vi.stubGlobal('document', { ...el(), documentElement: el(), body: el(), head: el(), createElement: el })
vi.mock('@/web/Config', async () => {
  const { reactive } = await import('vue')
  const config = reactive({ leagueId: 'L', widgets: [] })
  return { AppConfig: () => config, saveConfig () {}, pushHostConfig () {}, updateConfig () {} }
})
vi.mock('@/web/background/Leagues', async () => {
  const { ref } = await import('vue')
  return { useLeagues: () => ({ selectedId: ref('L') }) }
})
vi.mock('@/web/woke/shared/host', async (orig) => ({
  ...(await orig() as object),
  hostRequest: async (_n: string, p: any) => p?.key === 'recent-maps' ? structuredClone(recent) : p?.key === 'L-run-glance' ? glance : null
}))

async function barCount (maps: unknown[]): Promise<{ bar: number, runs: number }> {
  vi.resetModules()
  recent = maps
  const { createRenderer, h, nextTick, reactive, ssrContextKey } = await import('vue')
  const { default: Bar } = await import('@/web/woke/session-story/GlanceBar.vue')
  const { initSessionStoryWidget } = await import('@/web/woke/session-story/widget')
  const { readRunMaps } = await import('@/web/woke/net-worth/run-store')
  const { emptyRun, mapsIn } = await import('@/web/woke/net-worth/runs')
  const node = () => ({ children: [] })
  const { createApp } = createRenderer<any, any>({
    insert () {}, remove () {}, createElement: node, createText: node, createComment: node, setText () {}, setElementText () {},
    parentNode: () => null, nextSibling: () => null, patchProp () {}
  })
  let state: any
  const props = { map: null, after: null, since: 0, before: 0, editing: false, movable: false, pos: null, last: null, config: reactive(initSessionStoryWidget(1) as any) }
  const app = createApp({ render: () => h({ ...(Bar as any), render: () => null, ssrRender: undefined }, { ...props, ref: (r: any) => { if (r) state = r.$.setupState } }) } as never)
  app.provide(ssrContextKey, {} as never)
  app.config.warnHandler = () => {}
  app.mount(node())
  for (let i = 0; i < 15; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 3)) }
  const run = emptyRun('r', 'L', 'Strand farm', T)
  const out = { bar: state.runMaps, runs: mapsIn(run, await readRunMaps(run, Date.now()), Date.now()) ?? -1 }
  app.unmount()
  return out
}

describe('Glance bar: maps of a strategy run', () => {
  it('a map after the last stash read counts (control)', async () => {
    expect(await barCount([rec('MapWorldsAtoll:12', 'Atoll', 15, 20), strand])).toEqual({ bar: 2, runs: 2 })
  })
  it('a logbook after the last stash read does not', async () => {
    expect(await barCount([rec('ExpeditionKaruiWargraves:13', 'Karui Wargraves', 15, 25), strand])).toEqual({ bar: 1, runs: 1 })
  })
})
