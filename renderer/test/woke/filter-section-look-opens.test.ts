// The Loot tab card's palette button on a section opens the style editor on the
// section's own look: drawn for real, as what the page itself uses only fails then.
import { createSSRApp, h } from 'vue'
import type { FunctionalComponent, Ref } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import CurrencyCard from '@/web/woke/loot-filter/CurrencyCard.vue'
import { lootRows } from '@/web/woke/loot-filter/loot-rows'
import { rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

const box = vi.hoisted(() => ({ default: { render: () => null } }))
const editors = vi.hoisted(() => [] as Array<Record<string, unknown>>)
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/ui', () => ({ ...Object.fromEntries(['WButton', 'WChip', 'WIcon', 'WInfo', 'WItemRow', 'WPrice', 'WToggle'].map(k => [k, box.default])), vItemTip: {}, openMenu: () => {} }))
vi.mock('@/web/woke/loot-filter/LabelPreview.vue', () => box)
vi.mock('@/web/woke/loot-filter/StyleEditor.vue', () => {
  const seen: FunctionalComponent = (_p, { attrs }) => { editors.push(attrs); return h('div') }
  seen.inheritAttrs = false
  return { default: seen }
})

describe.each([['poe1', 'Chaos Orb'], ['poe2', 'Exalted Orb']] as const)('%s', (base, name) => {
  beforeAll(() => setupRows(base), 300_000)
  afterAll(() => { teardownRows(base) })

  it('a section\'s look opens in the style editor', async () => {
    const c = rowsCase(base)
    const row = lootRows(c.store, { unpriced: true }).find(i => i.name === name)!
    editors.length = 0
    const setup = (CurrencyCard as unknown as { setup: (p: object, x: object) => { lookOpen: Ref<boolean>, level: Ref<string> } }).setup
    const open = { ...CurrencyCard, setup: (p: object, x: object) => { const s = setup(p, x); s.lookOpen.value = true; s.level.value = 'sec'; return s } }
    await renderToString(createSSRApp({ render: () => h(open as never, { store: c.store, config: c.config, row }) }))
    expect(editors).toHaveLength(1)
    expect(editors[0]).toMatchObject({ kind: 'section' })
    expect(editors[0].look).toMatchObject({ border: expect.any(Array) })
  })
})
