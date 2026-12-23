// The Hotkeys page lists as "in use" only keys the app registers in this game.
import { expect, it, vi } from 'vitest'
import { activeGame } from '@/web/woke/game'

const el = () => ({ style: { setProperty () {}, removeProperty () {} }, classList: { add () {}, remove () {}, toggle () {} }, dataset: {}, setAttribute () {}, appendChild () {}, addEventListener () {}, removeEventListener () {} })
vi.stubGlobal('document', { ...el(), documentElement: el(), body: el(), head: el(), createElement: el, querySelector: () => null, querySelectorAll: () => [] })
vi.stubGlobal('window', { addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {}, removeEventListener () {} }) })
let poe2 = false
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => poe2 }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), saveConfig: () => {}, pushHostConfig: () => {} }))
const { wokeShortcutsFor, wokeGlobalShortcuts } = await import('@/web/woke/shortcuts')
const { fieldKey, hotkeyFields, hotkeyUses } = await import('@/web/woke/settings/hotkey-fields')
const { normalizeKey } = await import('@/web/woke/ui/hotkey-context')

const w = (wmId: number, wmType: string, o: object) => ({ wmId, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], ...o })
function setup (game: 'poe1' | 'poe2') {
  poe2 = game === 'poe2'
  activeGame.value = game
  return {
    overlayKey: 'Shift + Space',
    commands: [],
    woke: { setupDone: true, off: [] },
    // The keys a freshly placed Map mods and PoB builds get.
    widgets: [
      w(1, 'woke-map-mods', { hotkey: 'Alt + M', regexHotkey: null, scanHotkey: 'Alt + S', scanRollHotkey: 'Alt + R' }),
      w(2, 'woke-pob-builds', {}),
      w(3, 'woke-drop-counter', { hotkey: 'Alt + S' })
    ]
  } as never as Parameters<typeof hotkeyFields>[0]
}
const registered = (c: ReturnType<typeof setup>) =>
  [...wokeGlobalShortcuts(c as never), ...c.widgets.flatMap(x => wokeShortcutsFor(x, c as never))].map(a => a.shortcut).sort()
const listed = (c: ReturnType<typeof setup>) =>
  hotkeyFields(c).filter(f => !f.off && f.id !== 'overlay' && fieldKey(f)).map(f => fieldKey(f)!).sort()

it.each(['poe1', 'poe2'] as const)('%s: every listed key is registered', (game) => {
  const c = setup(game)
  expect(listed(c)).toEqual(registered(c))
})
it('poe2: Drop counter on Alt + S clashes with nothing', () => {
  expect(hotkeyUses(hotkeyFields(setup('poe2'))).get(normalizeKey('Alt + S'))).toHaveLength(1)
})

// The same keys on each tool's own settings page.
it.each(['poe1', 'poe2'] as const)('%s: the Map mods and PoB builds pages offer map scan and tree drawing only where they work', async (game) => {
  const { createSSRApp } = await import('vue')
  const { renderToString } = await import('vue/server-renderer')
  const { initMapModsWidget } = await import('@/web/woke/map-mods/widget')
  const { default: MapMods } = await import('@/web/woke/map-mods/map-mods-editor.vue')
  const { default: Pob } = await import('@/web/woke/pob-builds/pob-builds-editor.vue')
  const config = setup(game) as unknown as { widgets: object[] }
  const page = async (comp: object, configWidget: object) => {
    const app = createSSRApp(comp, { config: { ...config, widgets: [configWidget] }, configWidget })
    app.config.warnHandler = () => {}
    return await renderToString(app)
  }
  const mapMods = w(1, 'woke-map-mods', { wmFlags: ['uninitialized'] }) as never
  initMapModsWidget(mapMods)
  const scan = await page(MapMods, mapMods)
  const tree = await page(Pob, w(2, 'woke-pob-builds', {}))
  expect([scan.includes('Hotkey: scan mode'), tree.includes('Hotkey: draw the build')]).toEqual(game === 'poe1' ? [true, true] : [false, false])
  expect(tree).toContain('Builds folder')
  expect(scan).toContain('Juice weights')
})
