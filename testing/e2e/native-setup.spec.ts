// The native app's settings from the first start on, with nothing of today's
// main process: today's pages in Chromium, answered by the native code itself
// (spike/native/crates/setup/examples/page.rs). Only its windows are missing.
// Needs that program: WOKE_NATIVE_PAGE=<path>. Without it these don't run.
import { spawn, type ChildProcess } from 'child_process'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { createInterface } from 'readline'
import { fileURLToPath } from 'url'
import { test, expect, type Page } from '@playwright/test'

// The native side's own run names its page with it.
const PROGRAM = process.env.WOKE_NATIVE_HOST ? undefined : process.env.WOKE_NATIVE_PAGE
const DIST = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../renderer/dist')
const SITE = 'https://woke.invalid'
type Game = 'poe1' | 'poe2'
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Json = any
const LOGS = {
  poe1: 'C:\\Steam\\steamapps\\common\\Path of Exile\\logs\\Client.txt',
  poe2: 'C:\\Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt'
}
const POE2_LEAGUE = 'Conquerors of Wraeclast'
const KINDS: Record<string, string> = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.woff2': 'font/woff2', '.wasm': 'application/wasm' }

/** The native app's side of one run. */
class Native {
  readonly desk: string[] = []
  readonly log: string[] = []
  script = ''
  wantsSetup = false
  private quits = false
  /** It ended, or stopped listening, before the test said so. */
  crashed = false
  private readonly to: ChildProcess
  private readonly replies = new Map<number, (r: Json) => void>()
  private asked = 0
  private seen: Array<(v: Json) => void> = []
  private words: (text: string) => void = () => {}
  private early: string[] = []
  private readonly ready: Promise<void>
  readonly ended: Promise<void>

  constructor (readonly kept: string, readonly game: Game, private readonly leagues: { poe1: string[], poe2: string[] }) {
    this.to = spawn(PROGRAM!, { stdio: ['pipe', 'pipe', 'inherit'] })
    this.ended = new Promise(resolve => this.to.on('exit', () => { this.crashed = !this.quits; resolve() }))
    this.to.stdin!.on('error', () => { this.crashed ||= !this.quits })
    this.ready = new Promise(resolve => {
      createInterface({ input: this.to.stdout! }).on('line', line => {
        const v = JSON.parse(line)
        if (v.ready) { this.script = v.ready.script; this.wantsSetup = v.ready.wantsSetup; resolve() }
        else if (v.say != null) this.words(v.say)
        else if (v.desk != null) this.desk.push(v.desk)
        else if (v.log != null) this.log.push(v.log)
        else if (v.native) this.seen.shift()?.(v.native)
        else if (v.reply) { this.replies.get(v.reply.id)?.(v.reply); this.replies.delete(v.reply.id) }
      })
    })
    const found = (g: Game) => [{ path: LOGS[g], source: 'steam', modified: Date.now(), size: 1 }]
    this.tell({ start: { kept, game, page: DIST, logs: { poe1: found('poe1'), poe2: found('poe2') } } })
  }

  tell (v: Json) { this.to.stdin!.write(JSON.stringify(v) + '\n') }
  say (name: string, payload: Json) { this.words(JSON.stringify({ name, payload })) }
  /** What the native parts read from the settings now. */
  async reads (): Promise<Json> { return await new Promise(resolve => { this.seen.push(resolve); this.tell({ native: true }) }) }
  /** In the app the page ends with the program. Here it stays open a while: what it says then goes nowhere. */
  async quit () { this.words = () => {}; this.tell({ quit: true }); this.quits = true; await this.ended }
  kill () { this.quits = true; this.to.kill() }

  /** Today's page, as the native app's browser window opens it. */
  async open (page: Page, hash = '') {
    await this.ready
    await page.exposeBinding('nativeHears', (_, text: string) => { if (!this.quits) this.tell({ hear: text }) })
    await page.addInitScript(() => {
      const from = new EventTarget() as EventTarget & { postMessage: (t: string) => void }
      from.postMessage = t => { (window as Json).nativeHears(t) }
      ;(window as Json).chrome = { ...(window as Json).chrome, webview: from }
      ;(window as Json).nativeSays = (t: string) => { from.dispatchEvent(new MessageEvent('message', { data: t })) }
    })
    await page.addInitScript({ content: this.script })
    this.words = text => { page.evaluate(t => { (window as Json).nativeSays?.(t) }, text).catch(() => {}) }
    await page.route('**/*', async route => {
      const url = new URL(route.request().url())
      if (url.origin !== SITE) { await route.abort(); return }
      if (url.pathname.startsWith('/proxy/')) {
        const poe1 = url.pathname.endsWith('/api/leagues')
        if (poe1) await route.fulfill({ json: this.leagues.poe1.map(id => ({ id, realm: 'pc', rules: id.startsWith('Hardcore') ? [{ id: 'Hardcore' }] : [] })) })
        else if (url.pathname.endsWith('/api/trade2/data/leagues')) await route.fulfill({ json: { result: this.leagues.poe2.map(id => ({ id, realm: 'poe2', text: id })) } })
        else await route.fulfill({ status: 404, body: '' })
        return
      }
      if (url.pathname === '/config') {
        const id = ++this.asked
        const r = await new Promise<Json>(resolve => { this.replies.set(id, resolve); this.tell({ ask: { id, method: 'GET', path: '/config' } }) })
        await route.fulfill({ status: r.status, contentType: 'application/json', body: r.body })
        return
      }
      const file = path.join(DIST, decodeURIComponent(url.pathname))
      if (!file.startsWith(DIST) || !fs.existsSync(file) || !fs.statSync(file).isFile()) { await route.fulfill({ status: 404, body: '' }); return }
      await route.fulfill({ body: fs.readFileSync(file), contentType: KINDS[path.extname(file)] ?? 'application/octet-stream' })
    })
    await page.goto(`${SITE}/index.html${hash}`)
  }
}

const game = (page: Page, name: string) => page.locator('[data-qa="setup-game"]').getByRole('radio', { name, exact: true })
const step = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name: new RegExp(name) }).click()
const league = (page: Page, name: string) => page.locator('[data-league-chips]').first().getByRole('radio', { name, exact: true })
const leagues = () => ({ poe1: ['Standard', 'Covens', 'Hardcore Covens'], poe2: [POE2_LEAGUE, `HC ${POE2_LEAGUE}`, 'Standard', 'Hardcore'] })
const SAVED = { timeout: 25_000 }
test.describe.configure({ timeout: 120_000 })
test.skip(!PROGRAM, 'needs the native program')

let kept = ''
let runs: Native[] = []
test.beforeEach(() => { kept = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-native-setup-')); runs = [] })
test.afterEach(() => {
  const crashed = runs.some(r => r.crashed)
  for (const r of runs) r.kill()
  fs.rmSync(kept, { recursive: true, force: true })
  expect(crashed, 'the native program ended by itself').toBe(false)
})
const start = (g: Game, list = leagues()) => { const n = new Native(kept, g, list); runs.push(n); return n }

const other = { poe1: 'poe2', poe2: 'poe1' } as const
const NAME = { poe1: 'Path of Exile', poe2: 'Path of Exile 2' }

/** The first start, through every step of setup. */
async function firstTime (page: Page, picked: Game, running: Game): Promise<Native> {
  const app = start(running)
  await app.open(page, '#setup')
  expect(app.wantsSetup).toBe(true)
  app.tell({ open: true })
  await game(page, NAME[picked]).click()
  await expect(page.getByText(LOGS[picked])).toBeVisible(SAVED)
  await expect.poll(async () => (await app.reads()).prefs.game, SAVED).toBe(picked)
  await step(page, 'League')
  await league(page, 'Standard').click()
  await expect.poll(async () => (await app.reads())[picked].league, SAVED).toBe('Standard')
  await step(page, 'Tools')
  await page.getByRole('switch', { name: 'Market', exact: true }).click()
  await step(page, 'Ready')
  await page.getByRole('button', { name: 'Finish' }).click()
  await expect.poll(() => app.desk, SAVED).toContain('close setup')
  app.tell({ closed: true })
  await expect.poll(() => app.desk).toContain('setup closed')
  return app
}

for (const g of ['poe1', 'poe2'] as const) {
  for (const running of [g, other[g]]) {
    test(`first start, set up for ${g} with ${running} running, and the next start has it all`, async ({ page, context }) => {
      await page.setViewportSize({ width: 820, height: 600 })
      const app = await firstTime(page, g, running)
      // The app starts again for the other game only when it has to.
      expect(app.desk.includes('restart')).toBe(g !== running)
      const before = await app.reads()
      expect(before.setupDone).toBe(true)
      expect(before.prefs).toMatchObject({ wizardShown: true, lastGame: g, game: g })
      expect(before.value.woke.off).toEqual(['market'])
      await app.quit()

      const next = start(g)
      const again = await context.newPage()
      await next.open(again)
      expect(next.wantsSetup).toBe(false)
      await expect.poll(() => next.desk, SAVED).toContain('page ready')
      const now = await next.reads()
      expect(now[g].league).toBe('Standard')
      expect(now.value.woke.off).toEqual(['market'])
      expect(now[g].keys.length).toBeGreaterThan(3)
      expect(now[g].keys).toEqual(before[g].keys)
    })
  }

  test(`Finish right after another change is kept while the overlay saves too (${g})`, async ({ page }) => {
    await page.setViewportSize({ width: 820, height: 600 })
    const app = start(g)
    await app.open(page, '#setup')
    app.tell({ open: true })
    await step(page, 'Tools')
    // This save is under way for 3 s: no other page is there to say it has saved.
    await page.getByRole('switch', { name: 'Market', exact: true }).click()
    await step(page, 'Ready')
    await page.getByRole('button', { name: 'Finish' }).click()
    app.tell({ overlaySaves: 21 })
    await expect.poll(() => app.desk, SAVED).toContain('close setup')
    const now = await app.reads()
    expect(now.setupDone).toBe(true)
    expect(now.value.woke.off).toEqual(['market'])
    expect(now.value.fontSize).toBe(21)
  })

  test(`what is changed in Settings reaches the native parts, and stays (${g})`, async ({ page, context }) => {
    await page.setViewportSize({ width: 1600, height: 1000 })
    const list = leagues()
    fs.mkdirSync(path.join(kept, 'apt-data'), { recursive: true })
    fs.writeFileSync(path.join(kept, 'apt-data/woke-app.json'), JSON.stringify({ wizardShown: true, game: g, lastGame: g }))
    const app = start(g, list)
    const errors: string[] = []
    page.on('pageerror', e => errors.push(e.message))
    await app.open(page)
    await expect.poll(() => app.desk, SAVED).toContain('page ready')
    // As tools.rs opens it: the settings it has, with Settings open.
    // Once the page has saved all it filled in: the app joins a save on its way
    // with its own change, but this one is only told to the page.
    let value: Json = null
    await expect.poll(async () => {
      const was = JSON.stringify(value)
      app.say('MAIN->CLIENT::config-flush', null)
      await page.waitForTimeout(700)
      value = (await app.reads()).value
      return value.widgets?.some((w: Json) => w.wmType === 'settings') && JSON.stringify(value) === was
    }, SAVED).toBe(true)
    value.widgets.find((w: Json) => w.wmType === 'settings').wmWants = 'show'
    app.say('MAIN->CLIENT::config-changed', { contents: JSON.stringify(value) })
    app.say('MAIN->OVERLAY::focus-change', { game: false, overlay: true, usingHotkey: false })
    const win = page.locator('[data-wm-type="settings"]')
    await expect(win.locator('[data-page-head]')).toBeVisible(SAVED)
    const go = async (name: string) => {
      await win.locator('nav').getByText(name, { exact: true }).click()
      await expect(win.locator('[data-page-head]')).toContainText(name)
    }
    const reads = async (what: (v: Json) => unknown) => {
      app.say('MAIN->CLIENT::config-flush', null)
      return what(await app.reads())
    }

    await go('Game & league')
    await win.locator('[data-league-chips]').getByRole('radio', { name: 'Standard', exact: true }).click()
    await expect.poll(async () => await reads(v => v[g].league), SAVED).toBe('Standard')
    // A new league, and the button that loads the list again.
    list[g].push('A New One')
    await win.getByTitle('Load the league list again').click()
    await expect.poll(async () => await reads(v => v[g].listed), SAVED).toContain('A New One')
    await win.locator('[data-league-private]').click()
    await win.locator('[data-league-private-field]').fill('My League (PL12345)')
    await win.locator('[data-league-private-field]').press('Enter')
    await expect.poll(async () => await reads(v => v[g].league), SAVED).toBe('My League (PL12345)')

    await win.locator('[data-setting="Prices in"]').getByRole('button', { name: 'Divines' }).click()
    await expect.poll(async () => await reads(v => v[g].unit), SAVED).toBe('div')
    expect(await reads(v => v[other[g]].unit)).not.toBe('div')

    await go('Hotkeys')
    const wheel = await reads(v => v.value.stashScroll)
    await win.locator('[data-setting="Scroll stash tabs with Ctrl + mouse wheel"], :text("Scroll stash tabs with Ctrl + mouse wheel")').first().locator('xpath=ancestor-or-self::*[.//input[@type="checkbox"] or .//*[@role="switch"]][1]').locator('input[type="checkbox"], [role="switch"]').first().click()
    await expect.poll(async () => await reads(v => v.value.stashScroll), SAVED).toBe(!wheel)

    // How the native windows look: the page keeps it, and tells it at once.
    const look = async () => (await app.reads()).look
    const slide = async (id: string, to: number) => {
      await win.locator(id).evaluate((el: Json, v) => { el.value = String(v); el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })) }, to)
    }
    await expect.poll(look, SAVED).toMatchObject({ ui: 100, text: 100, panel: null, opacity: 100, compact: false, colors: false, check: 1 })
    await go('Look & icon row')
    await slide('#woke-panel-opacity', 70)
    await win.getByRole('button', { name: 'Compact', exact: true }).click()
    await win.locator('#woke-size-fine-tune').click()
    await slide('#woke-text-scale', 120)
    await slide('#woke-ui-size', 110)
    await expect.poll(look, SAVED).toMatchObject({ ui: 110, text: 120, opacity: 70, compact: true })
    await slide('#woke-window-size', 20)
    await expect.poll(async () => await reads(v => v.value.fontSize), SAVED).toBe(20)
    expect((await look()).check).toBeCloseTo(1.1 * 20 / 16, 3)

    // The other game's league is its own.
    expect(await reads(v => v[other[g]].league)).not.toBe('My League (PL12345)')

    const perf = await page.evaluate(async () => await new Promise<Json>(resolve => {
      const hear = (e: Event) => {
        const v = JSON.parse((e as MessageEvent).data)
        if (v.name === 'MAIN->CLIENT::woke-response' && v.payload.id === 'perf-test') resolve(v.payload.data)
      }
      ;(window as Json).chrome.webview.addEventListener('message', hear)
      ;(window as Json).chrome.webview.postMessage(JSON.stringify({ name: 'CLIENT->MAIN::woke-request', payload: { id: 'perf-test', op: 'perf-stats', args: {} } }))
    }))
    expect(perf.marks.map((m: Json) => m.name)).toContain('overlay window created')

    const last = await app.reads()
    await app.quit()
    const next = start(g, list)
    await next.open(await context.newPage())
    const now = await next.reads()
    expect(now[g].league).toBe('My League (PL12345)')
    expect(now[g].keys).toEqual(last[g].keys)
    expect(now.value.stashScroll).toBe(!wheel)
    await expect.poll(async () => (await next.reads()).look, SAVED).toMatchObject({ ui: 110, text: 120, opacity: 70, compact: true })
    expect(errors).toEqual([])
  })
}
