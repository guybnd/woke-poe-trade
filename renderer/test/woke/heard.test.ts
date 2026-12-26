// What was heard, kept over a new load of the page (shared/heard.ts).
import { afterEach, beforeEach, expect, test, vi } from 'vitest'

const START = new Date(2026, 11, 25, 12, 0, 0).getTime()
type W = { wokeHeard?: string, wokeTell?: (what: { heard: string }) => void }
const w = globalThis as W
const store = new Map<string, string>()
const sessionStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => { store.set(k, v) },
  clear: () => { store.clear() }
}

// A page that began to load now.
async function page () {
  vi.resetModules()
  vi.spyOn(performance, 'timeOrigin', 'get').mockReturnValue(Date.now())
  return await import('@/web/woke/shared/heard')
}
const inLog = (at: number) => Math.floor(at / 1000) * 1000

beforeEach(() => {
  vi.useFakeTimers({ now: START, toFake: ['Date'] })
  vi.stubGlobal('window', globalThis)
  vi.stubGlobal('sessionStorage', sessionStorage)
  sessionStorage.clear()
  delete w.wokeHeard
  delete w.wokeTell
})
afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); vi.unstubAllGlobals() })

test('a line written around a reload is news once, on every part of the second', async () => {
  for (let part = 0; part < 1000; part += 100) {
    for (let step = -1500; step <= 2000; step += 100) {
      // With the old page still there, it either heard it or not.
      for (const got of step < 0 ? [true, false] : [false]) {
        store.clear()
        vi.setSystemTime(START)
        const old = await page()
        const load = START + 100_000 + part
        const written = load + step
        const line = `line ${written}`
        const what = `${part} ${step} ${got}`
        if (got) {
          vi.setSystemTime(written)
          old.heard([line])
        }
        vi.setSystemTime(load)
        const now = await page()
        vi.setSystemTime(load + 2500)
        expect(now.isNews(line, inLog(written)), what).toBe(!got)
        now.heard([line])
        expect(now.isNews(line, inLog(written)), what).toBe(false)
        vi.setSystemTime(load + 5000)
        expect((await page()).isNews(line, inLog(written)), what).toBe(false)
      }
    }
  }
})

test('from before the app started, and from long ago, is no news', async () => {
  const { isNews } = await page()
  expect(isNews('a', START - 1000)).toBe(false)
  expect(isNews('a', START)).toBe(true)
  vi.setSystemTime(START + 60_000)
  expect(isNews('a', START)).toBe(false)
})

test('a line about to be heard is left to the next page, not to this one', async () => {
  const old = await page()
  old.announcing('a')
  expect(old.isNews('a', START)).toBe(false)
  expect((await page()).isNews('a', START)).toBe(true)
})

test('a card not checked or heard yet is left to the next page', async () => {
  const old = await page()
  old.keepCards([{ line: 'c', name: 'The Doctor', deck: 3, session: 's', at: START }])
  const now = await page()
  expect(now.keptCards().map(c => c.line)).toEqual(['c'])
  now.heard(['c'])
  expect((await page()).keptCards()).toEqual([])
})

test("the native app's word counts when the browser itself ended", async () => {
  let told = ''
  w.wokeTell = (what) => { told = what.heard }
  w.wokeHeard = JSON.stringify({ from: START - 5000 })
  const old = await page()
  // Written while the app started.
  expect(old.isNews('early', START - 4000)).toBe(true)
  expect(old.isNews('before', START - 6000)).toBe(false)
  old.heard(['a'])
  old.keepCards([{ line: 'c', name: 'The Doctor', deck: 3, session: 's', at: START }])
  sessionStorage.clear()
  w.wokeHeard = told
  vi.setSystemTime(START + 4000)
  const now = await page()
  expect(now.isNews('a', START)).toBe(false)
  expect(now.isNews('b', START)).toBe(true)
  expect(now.keptCards().map(c => c.line)).toEqual(['c'])
  now.heard(['c'])
  expect((await page()).keptCards()).toEqual([])
})

test('what is kept stays small', async () => {
  const p = await page()
  p.heard(['a'])
  vi.setSystemTime(START + 121_000)
  p.heard(['b'])
  expect(JSON.parse(sessionStorage.getItem('woke-heard')!).lines.map((l: string[]) => l[0])).toEqual(['b'])
})
