import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'

// The native app puts a new page in the place of one whose tools are all
// closed: never while that loses something.
const src = readFileSync(resolve(__dirname, '../../../spike/native/crates/pages/src/holds.js'), 'utf8')
interface Site { url: string, src: string }

class Field extends EventTarget { isConnected = true; value = ''; type = 'text' }
class Line extends Field {}
class Text extends Field {}
class Store {
  made: Array<EventTarget & { mode: string }> = []
  transaction (_: string, mode: string) { const t = Object.assign(new EventTarget(), { mode }); this.made.push(t); return t }
}
let page: EventTarget & { fetch: () => Promise<unknown> }
let answer: { resolve: (v?: unknown) => void, reject: (e: Error) => void }
let sites: Site[]
let holds: { (): string | null, asked: (text: string) => void, heard: (text: string) => void }

beforeEach(() => {
  vi.useFakeTimers({ now: 0, toFake: ['performance'] })
  sites = []
  page = Object.assign(new EventTarget(), { fetch: () => new Promise((resolve, reject) => { answer = { resolve, reject } }) })
  const Db = class extends Store {}
  store = new Db()
  holds = new Function('window', 'IDBDatabase', 'HTMLInputElement', 'HTMLTextAreaElement', `${src}\nreturn workInHand`)(page, Db, Line, Text)({ sites: () => sites })
  vi.advanceTimersByTime(60_000)
})
afterEach(() => { vi.useRealTimers() })
let store: Store

function type (el: Field, value: string) {
  el.value = value
  const e = new Event('input')
  Object.defineProperty(e, 'target', { value: el })
  page.dispatchEvent(e)
}

it('goes when nothing is left on it', () => {
  expect(holds()).toBe(null)
})
it('stays for a search typed a moment ago, not for one from before', () => {
  const search = new Line()
  type(search, 'chaos res')
  expect(holds()).toBe('something typed')
  vi.advanceTimersByTime(11 * 60_000)
  expect(holds()).toBe(null)
})
it('stays for a text left half written, however long', () => {
  const guide = new Text()
  type(guide, 'https://www.pathofexile.com/fullscreen-atlas')
  vi.advanceTimersByTime(3 * 60 * 60_000)
  expect(holds()).toBe('something typed')
  type(guide, ' ')
  expect(holds()).toBe(null)
})
it('goes when the field is gone, or was only a tick or a number', () => {
  const search = new Line()
  type(search, 'x')
  search.isConnected = false
  const amount = Object.assign(new Line(), { type: 'number' })
  type(amount, '5')
  expect(holds()).toBe(null)
})
it('stays while something is written down, and a moment longer', () => {
  store.transaction('days', 'readonly')
  expect(holds()).toBe(null)
  store.transaction('days', 'readwrite')
  expect(holds()).toBe('something on its way')
  store.made[1].dispatchEvent(new Event('complete'))
  expect(holds()).toBe('something on its way')
  vi.advanceTimersByTime(3000)
  expect(holds()).toBe(null)
})
it('stays while an answer is on its way, also one that never comes', async () => {
  const asked = page.fetch()
  expect(holds()).toBe('something on its way')
  answer.reject(new Error('offline'))
  await expect(asked).rejects.toThrow('offline')
  vi.advanceTimersByTime(3000)
  expect(holds()).toBe(null)
})
it('stays while the app owes it an answer, not for ever', () => {
  const ask = (id: number, op = 'x') => { holds.asked(JSON.stringify({ name: 'CLIENT->MAIN::woke-request', payload: { id, op, args: null } })) }
  const hear = (id: number) => { holds.heard(JSON.stringify({ name: 'MAIN->CLIENT::woke-response', payload: { id, ok: true, data: { id: 1 } } })) }
  ask(1); ask(2)
  hear(1); hear(7)
  vi.advanceTimersByTime(3000)
  expect(holds()).toBe('something on its way')
  hear(2)
  expect(holds()).toBe('something on its way')
  vi.advanceTimersByTime(3000)
  expect(holds()).toBe(null)
  ask(3)
  vi.advanceTimersByTime(60_000)
  expect(holds()).toBe(null)
  ask(4, 'stash-sign-in')
  vi.advanceTimersByTime(29 * 60_000)
  expect(holds()).toBe('something on its way')
  vi.advanceTimersByTime(60_000)
  expect(holds()).toBe(null)
})
it('stays for a site you went on in', () => {
  sites = [{ src: 'https://www.poelab.com/', url: 'https://www.poelab.com/' }, { src: 'https://x.test/', url: '' }]
  expect(holds()).toBe(null)
  sites[0].url = 'https://www.poelab.com/uber'
  expect(holds()).toBe('a site')
})
