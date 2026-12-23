// The key that draws your build on the game's tree: PoE 1 only. PoE 2 draws
// neither tree yet, so its settings and the build's tree don't offer the key.
import { describe, expect, it, vi } from 'vitest'
import { createSSRApp, h } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'

vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  g.Element ??= function () {}
  g.window ??= { innerHeight: 1080, innerWidth: 1920, devicePixelRatio: 1, location: { hash: '' }, addEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {} }) }
  g.document ??= { createElement: () => ({ style: {} }), addEventListener () {}, documentElement: { dataset: {}, style: { setProperty () {} } } }
})
const pob = { wmId: 1, wmType: 'woke-pob-builds', wmTitle: 'PoB builds', wmWants: 'hide', wmZorder: null, wmFlags: [] }
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { setupDone: true, off: [] } }), saveConfig: () => {}, saveConfigQuietly: () => {}, pushHostConfig: () => {}, onConfigTaken: () => {} }))
vi.mock('@/web/woke/pob-builds/active', () => ({ useActiveBuild: () => ({ pobWidget: { value: pob }, details: { value: null }, relPath: { value: null }, level: { value: null } }) }))

const { activeGame } = await import('@/web/woke/game')
const { default: Editor } = await import('@/web/woke/pob-builds/pob-builds-editor.vue')
const { default: BuildTree } = await import('@/web/woke/pob-builds/BuildTree.vue')
const render = (c: unknown, props: object) => renderToString(createSSRApp({ render: () => h(c as Component, props) }))

describe.each([['poe1', true], ['poe2', false]] as const)('the tree drawing key in %s', (game, shown) => {
  it('its row in the PoB builds settings', async () => {
    activeGame.value = game
    const html = await render(Editor, { configWidget: { ...pob } })
    expect(html).toContain('Builds folder')
    expect(html.includes('Hotkey: draw the build over the passive tree')).toBe(shown)
  })

  it('its tip on the build\'s own tree', async () => {
    activeGame.value = game
    const html = await render(BuildTree, { specs: [], start: { title: '' } })
    expect(html).toContain('Passive tree')
    expect(html.includes('open your passive tree and press')).toBe(shown)
  })
})
