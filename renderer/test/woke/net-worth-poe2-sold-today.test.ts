// PoE 2 Holdings' "Sold … today": a sale you left out stays out of it, as in
// the Sales view and on the dock card.
import { computed, createSSRApp, h, ref } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { expect, it, vi } from 'vitest'
import type { Sale } from '@/web/woke/net-worth/sales'

vi.stubGlobal('Element', Object)
const stub = vi.hoisted(() => ({ default: { render: () => null } }))
for (const f of ['ReadProgress', 'FootCue', 'HideChip', 'ItemTable', 'LedgerChart']) vi.doMock(`@/web/woke/net-worth/${f}.vue`, () => stub)
for (const f of ['WSegmented', 'WSearchField']) vi.doMock(`@/web/woke/ui/${f}.vue`, () => stub)
vi.mock('@/web/woke/ui', () => ({ WButton: stub.default, WChip: stub.default, WEmpty: stub.default, vItemTip: {}, lineKeys: () => {}, lineMenu: () => [], lineToast: () => {}, openMenu: () => {}, toast: () => {} }))
vi.mock('@/web/woke/ui/tooltip/item-menu', () => ({ itemMenuHead: () => null }))
vi.mock('@/web/woke/net-worth/sale-tip', () => ({ saleTip: () => ({ name: '' }), saleMenuRef: () => ({ name: '' }) }))
vi.mock('@/web/woke/net-worth/poe2-ledger-store', () => ({ saleOfItem: () => null }))
vi.mock('@/web/woke/net-worth/poe2-stash-store', () => ({ loadPoe2Exclusions: async () => {}, poe2ExclusionLabels: ref({}), poe2Stash: ref(null) }))

const now = Date.now()
// From testing/fixtures/poe2-trade2: a rare Gold Ring, and a Sapphire Ring.
const sale = (id: string, name: string, typeLine: string, amount: number): Sale => ({ id, at: now, name, typeLine, baseType: typeLine, frameType: 2, icon: '', stack: 1, price: { amount, currency: 'divine' } })
vi.mock('@/web/woke/net-worth/sales-store', () => ({ sales: computed(() => [sale('a', 'Honour Grasp', 'Gold Ring', 2), sale('b', 'Phoenix Turn', 'Sapphire Ring', 30)]), rates: ref({ chaos: 1, divine: 20 }), saleUnit: ref('div'), salesReply: ref({ league: 'L' }) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async (op: string) => op === 'doc-get-strict' ? { league: 'L', sale: ['b'], listed: [] } : null }))

it('leaves out the sales you left out', async () => {
  const { loadLineOut } = await import('@/web/woke/net-worth/line-out-store')
  await loadLineOut('L')
  const { default: View } = await import('@/web/woke/net-worth/Poe2StashView.vue')
  const { poe2Ledger } = await import('@/web/woke/net-worth/poe2-ledger')
  const { playRates } = await import('@/web/woke/net-worth/play-time')
  const nw = { ledger: ref(poe2Ledger([], () => null)), points: ref([]), series: ref([]), since: ref(null), rates: ref(playRates([], [], now, false)), gainSince: () => null }
  const html = await renderToString(createSSRApp({ render: () => h(View, { divine: 20, config: {}, nw } as never) }))
  expect(html.replace(/<!--[\s\S]*?-->/g, '')).toMatch(/title="1 sale today[^>]*>Sold 2\.0</)
})
