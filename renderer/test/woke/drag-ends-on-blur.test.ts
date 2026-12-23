// The overlay losing focus mid-drag (Alt+Tab, the game taking over) can
// swallow the mouseup: resizing a panel, moving it by its handles and dragging
// a rail icon end there, instead of following the mouse on the next open.
import { createRenderer, h, reactive, ref, ssrContextKey } from 'vue'
import { expect, it, vi } from 'vitest'

const node = (): any => ({ children: [] })
const el = (): any => ({ style: { setProperty () {}, removeProperty () {} }, classList: { add () {}, remove () {}, toggle () {} }, dataset: {}, setAttribute () {}, appendChild () {}, addEventListener () {}, removeEventListener () {}, querySelector: () => null, querySelectorAll: () => [] })
const doc = Object.assign(new EventTarget(), { documentElement: el(), body: el(), head: el(), createElement: el, querySelector: () => null, querySelectorAll: () => [] })
const win = Object.assign(new EventTarget(), { innerWidth: 1920, innerHeight: 1080, devicePixelRatio: 1, matchMedia: () => ({ matches: false, addEventListener () {}, removeEventListener () {} }) })
vi.stubGlobal('Element', class {})
vi.stubGlobal('document', doc)
vi.stubGlobal('window', win)
vi.stubGlobal('getComputedStyle', () => ({ getPropertyValue: () => '1' }))
vi.mock('@/web/i18n', async (orig) => ({ ...(await orig() as object), useI18n: () => ({ t: (s: string) => s }) }))
vi.mock('@/web/Config', async () => {
  const { reactive } = await import('vue')
  const config = reactive({ widgets: [], commands: [], woke: { setupDone: true, off: [] } })
  return { AppConfig: () => config, saveConfig () {}, pushHostConfig () {}, updateConfig () {} }
})
const { default: WPanel } = await import('@/web/woke/ui/WPanel.vue')
const { default: Widget } = await import('@/web/overlay/Widget.vue')
const { default: TabBar } = await import('@/web/woke/tab-bar/TabBar.vue')
const { default: BaseRanks } = await import('@/web/woke/loot-filter/BaseRanks.vue')

const mouse = (type: string, x: number, y: number) => Object.assign(new Event(type), { clientX: x, clientY: y, button: 0 })
const press = (x: number, y: number) => ({ button: 0, clientX: x, clientY: y, preventDefault () {}, stopPropagation () {}, target: { closest: () => null } })
// A real mouse sends both.
const move = (x: number, y: number) => { win.dispatchEvent(Object.assign(mouse('pointermove', x, y), { buttons: 1 })); doc.dispatchEvent(mouse('mousemove', x, y)) }
const blur = () => { win.dispatchEvent(new Event('blur')) }

// The component's own code, with nothing drawn.
function mount (comp: unknown, props: object, provide: Record<string, unknown> = {}) {
  const { createApp } = createRenderer<any, any>({
    insert () {}, remove () {}, createElement: node, createText: node, createComment: node, setText () {}, setElementText () {},
    parentNode: () => null, nextSibling: () => null, patchProp () {}
  })
  let state: any
  const app = createApp({ render: () => h({ ...(comp as any), render: () => null, ssrRender: undefined }, { ...props, ref: (r: any) => { if (r) state = r.$.setupState } }) } as never)
  app.provide('wm', { active: ref(true), widgets: ref([]), size: ref({ width: 1920, height: 1080 }), show () {}, hide () {} } as never)
  app.provide(ssrContextKey, {} as never)
  for (const [k, v] of Object.entries(provide)) app.provide(k, v as never)
  app.config.warnHandler = () => {}
  app.mount(node())
  return state
}

it('a panel resize', () => {
  const cfg: any = reactive({ anchor: { pos: 'tl', x: 10, y: 10 }, wokeSizes: {}, canMove: true })
  const s = mount(WPanel, { sizeKey: 'p' }, { wokeWidgetConfig: cfg })
  s.root = { getBoundingClientRect: () => ({ left: 192, top: 108, right: 592, bottom: 508, width: 400, height: 400 }) }
  s.startResize(press(592, 300), 'end', null)
  move(692, 300)
  expect(cfg.wokeSizes.p.w).toBe(500)
  blur()
  move(900, 300)
  expect(cfg.wokeSizes.p.w).toBe(500)
})

it('a widget moved by its handles', () => {
  const config: any = reactive({ wmId: 1, wmType: 'x', wmTitle: '', wmWants: 'show', wmZorder: 1, wmFlags: [], anchor: { pos: 'tl', x: 0, y: 0 } })
  const s = mount(Widget, { config })
  s.startMove('tl', press(192, 108))
  move(960, 540)
  expect(config.anchor).toMatchObject({ x: 50, y: 50 })
  blur()
  move(0, 0)
  expect(config.anchor).toMatchObject({ x: 50, y: 50 })
})

it('a rail icon', () => {
  const config: any = reactive({ wmId: 1, wmType: 'woke-tab-bar', wmTitle: '', wmWants: 'show', wmZorder: 1, wmFlags: [], anchor: { pos: 'tl', x: 0, y: 0 }, pinned: [] })
  const s = mount(TabBar, { config })
  s.startIconDrag({ wmId: 7 }, press(20, 200))
  move(20, 300)
  expect(s.iconDrag.active).toBe(true)
  blur()
  expect(s.iconDrag).toBeNull()
})

it('the rail: a later click by a screen edge does not turn it', () => {
  const config: any = reactive({ wmId: 1, wmType: 'woke-tab-bar', wmTitle: '', wmWants: 'show', wmZorder: 1, wmFlags: [], anchor: { pos: 'tl', x: 0, y: 30 }, pinned: [], railFlat: false })
  const s = mount(TabBar, { config })
  s.railEl = { closest: () => null, querySelectorAll: () => [], getBoundingClientRect: () => ({ left: 0, top: 324, right: 40, bottom: 700, width: 40, height: 376 }) }
  s.watchRailDrop(press(20, 200))
  blur()
  doc.dispatchEvent(mouse('mouseup', 960, 2))
  expect(config.railFlat).toBe(false)
})

// Loot filter's Base ranks: a brush sweep went on painting whatever row the
// mouse passed, with no button held.
it('a brush sweep and a box over the base ranks', () => {
  const config: any = reactive({ presets: { gear: { on: false, moves: {}, build: { extra: [], removed: [] } }, weights: { on: false, ranks: {}, bases: {} } } })
  const s = mount(BaseRanks, { config, store: { doc: ref(null), buildInput: ref(null) } })
  const row = { button: 0, clientX: 0, clientY: 0, preventDefault () {}, target: { closest: () => ({}) } }
  s.onBrush('never')
  s.onBoxStart(row)
  s.onSweep('Vaal Regalia', { buttons: 1 })
  expect(Object.keys(config.presets.weights.bases)).toEqual(['Vaal Regalia'])
  s.onSweep('Hubris Circlet', { buttons: 0 })
  s.onSweep('Titan Plate', { buttons: 1 })
  expect(Object.keys(config.presets.weights.bases)).toEqual(['Vaal Regalia'])

  s.onBrush('never')
  s.onBoxStart({ ...row, target: { closest: () => null } })
  s.onMove({ buttons: 1, clientX: 50, clientY: 50 })
  expect(s.box).not.toBeNull()
  s.onMove({ buttons: 0, clientX: 90, clientY: 90 })
  expect(s.box).toBeNull()
})
