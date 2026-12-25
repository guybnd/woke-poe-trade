// Zones for the mouse over the game: the slow check that follows a moved zone
// runs only while a zone is on, and until the app knows that one is off.
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'

let up: Array<() => void> = []
let down: Array<() => void> = []
vi.mock('vue', async (orig) => ({ ...(await orig<typeof import('vue')>()), onMounted: (fn: () => void) => { up.push(fn) }, onUnmounted: (fn: () => void) => { down.push(fn) } }))
const app = { listens: true, sent: [] as number[], on: {} as Record<string, (e: unknown) => void> }
vi.mock('@/web/background/IPC', () => ({
  Host: {
    isElectron: true,
    onEvent: (name: string, fn: (e: unknown) => void) => { app.on[name] = fn; return new AbortController() },
    sendEvent: (e: { payload: { zones: unknown[] } }) => { if (!app.listens) throw new Error('not open yet'); app.sent.push(e.payload.zones.length) }
  }
}))
const { useHoverZone } = await import('@/web/woke/shared/hover')

let x = 0
const el = () => ({ addEventListener () {}, removeEventListener () {}, getBoundingClientRect: () => ({ left: x, top: 0, width: 10, height: 10 }) }) as unknown as HTMLElement
function zone (on: boolean) {
  const enabled = shallowRef(on), scope = effectScope()
  scope.run(() => { useHoverZone(shallowRef(el()), { enabled: () => enabled.value }) })
  for (const fn of up.splice(0)) fn()
  const gone = down.splice(0)
  return { enabled, end: () => { for (const fn of gone) fn(); scope.stop() } }
}
beforeEach(() => {
  vi.useFakeTimers()
  vi.stubGlobal('ResizeObserver', class { observe () {} unobserve () {} disconnect () {} })
  vi.stubGlobal('window', { screenX: 0, screenY: 0, devicePixelRatio: 1 })
  Object.assign(app, { listens: true, sent: [] })
  up = []; down = []
})
afterEach(() => { vi.useRealTimers(); vi.unstubAllGlobals() })

it('nothing wakes for a zone that is off', () => {
  const z = zone(false)
  expect(app.sent).toEqual([0])
  expect(vi.getTimerCount()).toBe(0)
  z.end()
})

it('a zone that is on is told again when it moved, until it goes off', async () => {
  const z = zone(false)
  z.enabled.value = true
  await nextTick()
  expect(app.sent).toEqual([0, 1])
  x += 50
  vi.advanceTimersByTime(6000)
  expect(app.sent).toEqual([0, 1, 1])
  z.enabled.value = false
  await nextTick()
  expect(app.sent).toEqual([0, 1, 1, 0])
  expect(vi.getTimerCount()).toBe(0)
  z.end()
})

it('one that went off while the app did not listen is told later', async () => {
  const z = zone(true)
  app.listens = false
  z.enabled.value = false
  await nextTick()
  vi.advanceTimersByTime(6000)
  expect(app.sent).toEqual([1])
  app.listens = true
  vi.advanceTimersByTime(6000)
  expect(app.sent).toEqual([1, 0])
  expect(vi.getTimerCount()).toBe(0)
  z.end()
})

it('asked to send all again, as after the rescue hotkey, one that is off costs nothing after', () => {
  const z = zone(false)
  app.on['MAIN->OVERLAY::woke-hover-resend'](undefined)
  expect(app.sent).toEqual([0, 0])
  expect(vi.getTimerCount()).toBe(0)
  z.end()
})
