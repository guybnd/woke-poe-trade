// The sounds that call you back (a whisper, a live search's result, a big card)
// are heard, also when the PC's sound starts late, and when the line was
// written while the page was still loading: once, and not twice. What each
// sound gives to the PC is measured as it leaves the page.
import fs from 'fs'
import path from 'path'
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, type FakeApp } from './harness'

type Heard = { freqs: number[], peak: number, contexts: Array<{ state: string }> }
type Tap = { tap: Heard, late: number }

// Every sound the page makes, with how loud it got. `late`: ms before each
// one's clock starts, as with a sound device that was asleep.
async function listen (page: Page, late = 0) {
  await page.addInitScript((late) => {
    const w = window as unknown as Tap
    w.tap = { freqs: [], peak: 0, contexts: [] }
    w.late = late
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
        o.start = (at) => { w.tap.freqs.push(o.frequency.value); start(at) }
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
