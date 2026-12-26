// The sounds that call you back (a whisper, a live search's result, a big card)
// are heard, also when the PC's sound starts late, and when the line was
// written while the page was still loading: once, and not twice. What each
// sound gives to the PC is measured as it leaves the page.
import fs from 'fs'
import path from 'path'
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, type FakeApp } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Heard = { freqs: number[], peak: number, contexts: Array<{ state: string }> }
type Tap = { tap: Heard, late: number }
type Played = { freq: number, at: number, end?: number }

// Every sound the page makes, with how loud it got. `late`: ms before each
// one's clock starts, as with a sound device that was asleep.
async function listen (page: Page, late = 0) {
  await page.addInitScript((late) => {
    const w = window as unknown as Tap
    w.tap = { freqs: [], peak: 0, contexts: [] }
    w.late = late
    // Every note over every load of the page, and when the page ended under it.
    // An empty page has no storage.
    const store = location.protocol === 'about:' ? null : localStorage
    const notes = () => JSON.parse(store?.getItem('test-notes') ?? '[]') as Played[]
    const write = (all: Played[]) => { store?.setItem('test-notes', JSON.stringify(all)) }
    window.addEventListener('pagehide', () => { write(notes().map(n => n.end ? n : { ...n, end: Date.now() })) })
    const Real = window.AudioContext
    window.AudioContext = class extends Real {
      ear: AnalyserNode
      constructor () {
        super()
        this.ear = super.createAnalyser()
        this.ear.fftSize = 32768
        w.tap.contexts.push(this)
        const data = new Float32Array(32768)
        const timer = setInterval(() => {
          this.ear.getFloatTimeDomainData(data)
          for (const v of data) w.tap.peak = Math.max(w.tap.peak, Math.abs(v))
          if (this.state === 'closed') clearInterval(timer)
        }, 10)
        if (w.late) {
          super.suspend()
          setTimeout(() => { super.resume() }, w.late)
        }
      }

      async resume () { if (!w.late) await super.resume() }
      createGain () { const g = super.createGain(); g.connect(this.ear); return g }
      createOscillator () {
        const o = super.createOscillator()
        const start = o.start.bind(o)
        o.start = (at) => {
          w.tap.freqs.push(o.frequency.value)
          write([...notes(), { freq: o.frequency.value, at: Date.now() }])
          start(at)
        }
        return o
      }
    }
  }, late)
}
const heard = (page: Page) => page.evaluate(() => {
  const { tap } = window as unknown as Tap
  return { freqs: tap.freqs, peak: tap.peak, open: tap.contexts.filter(c => c.state !== 'closed').length }
})

let tick = 910000
const p2 = (n: number) => String(n).padStart(2, '0')
const stamp = () => { const d = new Date(); return `${d.getFullYear()}/${p2(d.getMonth() + 1)}/${p2(d.getDate())} ${p2(d.getHours())}:${p2(d.getMinutes())}:${p2(d.getSeconds())}` }
const LEAGUE = { poe1: 'Settlers', poe2: 'Standard' }
const whisper = (who: string, game: 'poe1' | 'poe2') =>
  `${stamp()} ${tick++} cff94598 [INFO Client 21088] @From ${who}: Hi, I would like to buy your Headhunter Leather Belt listed for 120 divine in ${LEAGUE[game]} (stash tab "Sale"; position: left 3, top 5)`
const card = (name: string) => `${stamp()} ${tick++} 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{${name}}`

const clear = (userData: string) => {
  for (const dir of ['woke-offer-history', 'woke-offer-history-poe2']) fs.rmSync(path.join(userData, dir), { recursive: true, force: true })
}
// Lines the game writes while the page loads: nothing of it listens yet. In the
// next whole second, as the log's times are.
async function whileLoading (page: Page, app: FakeApp, lines: () => string[]) {
  await expect.poll(() => app.logFollowed).toBe(true)
  await page.route('**/index-*.js', async route => { await new Promise(resolve => setTimeout(resolve, 2500)); await route.continue() })
  await page.reload({ waitUntil: 'commit' })
  await page.waitForTimeout(1100)
  app.appendClientLog(lines())
  await page.unroute('**/index-*.js', undefined).catch(() => {})
}

for (const game of ['poe1', 'poe2'] as const) {
  const TRADE = { wmType: 'woke-trade', ping: true }

  test(`${game}: a whisper is heard, once`, async ({ overlay, page, fakeApp }) => {
    clear(fakeApp.opts.userData)
    await listen(page)
    await overlay.boot({ game, widgets: [TRADE] })
    await overlay.log([whisper('Kaltenhalt', game)])
    await expect(overlay.shelfLines('trade')).toContainText('Kaltenhalt')
    await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
    await expect.poll(async () => (await heard(page)).open).toBe(0)
    expect((await heard(page)).freqs).toEqual([660])
  })

  test(`${game}: a whisper is heard when the PC's sound starts late`, async ({ overlay, page, fakeApp }) => {
    clear(fakeApp.opts.userData)
    await listen(page, 1500)
    await overlay.boot({ game, widgets: [TRADE] })
    await overlay.log([whisper('Kaltenhalt', game), whisper('Second_buyer', game)])
    await expect(overlay.shelfLines('trade')).toHaveCount(2)
    // Not a note before the clock moves: it can't have run out unheard.
    expect((await heard(page)).freqs).toEqual([])
    await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
    // Both waited for the same start: one sound.
    await expect.poll(async () => (await heard(page)).open).toBe(0)
    expect((await heard(page)).freqs).toEqual([660])
  })

  test(`${game}: a whisper written while the page loads is shown and heard, once`, async ({ overlay, page, fakeApp }) => {
    clear(fakeApp.opts.userData)
    await listen(page)
    await overlay.boot({ game, widgets: [TRADE] })
    await whileLoading(page, fakeApp, () => [whisper('Kaltenhalt', game)])
    await expect(overlay.shelfLines('trade')).toHaveCount(1, { timeout: 20_000 })
    await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
    await page.waitForTimeout(3000)
    expect((await heard(page)).freqs).toEqual([660])
    await expect(overlay.shelfLines('trade')).toHaveCount(1)

    // The next load has it from before: shown again, and silent.
    await page.waitForTimeout(1100)
    await page.reload()
    await expect(overlay.shelfLines('trade')).toHaveCount(1, { timeout: 20_000 })
    await page.waitForTimeout(1500)
    expect((await heard(page)).freqs).toEqual([])
  })
}

// A page that ends and comes back, with a line written at some moment around its
// start: announced once, whichever page was there. Every 100 ms with
// WOKE_EVERY_STEP=1, else a few; the start itself falls on other parts of the
// second each time.
const steps = (from: number, to: number) => {
  const all = Array.from({ length: (to - from) / 100 + 1 }, (_, i) => from + i * 100)
  return process.env.WOKE_EVERY_STEP ? all : all.filter((_, i) => i % 5 === 0)
}
type Ends = 'reload' | 'twice' | 'crash' | 'browser'
async function acrossStarts (page: Page, app: FakeApp, ends: Ends, at: number[], freq: number, write: (i: number) => string, shown: (i: number) => Promise<void>) {
  // A page that ends 0.1 s into the sound leaves a click: the next one plays it
  // again. Up to 0.25 s it can go either way, each time the page ends.
  const times = async () => {
    // The page can be on its way.
    const all = await page.evaluate(() => JSON.parse(localStorage.getItem('test-notes') ?? '[]') as Played[]).catch(() => [])
    const long = all.filter(n => n.freq === freq).map(n => (n.end ?? Infinity) - n.at)
    return { whole: long.filter(ms => ms > 250).length, cut: long.filter(ms => ms >= 100 && ms <= 250).length }
  }
  let kept: string | undefined
  if (ends === 'browser') {
    // As the native app does when its browser ends: the page's own storage is
    // gone, and the next one is handed what the last one told.
    await page.exposeFunction('wokeKeeps', (what: { heard?: string }) => { kept = what.heard ?? kept })
  }
  const wrong: string[] = []
  const comesBack = () => page.addInitScript((text) => {
    // The empty page between the two has no storage.
    if (location.protocol === 'about:') return
    const w = window as unknown as { wokeHeard?: string, wokeKeeps: (what: object) => void }
    sessionStorage.clear()
    Object.defineProperty(w, 'wokeHeard', { get: () => text, set: () => {}, configurable: true })
    let tell: ((what: object) => void) | undefined
    Object.defineProperty(w, 'wokeTell', { get: () => (what: object) => { w.wokeKeeps(what); tell?.(what) }, set: (t) => { tell = t }, configurable: true })
  }, kept)
  if (ends === 'browser') {
    // One that tells, first.
    await comesBack()
    await page.reload()
    await expect.poll(() => kept).toBeTruthy()
    await page.waitForTimeout(1500)
  }
  for (const [i, step] of at.entries()) {
    const end = Math.ceil(Date.now() / 1000) * 1000 + 2000 + (i * 370) % 1000
    const before = await times()
    const line = (async () => {
      await new Promise(resolve => setTimeout(resolve, end + step - Date.now()))
      app.appendClientLog([write(i)])
    })()
    await new Promise(resolve => setTimeout(resolve, end - Date.now()))
    if (ends === 'crash') {
      // The page is gone at once and the app waits a second or two before it
      // loads it again, in the same window: what it stored is still there. (Playwright
      // can't go on with a page that really crashed; page-crash.mjs shows that
      // the storage survives a real one.)
      const url = page.url()
      await page.goto('about:blank')
      await new Promise(resolve => setTimeout(resolve, 2000))
      page.goto(url, { waitUntil: 'commit' }).catch(() => {})
    }
    if (ends === 'browser') {
      // The old browser ends first, and the app hands the new one all it was told by then.
      const url = page.url()
      await page.goto('about:blank')
      await comesBack()
      page.goto(url, { waitUntil: 'commit' }).catch(() => {})
    }
    if (ends === 'reload' || ends === 'twice') await page.reload({ waitUntil: 'commit' })
    if (ends === 'twice') {
      // Once more soon after: before the page is up, while it reads the log,
      // or as the sound starts.
      await new Promise(resolve => setTimeout(resolve, 100 + (i * 230) % 1700))
      await page.reload({ waitUntil: 'commit' })
    }
    await line
    await expect.poll(async () => (await times()).whole, { timeout: 15_000 }).toBeGreaterThan(before.whole).catch(() => {})
    // Long enough for the page to say it a second time.
    await page.waitForTimeout(2500)
    const now = await times()
    const whole = now.whole - before.whole, cut = now.cut - before.cut
    const eitherWay = whole === 0 && cut >= 1 && cut <= (ends === 'twice' ? 2 : 1)
    if (whole !== 1 && !eitherWay) wrong.push(`written ${step} ms from the end, ${end % 1000} into the second: ${whole} times, ${cut} cut off`)
    else await shown(i).catch(() => { wrong.push(`written ${step} ms from the end, ${end % 1000} into the second: heard, but not shown on top`) })
  }
  expect(wrong).toEqual([])
}
for (const game of ['poe1', 'poe2'] as const) {
  for (const [ends, name, at, late] of [
    ['reload', 'loads again', steps(-1500, 2000), 0],
    ['twice', 'loads again twice', steps(-1500, 2000), 0],
    ['reload', 'loads again, with a sound that starts late,', steps(-1500, 2000), 1200],
    ['browser', 'comes back in a new browser, as after a switch of games,', steps(-1500, 2000), 0],
    ['crash', 'crashed', steps(-1500, 3000), 0]
  ] as Array<[Ends, string, number[], number]>) {
    test(`${game}: a whisper around the moment the page ${name} is heard once`, async ({ overlay, page, fakeApp }) => {
      test.setTimeout(60_000 + at.length * 25_000)
      clear(fakeApp.opts.userData)
      await listen(page, late)
      await overlay.boot({ game, widgets: [{ wmType: 'woke-trade', ping: true }] })
      await expect.poll(() => fakeApp.logFollowed).toBe(true)
      await page.waitForTimeout(1500)
      await acrossStarts(page, fakeApp, ends, at, 660, i => whisper(`Buyer_${i}`, game),
        i => expect(overlay.shelfLines('trade').first()).toContainText(`Buyer_${i}`))
    })
  }
}

// A live search, with a made-up results page in the trade site's place: the
// tool's own scripts count its rows and read the newest.
type Results = { rows: Array<{ name: string, price: string }>, breaks?: boolean, asked: string[] }
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a live search's new result is heard, counted and named, once, with the overlay shut`, async ({ overlay, page }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await listen(page)
    const site = `https://www.pathofexile.com/${game === 'poe2' ? 'trade2/search/poe2' : 'trade/search'}/Standard`
    const list = { levelling: true, entries: [{ id: 1, name: 'Live one', url: `${site}/a/live`, category: 'Rings', pinned: false, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null }] }
    await overlay.boot({
      game,
      overlayActive: true,
      ...(game === 'poe2' ? { patch: poe2League } : {}),
      widgets: [{ wmType: 'woke-trade-searches', wmWants: 'show', liveAlert: true, followLeague: false, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 5 }, ...(game === 'poe2' ? { entries: [], poe2: list } : list) }]
    })
    const w = overlay.widget('woke-trade-searches')
    await w.locator('[data-row="s:1"]').getByText('Live one').click()
    await expect.poll(() => w.locator('webview').evaluate(el => (el as HTMLElement & { src: string }).src)).toBe(`${site}/a/live`)
    await w.locator('webview').evaluate((el) => {
      const results: Results = { rows: [{ name: 'Old ring', price: '1 chaos' }], asked: [] }
      Object.assign(window, { results })
      ;(el as unknown as { executeJavaScript: (code: string) => Promise<unknown> }).executeJavaScript = async (code) => {
        results.asked.push(code)
        if (results.breaks && code.includes('itemName')) throw new Error('The page is gone')
        const doc = document.implementation.createHTMLDocument()
        doc.body.innerHTML = `<div class="resultset">${results.rows.map((r, i) => `<div class="row" data-id="${i}"><span class="itemName">${r.name}</span><span data-field="price">${r.price}</span></div>`).join('')}</div>`
        return new Function('document', `return ${code}`)(doc)
      }
    })
    const add = (name: string, breaks = false) => page.evaluate(({ name, breaks }) => {
      const { results } = window as unknown as { results: Results }
      results.breaks = breaks
      results.rows.unshift({ name, price: '5 divine' })
    }, { name, breaks })
    const asks = () => page.evaluate(() => (window as unknown as { results: Results }).results.asked.length)
    await expect.poll(asks).toBeGreaterThan(1)
    // Shut: it runs on, and what was there already is no news.
    overlay.app.focusGame(true)
    const icon = overlay.dockIcon('trade-live')
    await expect(icon).toBeVisible()
    expect((await heard(page)).freqs).toEqual([])

    await add('New ring')
    await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
    await expect(overlay.shelfLines('trade-live')).toContainText('New ring · 5 divine')
    await expect(icon).toContainText('1')
    const after = await asks()
    await expect.poll(asks).toBeGreaterThan(after + 2)
    expect((await heard(page)).freqs).toEqual([880])

    // Its page can't say what is new: counted and heard all the same, and once.
    await add('Newest ring', true)
    await expect.poll(async () => (await heard(page)).freqs).toEqual([880, 880])
    const then = await asks()
    await expect.poll(asks).toBeGreaterThan(then + 2)
    expect((await heard(page)).freqs).toEqual([880, 880])
    await expect(icon).toContainText('2')
  })
}

// Stacked decks are PoE 1 only. The Doctor is 900c, a Divine Orb 180c.
const DENSE = '**/poe.ninja/poe1/api/economy/current/dense/overviews*'
const DECKS = 'woke-stacked-decks'
const tracker = (config: { widgets: Array<{ wmType: string }> }) => {
  Object.assign(config.widgets.find(x => x.wmType === DECKS)!, { session: null, seenUntil: 0, hitDiv: 1, hitPopup: true, hitSound: true })
}

test('a big card drawn before the first prices came is heard and shown, once', async ({ overlay, page }) => {
  let prices = () => {}
  const here = new Promise<void>(resolve => { prices = resolve })
  await page.route(DENSE, async route => { await here; await route.fulfill({ json: JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json')) }) })
  await listen(page)
  await overlay.boot({ patch: tracker })
  await overlay.log([card('The Doctor')])
  await expect(overlay.dockIcon('stacked-decks')).toBeVisible()
  expect((await heard(page)).freqs).toEqual([])
  prices()
  await expect(page.locator('[data-deck="big-hit"]')).toContainText('The Doctor', { timeout: 15_000 })
  await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
  await page.waitForTimeout(1500)
  expect((await heard(page)).freqs).toEqual([660, 880, 1320])
})

test('a big card drawn while the page loads is heard and shown, once', async ({ overlay, page, fakeApp }) => {
  await listen(page)
  await overlay.boot({ patch: tracker })
  await whileLoading(page, fakeApp, () => [card('The Doctor')])
  await expect(page.locator('[data-deck="big-hit"]')).toContainText('The Doctor', { timeout: 20_000 })
  await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
  await page.waitForTimeout(3000)
  expect((await heard(page)).freqs).toEqual([660, 880, 1320])
})

// The first card of a session, and the page is gone before it saved that session:
// the next one starts a session of its own, with the prices there before the log.
test('a big card whose session was never saved is heard and shown, once', async ({ overlay, page, fakeApp }) => {
  await listen(page, 1500)
  let wait = 0
  await page.routeWebSocket(/\/events$/, ws => {
    const app = ws.connectToServer()
    ws.onMessage(text => {
      if (wait && String(text).includes('game-log-tail')) setTimeout(() => { app.send(text) }, wait)
      else app.send(text)
    })
  })
  await overlay.boot({ patch: tracker })
  await expect.poll(() => fakeApp.logFollowed).toBe(true)
  await page.waitForTimeout(1500)
  const url = page.url()
  fakeApp.appendClientLog([card('The Doctor')])
  await expect.poll(() => page.evaluate(() => JSON.parse(sessionStorage.getItem('woke-heard') ?? '{}').cards?.length), { intervals: [50] }).toBe(1)
  await page.goto('about:blank')
  // As a crash leaves it: nothing of that session was written.
  await fakeApp.settled(300, 5000)
  await fakeApp.writeConfig(overlay.config!)
  wait = 5000
  await page.goto(url)
  await expect(page.locator('[data-deck="big-hit"]')).toContainText('The Doctor', { timeout: 20_000 })
  await expect.poll(async () => (await heard(page)).freqs, { timeout: 15_000 }).toEqual([660, 880, 1320])
  await page.waitForTimeout(3000)
  expect((await heard(page)).freqs).toEqual([660, 880, 1320])
})

for (const [ends, name, at, late] of [
  ['reload', 'loads again', steps(-1500, 2000), 0],
  ['twice', 'loads again twice', steps(-1500, 2000), 0],
  ['reload', 'loads again, with a sound that starts late,', steps(-1500, 2000), 1200],
  ['browser', 'comes back in a new browser, as after a switch of games,', steps(-1500, 2000), 0],
  ['crash', 'crashed', steps(-1500, 3000), 0]
] as Array<[Ends, string, number[], number]>) {
  test(`a big card around the moment the page ${name} is heard once`, async ({ overlay, page, fakeApp }) => {
    test.setTimeout(60_000 + at.length * 25_000)
    await listen(page, late)
    await overlay.boot({ patch: tracker })
    await expect.poll(() => fakeApp.logFollowed).toBe(true)
    await page.waitForTimeout(1500)
    // Its first note.
    await acrossStarts(page, fakeApp, ends, at, 660, () => card('The Doctor'), async () => {})
  })
}

// What the browser does with notes given to a sound that isn't running yet, as
// the tools did before: they wait for its clock, so they come late and aren't lost.
test('notes planned before a late start wait for it', async ({ page }) => {
  await listen(page, 1500)
  await page.goto('about:blank')
  await page.evaluate(() => {
    const ctx = new AudioContext(), osc = ctx.createOscillator(), gain = ctx.createGain()
    gain.gain.setValueAtTime(0.12, ctx.currentTime)
    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.4)
    osc.connect(gain).connect(ctx.destination)
    osc.start()
    osc.stop(ctx.currentTime + 0.4)
  })
  await page.waitForTimeout(1000)
  expect((await heard(page)).peak).toBe(0)
  await expect.poll(async () => (await heard(page)).peak).toBeGreaterThan(0.08)
})
