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

  it('finds the death recap on the Sessions page', async () => {
    shell.query = 'death recap'
    expect(shell.results.map((r: any) => r.page.id)).toEqual(['farming'])
  })

  it('names Flips on the Market page only where the tool is', async () => {
    const { PAGE_BY_ID, nameOf } = await import('@/web/woke/settings/pages')
    expect(nameOf(PAGE_BY_ID.get('market')!, game)).toBe(game === 'poe1' ? 'Market & flips' : 'Market')
    shell.query = 'flips'
    expect(shell.results.some((r: any) => r.page.id === 'market')).toBe(game === 'poe1')
    shell.query = 'watchlist'
    expect(shell.results.some((r: any) => r.page.id === 'market')).toBe(true)
  })

  it('finds dust and the PoE 1 mechanics only in PoE 1', () => {
    const found = (q: string) => { shell.query = q; return shell.results.map((r: any) => r.page.id) }
    expect(found('Dust per chaos').includes('price-check')).toBe(game === 'poe1')
    expect(found('Betrayal rewards').includes('mechanics')).toBe(game === 'poe1')
    expect(found('Map mod weights').includes('map-mods')).toBe(game === 'poe1')
    expect(found('Map regex')).toContain('map-mods')
    expect(found('Ritual')).toContain('mechanics')
    expect(found('Ultimatum')).toContain('mechanics')
  })

  it('has the Disenchant or sell setting only in PoE 1', async () => {
    const C = await import('@/web/Config')
    const Setting = (await import('@/web/woke/disenchant/DisenchantVerdictSetting.vue')).default
    expect((mountSetup(Setting, { config: C.defaultConfig() }).state as any).here).toBe(game === 'poe1')
  })

  it('Ctrl+Space offers none of them', async () => {
    const { settingEntries } = await import('@/web/woke/search/rows/settings')
    const entries = settingEntries({ widgets: ref([]) } as any, 'settings')
    const ids = entries.map(e => e.id)
    for (const id of hidden) expect(ids).not.toContain(`s:${id}`)
    for (const id of own) expect(ids).toContain(`s:${id}`)
  }, 30_000)
})
