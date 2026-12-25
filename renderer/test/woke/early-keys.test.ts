// A tool's key pressed before its code is there: heard once, as it's mounted.
import { beforeEach, expect, it, vi } from 'vitest'

const on: Record<string, (e: unknown) => void> = {}
let heard: string[] = []
vi.mock('@/web/background/IPC', () => ({
  Host: {
    onEvent: (name: string, fn: (e: unknown) => void) => { on[name] = fn },
    selfDispatch: (e: { payload: { target: string } }) => { heard.push(e.payload.target); on['MAIN->CLIENT::widget-action'](e.payload) }
  }
}))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [{ wmId: 12, wmType: 'a' }, { wmId: 3, wmType: 'b' }, { wmId: 4, wmType: 'old' }] }) }))

let early: typeof import('@/web/woke/early-keys')
const press = (target: string) => { on['MAIN->CLIENT::widget-action']({ target }) }
const overlay = (up: boolean) => { on['MAIN->OVERLAY::focus-change']({ overlay: up }) }
const loads = (type: string) => { early.codeLoaded(type); vi.runAllTimers() }
beforeEach(async () => {
  vi.useFakeTimers()
  vi.resetModules()
  heard = []
  early = await import('@/web/woke/early-keys')
  early.loadsLater('a')
  early.loadsLater('b')
  early.listenEarly()
})

it('is heard once its tool is there, and only then', () => {
  press('woke-a:12:3')
  loads('b')
  expect(heard).toEqual([])
  loads('a')
  expect(heard).toEqual(['woke-a:12:3'])
  press('woke-a:12')
  loads('a')
  expect(heard).toEqual(['woke-a:12:3'])
})
it('counts once when pressed again because nothing came', () => {
  press('woke-a:12'); press('woke-a:12'); press('woke-a:12:2')
  loads('a')
  expect(heard).toEqual(['woke-a:12', 'woke-a:12:2'])
})
it('leaves alone what is no tool of ours, or none at all', () => {
  press('woke-search-open'); press('woke-old:4'); press('woke-a:99')
  loads('a'); loads('b'); loads('old')
  expect(heard).toEqual([])
})
it('opens nothing over the game once you went back, but a key pressed there counts', () => {
  overlay(true)
  press('woke-a:12')
  overlay(false)
  press('woke-b:3')
  loads('a'); loads('b')
  expect(heard).toEqual(['woke-b:3'])
})
it('is forgotten after a while', () => {
  press('woke-a:12')
  vi.advanceTimersByTime(21_000)
  loads('a')
  expect(heard).toEqual([])
})
