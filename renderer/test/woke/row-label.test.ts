// A stat row's label falls back to English as t() does, and to the row's own
// text only when no language has the id (PoE 2's Augmentable Sockets).
import { afterEach, describe, expect, it, vi } from 'vitest'
import { loadLang, setMessages, useI18n } from '@/web/i18n'
import { rowLabel } from '@/web/price-check/filters/row-label'

const TEXTS = {
  en: { item: { has_empty_modifier: 'None of', pseudo_count: 'One of' } },
  ko: { item: { pseudo_count: '하나' } }
}
async function i18n (lang: 'en' | 'ko') {
  vi.stubGlobal('document', { documentElement: {} })
  vi.stubGlobal('fetch', async () => ({ json: async () => TEXTS[lang] }))
  setMessages('en', TEXTS.en)
  await loadLang(lang)
  return useI18n()
}
afterEach(() => { vi.unstubAllGlobals() })

describe('row labels', () => {
  it('a Korean player still gets the English string, not the row text, where ko has none', async () => {
    const g = await i18n('ko')
    expect(rowLabel(g, 'item.has_empty_modifier', 'Not')).toBe('None of')
    expect(rowLabel(g, 'item.pseudo_count', 'Count (1)')).toBe('하나')
  })
  it("PoE 2's own rows with no string in any language read their own text", async () => {
    for (const lang of ['en', 'ko'] as const) {
      expect(rowLabel(await i18n(lang), 'item.rune_sockets', 'Augmentable Sockets: #')).toBe('Augmentable Sockets: #')
    }
  })
})
