// Loot › Your rules, drawn: the list judges a rule by this game's conditions,
// as the builder and the written filter do. In PoE 2 a waystone tier rule read
// "A condition has a value the game can't read".
import { afterEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'

vi.hoisted(() => {
  // The shared UI sets its scale and theme on the page as it loads.
  const el = { dataset: {}, style: { setProperty () {} }, classList: { toggle () {}, add () {}, remove () {} }, setAttribute () {}, appendChild () {} }
  Object.assign(globalThis, { document: { documentElement: el, body: el, head: el, createElement: () => ({ ...el }), addEventListener () {}, removeEventListener () {} }, window: { innerHeight: 1080, innerWidth: 1920, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {} }) } })
})
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: { onEvent: () => ({ abort () {} }), proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: [] } }), poeWebApi: () => 'www.pathofexile.com', saveConfig () {}, saveConfigQuietly () {} }))
// Only the list is under test.
vi.mock('@/web/woke/loot-filter/RuleBuilder.vue', () => ({ default: { render: () => null } }))
vi.mock('@/web/woke/loot-filter/LabelPreview.vue', () => ({ default: { render: () => null } }))

const { lootGame } = await import('@/web/woke/loot-filter/loot-game')
const { default: OwnRulesPage } = await import('@/web/woke/loot-filter/OwnRulesPage.vue')

afterEach(() => { lootGame.value = 'poe1' })

async function list (game: 'poe1' | 'poe2', key: string, op: string, value: string) {
  lootGame.value = game
  const rule = { id: 1, name: 'Mine', on: true, conditions: [{ key, op, count: null, values: [value] }], visibility: 'Show', patch: {} }
  const app = createSSRApp({ render: () => h(OwnRulesPage as never, { store: { doc: { value: null } }, config: { rules: [rule] } } as never) })
  return (await renderToString(app)).replace(/&gt;/g, '>').replace(/&#39;/g, "'")
}

describe('Your rules, the list', () => {
  it('PoE 2: waystone tier reads as a rule, map tier as a mistake', async () => {
    const good = await list('poe2', 'WaystoneTier', '>=', '14')
    expect(good).toContain('Waystone tier >= 14')
    expect(good).not.toContain("can't read")
    expect(await list('poe2', 'MapTier', '>=', '14')).toContain("can't read")
  })

  it('PoE 1: the other way round', async () => {
    const good = await list('poe1', 'MapTier', '>=', '14')
    expect(good).toContain('Map tier >= 14')
    expect(good).not.toContain("can't read")
    expect(await list('poe1', 'WaystoneTier', '>=', '14')).toContain("can't read")
  })
})
