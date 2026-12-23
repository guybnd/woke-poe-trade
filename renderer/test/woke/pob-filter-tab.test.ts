// PoB builds › Filter: its switches are the loot filter's own build rules
// (`buildRules` on the loot filter widget), in both games. In PoE 2 the tab
// read and wrote the settings of the retired PoE 2 editor, so it never showed
// up on a new install, and on an old one its switches changed nothing.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, defineComponent, h, reactive } from 'vue'
import { renderToString } from 'vue/server-renderer'

const app = vi.hoisted(() => {
  // The shared UI sets its scale and theme on the page as it loads.
  const el = { dataset: {}, style: { setProperty () {} }, classList: { toggle () {}, add () {}, remove () {} }, setAttribute () {}, appendChild () {} }
  Object.assign(globalThis, { document: { documentElement: el, body: el, head: el, createElement: () => ({ ...el }), addEventListener () {}, removeEventListener () {} }, window: { innerHeight: 1080, innerWidth: 1920, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {} }) } })
  return { widgets: [] as Array<Record<string, unknown>> }
})
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: { onEvent: () => ({ abort () {} }), proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: (type?: string) => type ? app.widgets.find(w => w.wmType === type) : { widgets: app.widgets, woke: { off: [] } },
  poeWebApi: () => 'www.pathofexile.com',
  saveConfig () {}
}))

const { activeGame } = await import('@/web/woke/game')
const { swapLootGameFields } = await import('@/web/woke/loot-filter/game-fields')
const { default: BuildDetail } = await import('@/web/woke/pob-builds/BuildDetail.vue') as unknown as { default: { setup: (...a: unknown[]) => Record<string, { value: unknown }> } }
const { normalizeLootFilterWidget, seedLootFilterWidget } = await import('@/web/woke/loot-filter/widget')

// The loot filter widget as the app has it once it has started in this game.
function lootWidget (game: 'poe1' | 'poe2') {
  const w = seedLootFilterWidget(1)
  swapLootGameFields(w as never, game)
  normalizeLootFilterWidget(w)
  return reactive(w)
}

// The tab, drawn, and its switches as the template uses them.
async function filterTab (game: 'poe1' | 'poe2', loot: ReturnType<typeof lootWidget>) {
  activeGame.value = game
  app.widgets = [loot as never]
  let got: Record<string, { value: unknown }> = {}
  const Opened = { ...BuildDetail, setup: (props: unknown, ctx: unknown) => { got = BuildDetail.setup(props, ctx); got.tab.value = 'filter'; return got } }
  const entry = { relPath: 'Wand.xml', name: 'Wand' }
  const config = { activeBuild: 'Wand.xml', followChars: {}, followOff: [], pinned: [], loadouts: {}, notes: {} }
  const details = { className: 'Witch', level: 90, skillSets: [], itemSets: [], items: [], trees: [], notes: '' }
  const ssr = createSSRApp(defineComponent({ render: () => h(Opened as never, { entry, config, details }) }))
  ssr.provide('wm', {})
  const html = await renderToString(ssr)
  return { html, got }
}

beforeEach(() => { vi.spyOn(console, 'warn').mockImplementation(() => {}) })

describe('PoB builds › Filter', () => {
  it("PoE 2: shows three switches on a new install, and they are the live filter's", async () => {
    const loot = lootWidget('poe2')
    const { html, got } = await filterTab('poe2', loot)
    expect([...html.matchAll(/data-build2-rule="(\w+)"/g)].map(m => m[1])).toEqual(['uniques', 'bases', 'hideWeapons'])
    const rules = got.poe2Rules.value as Record<string, boolean>
    expect(rules.bases).toBe(false)
    rules.bases = true
    // What compose.ts reads for the written filter.
    expect(loot.buildRules.bases).toBe(true)
  })

  it("PoE 2: the retired editor's switches are left where they are", async () => {
    const loot = lootWidget('poe2') as ReturnType<typeof lootWidget> & { poe2Loot?: unknown }
    loot.poe2Loot = { buildRules: { uniques: false, bases: true, hideWeapons: true } }
    const { got } = await filterTab('poe2', loot)
    expect(got.poe2Rules.value).toMatchObject({ uniques: true, bases: false, hideWeapons: false })
  })

  it('PoE 1: all five switches, as before', async () => {
    const { html } = await filterTab('poe1', lootWidget('poe1'))
    expect([...html.matchAll(/data-build-rule="(\w+)"/g)].map(m => m[1])).toEqual(['gems', 'links', 'uniques', 'bases', 'hideWeapons'])
    expect(html).not.toContain('data-build2-rule')
  })
})
