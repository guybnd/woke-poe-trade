/* eslint-disable @typescript-eslint/no-explicit-any -- a stand-in page and the component's own setup state */
// A build item's tooltip kept on screen (Alt, drag the name) is a new GameTooltip
// with its item there from the start: it shows what the hovered one did.
import { createRenderer, h, nextTick, ssrContextKey } from 'vue'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'

// A data download's listeners, to fire one here.
const listeners = vi.hoisted(() => new Set<() => void>())
vi.mock('@/web/woke/app/live-data', async (original) => ({
  ...await original<typeof import('@/web/woke/app/live-data')>(),
  onSharedDataChange: (fn: () => void) => { listeners.add(fn); return () => { listeners.delete(fn) } }
}))

// The smallest DOM the component's setup needs.
const node = (tag = '#') => ({ tag, children: [] as unknown[], parent: null as unknown, props: {} as Record<string, unknown>, text: '' })
const noop = () => {}
const { createApp } = createRenderer<any, any>({
  insert (c, p) { p.children.push(c); c.parent = p },
  remove (c) { if (c.parent) c.parent.children = c.parent.children.filter((x: unknown) => x !== c) },
  createElement: t => node(t),
  createText: t => ({ ...node('#t'), text: t }),
  createComment: () => node('#c'),
  setText (n, t) { n.text = t },
  setElementText (n, t) { n.children = []; n.text = t },
  parentNode: n => n.parent,
  nextSibling: () => null,
  querySelector: () => null,
  patchProp (n, k, _o, v) { n.props[k] = v }
})
let GameTooltip: any
let tooltip: typeof import('@/web/woke/ui/tooltip/tooltip')
beforeAll(async () => {
  // Anything else the imports ask of a page answers with itself.
  const any: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : k === 'then' ? undefined : any, apply: () => any, set: () => true })
  vi.stubGlobal('document', any)
  vi.stubGlobal('ResizeObserver', class { observe = noop; unobserve = noop; disconnect = noop })
  vi.stubGlobal('window', Object.assign(globalThis.window ?? {}, { addEventListener: noop, removeEventListener: noop, innerWidth: 1920, innerHeight: 1080 }))
  Data.useGameData('poe1')
  await Data.init('en')
  const C = await import('@/web/Config')
  await import('@/web/background/Prices')
  C.updateConfig(C.defaultConfig())
  GameTooltip = (await import('@/web/woke/ui/tooltip/GameTooltip.vue')).default
  tooltip = await import('@/web/woke/ui/tooltip/tooltip')
}, 60_000)
afterAll(() => { vi.unstubAllGlobals() })

const item = { name: 'Doom Bite', base: 'Vaal Axe', rarity: 'RARE', quality: 20, implicits: [], mods: ['150% increased Physical Damage', '+80 to maximum Life'] }
const entry = { content: { kind: 'item', item }, anchor: { left: 0, top: 0, right: 0, bottom: 0 }, zoom: 1 } as any
const settle = async () => { for (let i = 0; i < 40; i++) { await new Promise(resolve => setTimeout(resolve, 10)); await nextTick() } }
// Setup only: the parts a template would draw, without drawing.
let unmount = noop
function mount (props: Record<string, unknown>) {
  const app = createApp({ render: () => h({ ...GameTooltip, render: () => null }, props) })
  app.config.warnHandler = noop
  app.provide(ssrContextKey, {})
  app.mount(node())
  unmount = () => { app.unmount() }
  return (app as any)._instance.subTree.component.setupState
}
describe("a build weapon's tooltip", () => {
  it('has its damage block and mod tiers while hovered', async () => {
    const live = mount({})
    tooltip.tip.value = entry
    await settle()
    expect(live.weapon?.damage.physical).toBeTruthy()
    expect(live.tieredMods?.[0].tags).toEqual([expect.stringMatching(/^P\d/)])
  })
  it('still has its damage block once kept', async () => {
    const kept = mount({ parked: { id: 1, entry, at: { left: 10, top: 10 }, fit: 1 } })
    await settle()
    expect(kept.weapon?.damage.physical).toBeTruthy()
  })
  it('still has its mod tiers once kept', async () => {
    const kept = mount({ parked: { id: 2, entry, at: { left: 10, top: 10 }, fit: 1 } })
    await settle()
    expect(kept.tieredMods?.[0].tags).toEqual([expect.stringMatching(/^P\d/)])
  })
  it('has them again after new data is downloaded, and stops listening once closed', async () => {
    const before = listeners.size
    const kept = mount({ parked: { id: 4, entry, at: { left: 10, top: 10 }, fit: 1 } })
    await settle()
    for (const fn of [...listeners]) fn()
    expect(kept.tieredMods).toBeNull()
    await settle()
    expect(kept.tieredMods?.[0].tags).toEqual([expect.stringMatching(/^P\d/)])
    unmount()
    expect(listeners.size).toBe(before)
  })
})
describe("PoE 2: a build item's tooltip", () => {
  const ring = { name: 'Doom Loop', base: 'Ruby Ring', rarity: 'RARE', quality: 0, implicits: [], mods: ['+80 to maximum Life', '+30% to Cold Resistance'] }
  const poe2Entry = { ...entry, content: { kind: 'item', item: ring } } as any
  beforeAll(async () => {
    tooltip.tip.value = null
    Data.useGameData('poe2')
    await Data.init('en')
  }, 60_000)
  it('has its mod tiers while hovered', async () => {
    const live = mount({})
    tooltip.tip.value = poe2Entry
    await settle()
    expect(live.tieredMods?.[0].tags).toEqual([expect.stringMatching(/^P\d/)])
  })
  it('still has its mod tiers once kept', async () => {
    const kept = mount({ parked: { id: 3, entry: poe2Entry, at: { left: 10, top: 10 }, fit: 1 } })
    await settle()
    expect(kept.tieredMods?.[0].tags).toEqual([expect.stringMatching(/^P\d/)])
  })
})

describe("a PoE 2 skill's tooltip with its second tab open", () => {
  const model = { name: 'Sunder', frame: 'gem-r', sections: [[[{ text: 'First', tone: 'text' }]]], tabs: { at: 0, list: [{ name: 'Slam', lines: [[{ text: 'First', tone: 'text' }]] }, { name: 'Shockwave', lines: [[{ text: 'Second', tone: 'text' }]] }] } }
  const skill = { ...entry, content: { kind: 'lookup', model } } as any
  const drawn = async (tab?: number) => {
    const TipSections = (await import('@/web/woke/ui/tooltip/TipSections.vue')).default
    const { renderToString } = await import('vue/server-renderer')
    const { createSSRApp } = await import('vue')
    return renderToString(createSSRApp({ render: () => h(TipSections as any, { model, ...(tab == null ? {} : { tab }) }) }))
  }
  it('is kept with that tab open; another skill starts on its first', async () => {
    const on: Record<string, (e: any) => void> = {}
    ;(window as any).addEventListener = (k: string, fn: any) => { on[k] = fn }
    const live = mount({})
    tooltip.tip.value = skill
    await settle()
    tooltip.pinTip(true)
    live.placed = { left: 100, top: 100 }
    live.tab = 1
    // Drag it off by its name.
    live.onHeadDown({ button: 0, target: null, clientX: 0, clientY: 0, preventDefault: noop })
    on.mousemove({ clientX: 30, clientY: 0, buttons: 1 })
    const parked = tooltip.parkedTips.value.at(-1)!
    expect(parked.entry.content).toEqual(skill.content)
    const kept = mount({ parked })
    expect(kept.tab).toBe(1)
    expect(await drawn(kept.tab)).toContain('Second')
    expect(await drawn()).toContain('First')
    tooltip.tip.value = skill
    await settle()
    live.tab = 1
    tooltip.tip.value = { ...skill, content: { kind: 'lookup', model: { ...model, name: 'Boneshatter' } } }
    await settle()
    expect(live.tab).toBe(0)
  })
})
