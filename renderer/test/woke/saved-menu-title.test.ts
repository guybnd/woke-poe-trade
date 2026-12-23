// The jewel tools' Saved button. Watcher's Eye (PoE 1 and PoE 2) keeps no build
// with a setup, and Rare jewels lists those saved with no build under every one.
import { expect, it, vi } from 'vitest'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'

vi.mock('@/web/woke/ui', () => ({ WButton: {} }))
vi.stubGlobal('window', { addEventListener () {}, removeEventListener () {} })
const { default: SavedMenu } = await import('@/web/woke/megalo/SavedMenu.vue')

const title = async (names: string[]) => {
  const html = await renderToString(createSSRApp({ render: () => h(SavedMenu, { qa: 'x', names, canSave: true, suggestName: () => '' }) }))
  return /title="([^"]*)"/.exec(html)?.[1]
}

it('does not say the setups belong to the build', async () => {
  expect(await title(['Mine'])).toBe('Your saved setups')
  expect(await title([])).toBe('Save this setup')
})
