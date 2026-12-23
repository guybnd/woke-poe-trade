// PoE 2 Holdings: "Sold … today" leaves out a sale you left out, as in the
// Sales view and on the dock card; Per hour and Since last sync keep price
// moves apart.
import { computed, createSSRApp, h, ref } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { expect, it, vi } from 'vitest'
import type { Sale } from '@/web/woke/net-worth/sales'

vi.stubGlobal('Element', Object)
const stub = vi.hoisted(() => ({ default: { render: () => null } }))
for (const f of ['FootCue', 'HideChip', 'ItemTable', 'LedgerChart']) vi.doMock(`@/web/woke/net-worth/${f}.vue`, () => stub)
for (const f of ['WSegmented', 'WSearchField']) vi.doMock(`@/web/woke/ui/${f}.vue`, () => stub)
vi.mock('@/web/woke/ui', () => ({ WButton: stub.default, WChip: stub.default, WEmpty: stub.default, vItemTip: {}, lineKeys: () => {}, lineMenu: () => [], lineToast: () => {}, openMenu: () => {}, toast: () => {} }))
vi.mock('@/web/woke/ui/tooltip/item-menu', () => ({ itemMenuHead: () => null }))
vi.mock('@/web/woke/net-worth/sale-tip', () => ({ saleTip: () => ({ name: '' }), saleMenuRef: () => ({ name: '' }) }))
const stash = ref<unknown>(null)
vi.mock('@/web/woke/net-worth/poe2-ledger-store', () => ({ saleOfItem: () => null }))
vi.mock('@/web/woke/net-worth/poe2-stash-store', () => ({ loadPoe2Exclusions: async () => {}, poe2ExclusionLabels: ref({}), poe2Stash: stash }))

const now = Date.now()
// From testing/fixtures/poe2-trade2: a rare Gold Ring, and a Sapphire Ring.
const sale = (id: string, name: string, typeLine: string, amount: number): Sale => ({ id, at: now, name, typeLine, baseType: typeLine, frameType: 2, icon: '', stack: 1, price: { amount, currency: 'divine' } })
vi.mock('@/web/woke/net-worth/sales-store', () => ({ sales: computed(() => [sale('a', 'Honour Grasp', 'Gold Ring', 2), sale('b', 'Phoenix Turn', 'Sapphire Ring', 30)]), rates: ref({ chaos: 1, divine: 20 }), saleUnit: () => 'div', salesReply: ref({ league: 'L' }) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async (op: string) => op === 'doc-get-strict' ? { league: 'L', sale: ['b'], listed: [] } : null }))

// The Holdings page over a Per hour with these price moves in its windows.
async function holdings (movedChaos: number, since: unknown = null, items: unknown[] = [], reply: object = {}) {
  const { loadLineOut } = await import('@/web/woke/net-worth/line-out-store')
  await loadLineOut('L')
  stash.value = { items, ...reply }
  const { default: View } = await import('@/web/woke/net-worth/Poe2StashView.vue')
  const { poe2Ledger } = await import('@/web/woke/net-worth/poe2-ledger')
  const { playRates } = await import('@/web/woke/net-worth/play-time')
  const none = playRates([], [], now, false)
  const nw = { ledger: ref(poe2Ledger([], () => null)), points: ref([]), series: ref([]), since: ref(since), rates: ref(none), movesIn: () => ({ ...none, '1h': { ...none['1h'], chaos: movedChaos } }), gainSince: () => null }
  const html = await renderToString(createSSRApp({ render: () => h(View, { divine: 20, config: {}, nw } as never) }))
  return html.replace(/<!--[\s\S]*?-->/g, '')
}

it('leaves out the sales you left out', async () => {
  expect(await holdings(0)).toMatch(/title="1 sale today[^>]*>Sold 2\.0</)
})
it('a sync paused for its share says when it carries on', async () => {
  const paused = { running: true, phase: 'items', progress: { done: 314, total: 400 }, resumeAt: Date.now() + 210_000 }
  expect(await holdings(0, null, [], paused)).toMatch(/314 \/ 400[\s\S]*data-read-note[^>]*>Carries on in 3:(30|29)</)
  expect(await holdings(0, null, [], { ...paused, resumeAt: null })).not.toContain('data-read-note')
})
it('price moves have their own row under Per hour, and none when nothing moved', async () => {
  const ring = [{ id: 'r', name: 'Honour Grasp', typeLine: 'Gold Ring', baseType: 'Gold Ring', frameType: 2, icon: '', stack: 1, tab: '1', ask: null }]
  expect(await holdings(400, null, ring)).toMatch(/data-poe2-rate-moves[^>]*><span>Price moves<\/span><span[^>]*>\+20\.0</)
  expect(await holdings(0, null, ring)).not.toContain('data-poe2-rate-moves')
})
it('Since last sync shows no total when what went out has no price', async () => {
  const ring = [{ id: 'r', name: 'Honour Grasp', typeLine: 'Gold Ring', baseType: 'Gold Ring', frameType: 2, icon: '', stack: 1, tab: '1', ask: null }]
  expect(await holdings(0, { chaos: null, changes: [] }, ring)).not.toContain('data-poe2-since-total')
  expect(await holdings(0, { chaos: 0, changes: [] }, ring)).toContain('data-poe2-since-total')
})
