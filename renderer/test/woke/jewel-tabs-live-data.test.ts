/* eslint-disable @typescript-eslint/no-explicit-any -- a stand-in page and the components' own setup state */
// The Jewel searcher's Pale Sovereign (PoE 2) and Rare jewels (both games) tabs
// when a live update lands while their list is still being read: the newer
// file is the one shown, never the old one the first read brings.
import { createRenderer, h, nextTick, reactive, ssrContextKey } from 'vue'
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'

const live = vi.hoisted(() => ({ listeners: new Set<() => void>(), root: '/data/' }))
vi.mock('@/web/woke/app/live-data', async (original) => ({
  ...await original<typeof import('@/web/woke/app/live-data')>(),
  dataFileUrl: (file: string) => live.root + file,
  onSharedDataChange: (fn: () => void) => { live.listeners.add(fn); return () => { live.listeners.delete(fn) } }
}))
vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [] } }))
const newerData = () => { live.root = '/new/'; for (const fn of [...live.listeners]) fn() }

const noop = () => {}
const node = () => ({ children: [] as unknown[], parent: null as unknown })
const { createApp } = createRenderer<any, any>({
  insert (c, p) { p.children.push(c); c.parent = p },
  remove: noop,
  createElement: node,
  createText: node,
  createComment: node,
  setText: noop,
  setElementText: noop,
  parentNode: n => n.parent,
  nextSibling: () => null,
  patchProp: noop
})
let PaleTab: any
let RareTab: any
let game: typeof import('@/web/woke/game')
beforeAll(async () => {
  const any: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : k === 'then' ? undefined : any, apply: () => any, set: () => true })
  vi.stubGlobal('document', any)
  vi.stubGlobal('ResizeObserver', class { observe = noop; unobserve = noop; disconnect = noop })
  vi.stubGlobal('window', Object.assign(globalThis.window ?? {}, { addEventListener: noop, removeEventListener: noop, innerWidth: 1920, innerHeight: 1080 }))
  await Data.init('en')
  const C = await import('@/web/Config')
  C.updateConfig(C.defaultConfig())
  game = await import('@/web/woke/game')
  PaleTab = (await import('@/web/woke/megalo/pale/PaleTab.vue')).default
  RareTab = (await import('@/web/woke/megalo/rare/RareTab.vue')).default
}, 60_000)

// Each read waits to be let through; the download's lists have one row less.
let reads: Array<{ url: string, go: () => void }> = []
const page = globalThis.fetch
beforeEach(() => {
  reads = []
  live.root = '/data/'
  vi.stubGlobal('fetch', async (url: string) => {
    await new Promise<void>(resolve => { reads.push({ url, go: resolve }) })
    const data = await (await page(url.replace(/^\/new\//, '/data/'))).json()
    if (url.startsWith('/new/')) (data.list ?? Object.values<any>(data.classes ?? data.kinds)[0]?.mods ?? []).pop?.()
    return new Response(JSON.stringify({ ...data, from: url }))
  })
})
let close = noop
afterEach(() => { close(); vi.stubGlobal('fetch', page) })

const settle = async () => { for (let i = 0; i < 6; i++) { await new Promise(resolve => setTimeout(resolve, 0)); await nextTick() } }
function mount (tab: any, props: Record<string, unknown>) {
  const app = createApp({ render: () => h({ ...tab, render: () => null }, props) })
  app.config.warnHandler = noop
  app.provide(ssrContextKey, {})
  app.mount(node())
  close = () => { app.unmount(); close = noop }
  return (app as any)._instance.subTree.component
}

it('PoE 2 Pale Sovereign: an update while the list is read', async () => {
  const full = (await (await page('/data/poe2/affinities.json')).json()).list.length as number
  const tab = mount(PaleTab, { config: reactive({ pale: { tags: [], picks: [], mode: 'tier', need: 1 } }), shown: true, anchor: noop }).setupState
  await settle()
  expect(reads.map(r => r.url)).toEqual(['/data/poe2/affinities.json'])
  newerData()
  await settle()
  for (const r of reads) r.go()
  await settle()
  expect(tab.list).toHaveLength(full - 1)
  expect(reads.map(r => r.url)).toEqual(['/data/poe2/affinities.json', '/new/poe2/affinities.json'])
})

describe.each(['poe1', 'poe2'] as const)('%s Rare jewels', (which) => {
  it('an update while the list is read', async () => {
    Data.useGameData(which)
    game.activeGame.value = which
    const tab = mount(RareTab, { config: reactive({ rare: {} }), shown: true, anchor: noop, buildTags: [], buildKey: '', buildLabel: '' }).setupState
    await settle()
    const first = [...reads]
    expect(first.length).toBeGreaterThan(0)
    newerData()
    await settle()
    // The newer read may finish first.
    for (const r of reads.filter(r => !first.includes(r))) r.go()
    await settle()
    for (const r of first) r.go()
    await settle()
    expect(tab.files[which].from).toMatch(/^\/new\//)
  })
})
