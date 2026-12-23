// The app's words: found by path, English where the language has none, the
// path itself where English has none either, and values put in their places.
import { readFileSync } from 'fs'
import { resolve } from 'path'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { I18nT, init, loadLang, t, te, useI18nNs } from '@/web/i18n'
import type { Messages } from '@/web/i18n'

const read = (lang: string): Messages => JSON.parse(readFileSync(resolve(__dirname, `../../public/data/${lang}/app_i18n.json`), 'utf8'))
const page = { documentElement: { lang: '' } }

beforeAll(async () => {
  vi.stubGlobal('document', page)
  vi.stubGlobal('fetch', async (url: string) => ({ json: async () => read(/data\/([^/]+)\//.exec(url)![1]) }))
  await init('en')
})
afterAll(() => { vi.unstubAllGlobals() })

describe('t', () => {
  it('finds a text and puts the values in', () => {
    expect(t('app.version', ['1.2'])).toBe('Version 1.2')
    expect(t('filters.selected_some', [0, 3])).toBe('Mods 0 of 3')
    expect(t('app.version')).toBe('Version ')
    // A value is text, whatever it holds.
    expect(t('app.version', ['{0} $&'])).toBe('Version {0} $&')
  })
  it('reads words with no text of their own as they are', () => {
    expect(t('Price check. All of it')).toBe('Price check. All of it')
    // A group of texts isn't one, and nor is what every object has.
    expect(t('filters')).toBe('filters')
    expect(t('filters.constructor')).toBe('filters.constructor')
    expect(te('filters.constructor')).toBe(false)
  })
  it("':key' is a key of the group", () => {
    const own = useI18nNs('online_filter').t
    expect(own(':offline_toggle')).toBe(t('online_filter.offline_toggle'))
    expect(own(':offline_toggle')).not.toContain('online_filter')
    expect(own('app.version', [1])).toBe('Version 1')
  })
  it('follows the language, with English for what it lacks', async () => {
    await loadLang('ko')
    expect(page.documentElement.lang).toBe('ko')
    expect(t('filters.selected_some', [1, 5])).toBe('5 중 1개 선택')
    expect(te('item.heist_wings_total')).toBe(false)
    expect(te('item.heist_wings_total', 'en')).toBe(true)
    expect(t('item.heist_wings_total', [4])).toBe('Total Wings: 4')
    await loadLang('en')
    expect(t('filters.selected_some', [1, 5])).toBe('Mods 1 of 5')
  })
})

describe('I18nT', () => {
  const render = (props: { keypath: string, tag?: string }) =>
    renderToString(createSSRApp({ render: () => h(I18nT, props, { default: () => [h('b', 'F5')] }) }))
  it('puts elements in the places', async () => {
    expect(await render({ keypath: 'app.toggle_browser_hint', tag: 'div' }))
      .toBe('<div>Press <b>F5</b> to switch between browser and game.</div>')
    expect((await render({ keypath: 'reopen_settings' })).replace(/<!--.*?-->/g, '')).toBe('Press <b>F5</b> to continue editing.')
  })
})
