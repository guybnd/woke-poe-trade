// Session story after an app restart: the log's tail is read again, and only
// what came after the last saved map counts. The real widget and store; the
// log file, the saved docs and the UI around it are stand-ins.
import { beforeEach, afterEach, expect, it, vi } from 'vitest'

process.env.TZ = 'Australia/Melbourne'
const docs = new Map<string, unknown>()
let tail: { path: string | null, lines: string[] } = { path: null, lines: [] }
let emit: (l: Array<{ line: string, at: number, ev: null }>) => void = () => {}
const node = () => ({ children: [] as unknown[] })
const el = (): any => ({ style: { setProperty () {}, removeProperty () {} }, classList: { add () {}, remove () {}, toggle () {} }, dataset: {}, setAttribute () {}, appendChild () {}, addEventListener () {}, removeEventListener () {}, querySelector: () => null, querySelectorAll: () => [] })
vi.stubGlobal('Element', class {})
vi.stubGlobal('window', { innerHeight: 1080, innerWidth: 1920, devicePixelRatio: 1, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {}, removeEventListener () {} }) })
vi.stubGlobal('document', { ...el(), documentElement: el(), body: el(), head: el(), createElement: el })

vi.mock('@/web/woke/shared/host', async (orig) => ({
  ...(await orig() as object),
  hostRequest: async (name: string, p: any) => {
    if (name === 'doc-put') { docs.set(`${p.collection}/${p.key}`, structuredClone(p.value)); return null }
    return structuredClone(docs.get(`${p?.collection}/${p?.key}`) ?? null)
  }
}))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: { value: 'L' } }) }))
vi.mock('@/web/woke/shared/game-log', async (orig) => ({
  ...(await orig() as object),
  followGameLog: (o: any) => { o.onTail(tail); emit = (l) => o.onLines(l, true); return () => {} }
}))

const at = (t: string) => new Date(`2026-11-05T${t}`).getTime()
const area = (t: string, id: string, seed: string, level = 83) => `2026/11/05 ${t} 18884906 1186a8a3 [DEBUG Client 34092] Generating level ${level} area "${id}" with seed ${seed}`
const slain = (t: string) => `2026/11/05 ${t} 18884906 1186a8a3 [INFO Client 34092] : whekq has been slain.`
const rec = (key: string, name: string, from: string, to: string, min: number, deaths: number) => ({ key, name, areaLevel: 83, enteredAt: at(from), leftAt: at(to), mapMs: min * 60_000, deaths, npcs: [], char: null, className: null, charLevel: null, levelsGained: 0 })

const GAMES = {
  poe1: { hideout: 'HideoutChurch', maps: [['MapWorldsStrand', 'Strand'], ['MapWorldsCemetery', 'Cemetery'], ['MapWorldsFortress', 'Fortress'], ['MapWorldsAtoll', 'Atoll']] },
  poe2: { hideout: 'HideoutFelled', maps: [['MapAlpineRidge', 'Alpine Ridge'], ['MapBluff', 'Bluff'], ['MapUniqueLake', 'The Fractured Lake'], ['MapCrypt', 'Crypt']] }
} as const

beforeEach(() => { vi.resetModules(); docs.clear(); vi.useFakeTimers({ toFake: ['Date'] }); vi.setSystemTime(at('21:17:00')) })
afterEach(() => { vi.useRealTimers() })

it.each(['poe1', 'poe2'] as const)('%s: a map gone back into is not added again; a later visit and the map left open are', { timeout: 60_000 }, async (game) => {
  const { hideout, maps: [a, b, c, d] } = GAMES[game]
  const { createRenderer, h, nextTick, reactive, ref, ssrContextKey } = await import('vue')
  const { activeGame } = await import('@/web/woke/game')
  activeGame.value = game
  if (game === 'poe2') {
    ;(await import('@/assets/data')).useGameData('poe2')
    const { poe2AreaRules } = await import('@/web/woke/poe2/area-rules')
    const { loadPoe2Areas } = await import('@/assets/data/poe2/areas')
    ;(await import('@/web/woke/shared/area-rules')).useAreaRules(poe2AreaRules(await loadPoe2Areas()))
  }
  const { nightsCollection, RECENT_MAPS_KEY } = await import('@/web/woke/shared/map-history')
  const { default: Story } = await import('@/web/woke/session-story/WidgetSessionStory.vue')
  const { initSessionStoryWidget } = await import('@/web/woke/session-story/widget')
  const { useNights } = await import('@/web/woke/session-story/store')

  // Saved before the restart: map A in 5 minutes, B, then A again for 4 with a
  // death. From there straight into C, still open when the app closed.
  docs.set(`${nightsCollection()}/${RECENT_MAPS_KEY}`, [
    rec(`${b[0]}:12`, b[1], '21:07:00', '21:10:00', 3, 0),
    rec(`${a[0]}:11`, a[1], '21:01:00', '21:15:00', 9, 1)
  ])
  tail = {
    path: 'Client.txt',
    lines: [
      area('21:01:00', a[0], '11'),
      area('21:06:00', hideout, '1', 68),
      area('21:07:00', b[0], '12'),
      area('21:10:00', hideout, '1', 68),
      area('21:11:00', a[0], '11'),
      slain('21:12:00'),
      area('21:15:00', c[0], '13')
    ]
  }

  const { createApp } = createRenderer<any, any>({
    insert () {}, remove () {}, createElement: node, createText: node, createComment: node, setText () {}, setElementText () {},
    parentNode: () => null, nextSibling: () => null, patchProp () {}
  })
  const config = reactive(initSessionStoryWidget(1) as any)
  const app = createApp({ render: () => h({ ...(Story as any), render: () => null, ssrRender: undefined }, { config }) } as never)
  app.provide('wm', { active: ref(false), widgets: ref([]), show () {}, hide () {}, size: ref({ width: 1920, height: 1080 }) } as never)
  app.provide(ssrContextKey, {} as never)
  app.config.warnHandler = () => {}
  const settle = async () => { for (let i = 0; i < 10; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 2)) } }
  app.mount(node())
  await settle()
  // After the restart: out of C, into A a third time for 2 minutes, then D.
  for (const line of [area('21:18:00', hideout, '1', 68), area('21:19:00', a[0], '11'), area('21:21:00', hideout, '1', 68), area('21:22:00', d[0], '14')]) {
    emit([{ line, at: Date.now(), ev: null }])
  }
  await settle()
  const got = Object.fromEntries(useNights().maps.value.map(m => [m.name, [m.mapMs / 60_000, m.deaths]]))
  expect(got).toEqual({ [a[1]]: [11, 1], [b[1]]: [3, 0], [c[1]]: [3, 0] })
})
