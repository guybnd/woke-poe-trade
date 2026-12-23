// Changes to a whole rule from older versions still count, so History lists
// them with a way to drop them; it says nothing when there are none.
import { createSSRApp, h, ref } from 'vue'
import { renderToString } from 'vue/server-renderer'
import fs from 'fs'
import path from 'path'
import { expect, it, vi } from 'vitest'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'

// The buttons' clicks, in order.
const clicks = vi.hoisted(() => [] as Array<() => void>)
vi.mock('@/web/woke/ui', () => ({
  WButton: { inheritAttrs: false, setup: (_: object, { attrs, slots }: { attrs: { onClick: () => void }, slots: { default: () => unknown } }) => { clicks.push(attrs.onClick); return () => slots.default() } }
}))

const EDITS: FilterEdit[] = [
  { id: 1, kind: 'visibility', type: 'woke->currency', tier: 's2', visibility: 'Hide' },
  { id: 2, kind: 'style', type: 'woke->weights', tier: 's1', patch: { fontSize: 40 } },
  { id: 3, kind: 'item', type: 'woke->rest', tier: 'currency', base: 'Chaos Orb', visibility: 'Hide', patch: {} },
  { id: 4, kind: 'visibility', type: 'gone', tier: 't1', visibility: 'Hide' }
]

async function shown (edits: FilterEdit[]) {
  clicks.length = 0
  const { default: OlderChanges } = await import('@/web/woke/loot-filter/OlderChanges.vue')
  const dropped: number[] = []
  const store = { failed: ref([{ edit: EDITS[3], ok: false }]) }
  const html = await renderToString(createSSRApp({ render: () => h(OlderChanges as never, { store, config: { edits }, onDrop: (e: FilterEdit) => { dropped.push(e.id) } }) }))
  return { rows: [...html.matchAll(/data-filter-older[\s\S]*?<span[^>]*>([^<]*)</g)].map(m => m[1]), text: html.replace(/<[^>]*>/g, ''), dropped }
}

it('lists the ones that apply to a whole rule, each with Drop', async () => {
  const { rows, text, dropped } = await shown(EDITS)
  expect(text).toContain('Your older changes')
  expect(rows).toHaveLength(2)
  expect(rows[0]).toMatch(/^Hide /)
  expect(rows[1]).toMatch(/^Restyled /)
  clicks[1]()
  expect(dropped).toEqual([2])
})

it('is not there with no such change', async () => {
  expect((await shown([EDITS[2], EDITS[3]])).text).toBe('')
})

it('History shows it', () => {
  const editor = fs.readFileSync(path.resolve(__dirname, '../../src/web/woke/loot-filter/FilterEditor.vue'), 'utf8')
  const history = editor.slice(editor.indexOf('data-filter-history-tab'), editor.indexOf('<KeepAlive>'))
  expect(history).toMatch(/<OlderChanges [^>]*@drop="removeEdit"/)
})
