// A stat row's label falls back to English as t() does, and to the row's own
// text only when no language has the id (PoE 2's Augmentable Sockets).
import { describe, expect, it } from 'vitest'
import { createI18n } from 'vue-i18n'
import { rowLabel } from '@/web/price-check/filters/row-label'

function i18n (locale: string) {
  return createI18n({
    legacy: false,
    locale,
    fallbackLocale: 'en',
    missingWarn: false,
    fallbackWarn: false,
    messages: {
      en: { item: { has_empty_modifier: 'None of', pseudo_count: 'One of' } },
      ko: { item: { pseudo_count: '하나' } }
    }
  }).global
}

describe('row labels', () => {
  it('a Korean player still gets the English string, not the row text, where ko has none', () => {
    const g = i18n('ko')
    expect(rowLabel(g, 'item.has_empty_modifier', 'Not')).toBe('None of')
    expect(rowLabel(g, 'item.pseudo_count', 'Count (1)')).toBe('하나')
  })
  it("PoE 2's own rows with no string in any language read their own text", () => {
    for (const lang of ['en', 'ko']) {
      expect(rowLabel(i18n(lang), 'item.rune_sockets', 'Augmentable Sockets: #')).toBe('Augmentable Sockets: #')
    }
  })
})
