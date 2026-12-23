// Resizing a window (WPanel) and moving or resizing the map toast: every drag
// ends when the button is let go, and also when the window never hears it (the
// game took the mouse back). Shared by both games.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { inside, stubPage } from '../helpers/inside-component'

stubPage()
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], language: 'en' }), saveConfig: () => {}, saveConfigQuietly: () => {} }))

const { default: WPanel } = await import('@/web/woke/ui/WPanel.vue')
const { default: MapToast } = await import('@/web/woke/session-story/MapToast.vue')
const { dragSpot } = await import('@/web/woke/ui/drag-spot')

type Fn = (e: unknown) => void
let handlers: Map<string, Set<Fn>>
const target = () => ({
  addEventListener: (t: string, f: Fn) => { if (!handlers.has(t)) handlers.set(t, new Set()); handlers.get(t)!.add(f) },
  removeEventListener: (t: string, f: Fn) => { handlers.get(t)?.delete(f) }
})
const fire = (t: string, e: unknown = {}) => { for (const f of [...(handlers.get(t) ?? [])]) f(e) }
const live = () => [...handlers.values()].reduce((n, s) => n + s.size, 0)
// A real mouse sends both kinds.
const moveTo = (clientX: number, clientY: number, buttons = 1) => { fire('mousemove', { clientX, clientY, buttons }); fire('pointermove', { clientX, clientY, buttons }) }
const letGo = () => { fire('pointerup'); fire('mouseup') }

const W = 1920
const H = 1080
const rect = (left: number, top: number, width: number, height: number) => ({ left, top, width, height, right: left + width, bottom: top + height })
beforeEach(() => {
  handlers = new Map()
  vi.stubGlobal('document', { ...target(), documentElement: {}, querySelectorAll: () => [] })
  vi.stubGlobal('window', { ...target(), innerWidth: W, innerHeight: H })
  vi.stubGlobal('getComputedStyle', () => ({ getPropertyValue: () => '1' }))
})
const press = (clientX: number, clientY: number, currentTarget: unknown = {}) => ({ button: 0, buttons: 1, pointerId: 1, clientX, clientY, currentTarget, preventDefault () {}, stopPropagation () {} })

async function panel () {
  let ended = 0
  const cfg: Record<string, any> = { anchor: { pos: 'tl', x: 10, y: 10 }, canMove: false, wokeSizes: {}, beginResize: () => () => { ended++ } }
  const p = await inside(WPanel, { sizeKey: 'panel' }, { wokeWidgetConfig: cfg })
  p.root.value = { getBoundingClientRect: () => rect(192, 108, 500, 400) }
  p.startResize(press(692, 300), 'end', null)
  return { width: () => cfg.wokeSizes.panel?.w, ended: () => ended }
}

// The toast's handle and its box: 400 wide, its centre in the middle of the screen.
async function toast (size: { w: number, h?: number } | null = null) {
  const moves: Array<[{ x: number, y: number }, boolean]> = []
  const sizes: Array<[{ w: number, h?: number }, boolean]> = []
  const t = await inside(MapToast, { chip: null, closeKey: null, size, onMove: (p: { x: number, y: number }, done: boolean) => moves.push([p, done]), onResize: (s: { w: number, h?: number }, done: boolean) => sizes.push([s, done]) })
  const parentElement = { getBoundingClientRect: () => rect(W / 2 - 200, 300, 400, 200), style: { minHeight: '' } }
  const handle = { ...target(), parentElement, setPointerCapture () {} }
  return { t, moves, sizes, handle }
}

describe('resizing a window', () => {
  it('follows the pointer until the button is let go', async () => {
    const p = await panel()
    moveTo(742, 300)
    expect(p.width()).toBe(550)
    letGo()
    expect(p.ended()).toBe(1)
    moveTo(900, 300, 0)
    expect(p.width()).toBe(550)
    expect(live()).toBe(0)
  })
})

describe('the map toast', () => {
  it('moves by its title bar, the spot saved when let go', async () => {
    const { t, moves, handle } = await toast()
    t.startMove(press(960, 310, handle))
    moveTo(864, 418)
    letGo()
    expect(moves[0][0].x).toBeCloseTo(0.45)
    expect(moves[0][0].y).toBeCloseTo(408 / H)
    expect(moves[moves.length - 1]).toEqual([moves[0][0], true])
    expect(moves.filter(m => m[1])).toHaveLength(1)
    expect(live()).toBe(0)
  })
  it('a press that barely moves is a click: nothing moves', async () => {
    const { t, moves, handle } = await toast()
    t.startMove(press(960, 310, handle))
    moveTo(962, 311)
    letGo()
    expect(moves).toEqual([])
    expect(t.resizing.value).toBe(false)
  })
  it('resizes by its corner, twice the drag sideways, saved when let go', async () => {
    const { t, sizes, handle } = await toast()
    t.startResize(press(1160, 500, handle))
    moveTo(1185, 500)
    letGo()
    expect(sizes[0][0].w).toBe(450)
    expect(sizes[sizes.length - 1]).toEqual([sizes[0][0], true])
    expect(live()).toBe(0)
  })
})

describe('a pop-up dragged by its handle (dragSpot)', () => {
  it('keeps every edge on screen, and is done once', () => {
    const spots: Array<[{ x: number, y: number }, boolean]> = []
    const el = { ...target(), setPointerCapture () {}, getBoundingClientRect: () => rect(W / 2 - 200, 300, 400, 200) } as unknown as HTMLElement
    dragSpot(press(960, 310) as unknown as PointerEvent, el, (s, done) => { spots.push([s, done]) })
    moveTo(5000, 5000)
    letGo()
    expect(spots[0][0].x).toBeCloseTo(1 - 200 / W)
    expect(spots[0][0].y).toBeCloseTo(1 - 200 / H)
    expect(spots.map(s => s[1])).toEqual([false, true])
    expect(live()).toBe(0)
  })
})

// Let go where the window never heard it: focus lost, or a move with no button held.
describe.each([['focus lost', () => { fire('blur') }], ['a move with no button', () => { moveTo(1500, 900, 0) }]])('ends on %s', (_name, end) => {
  it('a window resize', async () => {
    const p = await panel()
    moveTo(742, 300)
    end()
    expect(p.ended()).toBe(1)
    moveTo(900, 300)
    expect(p.width()).toBe(550)
  })
  it('a map toast move and resize', async () => {
    const { t, moves, sizes, handle } = await toast()
    t.startMove(press(960, 310, handle))
    moveTo(864, 418)
    end()
    expect(moves.map(m => m[1])).toEqual([false, true])
    t.startResize(press(1160, 500, handle))
    moveTo(1185, 500)
    end()
    expect(sizes.map(m => m[1])).toEqual([false, true])
    expect(live()).toBe(0)
  })
})

describe('the map toast at the screen edge', () => {
  it('stays whole on screen, both sides', async () => {
    const { t, moves, handle } = await toast()
    t.startMove(press(960, 310, handle))
    moveTo(5000, 310)
    moveTo(-5000, 310)
    expect(moves[0][0].x).toBeCloseTo(1 - 200 / W)
    expect(moves[1][0].x).toBeCloseTo(200 / W)
  })
})
