// A stat row's label is the app's string for its id, and the row's own text
// where there is none (PoE 2's Augmentable Sockets).
import { beforeAll, describe, expect, it } from 'vitest'
import { setMessages, useI18n } from '@/web/i18n'
import { rowLabel } from '@/web/price-check/filters/row-label'

beforeAll(() => { setMessages({ item: { has_empty_modifier: 'None of', pseudo_count: 'One of' } }) })

describe('row labels', () => {
  it("reads the app's string where it has one", () => {
    expect(rowLabel(useI18n(), 'item.has_empty_modifier', 'Not')).toBe('None of')
    expect(rowLabel(useI18n(), 'item.pseudo_count', 'Count (1)')).toBe('One of')
  })
  it("PoE 2's own rows with no string read their own text", () => {
    expect(rowLabel(useI18n(), 'item.rune_sockets', 'Augmentable Sockets: #')).toBe('Augmentable Sockets: #')
  })
})
