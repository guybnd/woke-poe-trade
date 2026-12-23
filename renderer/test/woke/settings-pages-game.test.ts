/* eslint-disable @typescript-eslint/no-explicit-any -- the window's own setup state */
// Settings lists and finds the pages this game has tools for.
import { ref } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { mountSetup, stubPage } from '../helpers/mount-setup'

const POE1_PAGES = ['lab', 'challenges', 'essence-scan', 'atlas', 'stacked-decks']
const POE2_PAGES = ['runeshape-scan']

describe.each([['poe1', POE2_PAGES, POE1_PAGES], ['poe2', POE1_PAGES, POE2_PAGES]] as const)('Settings in %s', (game, hidden, own) => {
  let shell: any
  beforeEach(async () => {
    vi.resetModules()
    stubPage()
    const g = await import('@/web/woke/game')
    g.activeGame.value = game
    g.hideForGame(game)
    ;(await import('@/assets/data')).useGameData(game)
    const C = await import('@/web/Config')
    C.updateConfig(C.defaultConfig())
    const SettingsShell = (await import('@/web/woke/settings/SettingsShell.vue')).default
    const wm = { active: { value: true }, setFlag () {}, hide () {}, widgets: { value: [] } }
    shell = mountSetup(SettingsShell, { widget: { wmId: 1, wmType: 'settings', wmFlags: [] } }, { wm }).state
  }, 60_000)

  it('has no page for a tool only the other game has', async () => {
    const { PAGES } = await import('@/web/woke/settings/pages')
    const listed = shell.nav.flatMap((s: any) => s.items.map((i: any) => i.page.id))
    expect(PAGES.map(p => p.id).filter(id => !listed.includes(id))).toEqual(hidden)
    expect(listed).toEqual(expect.arrayContaining([...own, 'map-mods', 'price-check', 'market', 'game']))
  })

  it('finds none of them either', () => {
    const found = (q: string) => { shell.query = q; return shell.results.map((r: any) => r.page.id) }
    expect(found('MEDS').includes('essence-scan')).toBe(game === 'poe1')
    expect(found('Gilded runes').includes('runeshape-scan')).toBe(game === 'poe2')
  })

  it('tells of map scan only where Map mods has it', async () => {
    const { MODULES } = await import('@/web/woke/modules')
    expect(MODULES.find(m => m.id === 'map-mods')!.description.includes('map scan')).toBe(game === 'poe1')
    shell.query = 'map scan'
    expect(shell.results.some((r: any) => r.page.id === 'map-mods')).toBe(game === 'poe1')
    shell.query = 'death recap'
    expect(shell.results.some((r: any) => r.page.id === 'map-mods')).toBe(true)
  })

  it('Ctrl+Space offers none of them', async () => {
    const WidgetSearch = (await import('@/web/woke/search/WidgetSearch.vue')).default
    const { state, unmount } = mountSetup(WidgetSearch, { config: { wmId: 1, wmType: 'woke-search', wmWants: 'hide', anchor: { pos: 'cc', x: 50, y: 50 } } }, { wm: { widgets: ref([]), active: ref(false) } })
    const entries = state.settingEntries('settings')
    expect(entries.find((e: any) => e.id === 's:map-mods').about.includes('map scan')).toBe(game === 'poe1')
    const ids = entries.map((e: any) => e.id)
    for (const id of hidden) expect(ids).not.toContain(`s:${id}`)
    for (const id of own) expect(ids).toContain(`s:${id}`)
    unmount()
  }, 30_000)
})
