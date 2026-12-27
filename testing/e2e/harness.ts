// Test fixtures for the fake game.
//
//   test('...', async ({ overlay, fakeApp }) => {
//     await overlay.boot({ widgets: [{ wmType: 'woke-run-timer', wmWants: 'show' }] })
//     await overlay.replayLog('client-logs/campaign-act1.txt')
//     await expect(overlay.page.getByText('Act 2')).toBeVisible()
//   })
//
// `fakeApp` is the app's main process running on the fake game
// (fake-host/app.ts): hotkeys, Client.txt, screenshots, saved settings.
// `overlay` is the overlay page in Chromium, booted with a given config.
import { ALL_NEWS as NEWS } from './news-all'
import { test as base, expect } from '@playwright/test'
import type { CDPSession, Locator, Page, TestInfo } from '@playwright/test'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { createRequire } from 'module'
import { fileURLToPath } from 'url'
import { installTipAudit, itemNames } from './tip-audit'
import type { TipGap } from './tip-audit'
import { installLayoutAudit, GATED_RULES, gateKey, normalizeGateKey } from './layout-audit'
import type { LayoutIssue } from './layout-audit'
import { liveNinjaPoe2, saveSiteSnap, siteDir, siteWorld } from './site-snap'
import { OWN_PRICES, dressRoutes, dressState, SITE_ITEMS } from './site-dress'
import type { DressState } from './site-dress'
import crypto from 'crypto'

const here = path.dirname(fileURLToPath(import.meta.url))
export const FIXTURES = path.resolve(here, '../fixtures')
// The app's OCR files (tesseract): `npm run get:ocr`.
export const OCR_DIR = process.env.WOKE_OCR_DIR ?? path.resolve(here, '../.cache/cv-ocr')
// The native side reads with its own, which needs none of today's files.
export const haveOcr = !!process.env.WOKE_NATIVE_HOST || fs.existsSync(path.join(OCR_DIR, 'tesseract-core-simd.js'))
const require = createRequire(import.meta.url)

// Typed loosely: the bundle is built from TypeScript sources at test time.
type FakeAppModule = typeof import('../fake-host/app')
export type FakeApp = Awaited<ReturnType<FakeAppModule['startFakeApp']>>

function loadFakeApp (): FakeAppModule {
  const bundle = path.resolve(here, '../fake-host/dist/fake-app.cjs')
  if (!fs.existsSync(bundle) || !fs.existsSync(path.resolve(here, '../fake-host/dist/index.html'))) {
    throw new Error('Fake app not built: run `npx vite build` in renderer/, then `npm run build:host` in testing/.')
  }
  return require(bundle) as FakeAppModule
}

export function fixtureText (rel: string): string {
  return fs.readFileSync(path.join(FIXTURES, rel), 'utf8').replace(/\r\n/g, '\n')
}

// Client.txt fixture lines, without comments (# ...) and blank lines.
export function logFixture (rel: string): string[] {
  return fixtureText(rel).split('\n').filter(l => l.trim() && !l.startsWith('#'))
}

export interface WidgetSeed {
  wmType: string
  wmWants?: 'show' | 'hide'
  wmFlags?: string[]
  [key: string]: unknown
}

export interface BootOptions {
  // Widgets to place, like adding them from the widget menu. Each one
  // initializes its own defaults on first mount, unless `wmFlags` says
  // otherwise. Extra keys are merged into the widget's config.
  widgets?: WidgetSeed[]
  // Modules switched off (Settings → Modules). Default: all on.
  off?: string[]
  // Show the first-run module setup (default: already done).
  firstRun?: boolean
  // Leave What's new unseen (tab-bar/news.ts), as after an update. Off by
  // default, so the dock and rail look as they do once it's been read.
  whatsNew?: boolean | string[]
  // Any other changes to the saved config.
  patch?: (config: any) => void // eslint-disable-line @typescript-eslint/no-explicit-any
  // Start with the overlay active (Shift+Space) instead of the game focused.
  overlayActive?: boolean
  // Title hovers in the app's card (title-tip.ts). Off by default: it takes a
  // hovered element's title off while the card shows, so getByTitle would miss
  // whatever the mouse rests on. title-tip.spec.ts turns it on.
  titleTips?: boolean
  // Client.txt lines written before the app starts (a fixture path or lines),
  // as when you played before opening the toolkit.
  logBefore?: string | string[]
  // Leave the game mouse and hovered item where they are, for a test about a
  // page that loads under a mouse that doesn't move. Otherwise every boot
  // starts with the mouse in the middle, over nothing.
  keepMouse?: boolean
  // Show the one-off tips (shared/hints.ts). Off by default, so they don't
  // turn up in other tests' screens.
  tips?: boolean
  // The game the app runs for (default PoE 1).
  game?: 'poe1' | 'poe2'
}

let defaultConfigJson: string | null = null

// Page errors that are expected and harmless. Keep this list short and
// explain each entry.
const IGNORED_ERRORS = [
  // APT restarts its poe.ninja download when the league list arrives or a
  // price check asks for fresh prices; the aborted download surfaces as an
  // unhandled rejection.
  /^The user aborted a request\./,
  /^signal is aborted without reason/
]

/** A mod's row in the price check, picked: an unpicked one is a plain tooltip line, with no number boxes. */
export async function pickedMod (panel: Locator, text: string | RegExp): Promise<Locator> {
  const row = panel.locator('[data-stat-row]').filter({ hasText: text }).first()
  await expect(row).toBeVisible({ timeout: 20_000 })
  if (await row.evaluate(el => el.classList.contains('w-poe-line'))) await row.locator('.w-poe-line-text').click()
  await expect(row).toHaveClass(/w-poe-row/)
  return row
}

export class Overlay {
  readonly errors: string[] = []
  // The config the overlay was booted with.
  config: any = null // eslint-disable-line @typescript-eslint/no-explicit-any
  // The website's shots set this: the price check keeps the app's default keys.
  appDefaults = !!process.env.WOKE_APP_DEFAULTS
  // poe.ninja downloads in flight. A Set, not a count: a download a navigation cuts off
  // can end with no requestfailed, and would hold every later price check for 15 s.
  private ninjaInFlight = new Set<unknown>()
  private ninjaDoneAt = 0
  // No price check yet since this boot (see copyItem).
  private firstCheck = true
  private slowCpu?: CDPSession

  // The website's pictures only: the item checked last, and what was searched (site-dress.ts).
  private readonly siteItem: DressState

  constructor (readonly page: Page, readonly app: FakeApp, private testInfo: TestInfo) {
    this.siteItem = dressState(OWN_PRICES.test(`${path.basename(testInfo.file)} ${testInfo.title}`))
    if (siteDir) dressRoutes(page, this.siteItem, liveNinjaPoe2)
    page.on('pageerror', (e) => {
      if (IGNORED_ERRORS.some(re => re.test(e.message))) return
      this.errors.push(`${e.message}\n${e.stack ?? ''}`)
    })
    page.on('console', (m) => { if (m.type() === 'error' && !/Failed to load resource/.test(m.text())) this.errors.push(m.text()) })
    // poe.ninja downloads in flight (see copyItem).
    const isNinja = (url: string) => url.includes('/proxy/poe.ninja/') && /\/dense\/overviews|\/poe2\/.+\/overview/.test(url)
    page.on('request', (r) => { if (isNinja(r.url())) this.ninjaInFlight.add(r) })
    const done = (r: { url: () => string }) => {
      if (!isNinja(r.url())) return
      this.ninjaInFlight.delete(r)
      this.ninjaDoneAt = Date.now()
    }
    page.on('requestfinished', done)
    page.on('requestfailed', done)
    // Every item named on screen has the item tooltip (tip-audit.ts).
    this.auditReady = page.addInitScript(installTipAudit, itemNames())
    // WOKE_LAYOUT_AUDIT=<folder> records layout faults (layout-audit.ts).
    // WOKE_LAYOUT_GATE fails a test on a new layout fault (layout-baseline.json).
    const layoutDir = process.env.WOKE_LAYOUT_AUDIT
    if (layoutDir || process.env.WOKE_LAYOUT_GATE) {
      this.auditReady = Promise.all([
        this.auditReady,
        page.addInitScript(installLayoutAudit, { marks: !!layoutDir }),
        page.exposeBinding('__wokeLayoutIssue', async (_src, issue: LayoutIssue) => {
          const widget = this.config?.widgets.find((w: { wmId: number }) => `widget-${w.wmId}` === issue.widget)?.wmType ?? issue.widget
          // Only a booted page's: the default-config capture isn't any test's screen.
          if (this.config && GATED_RULES.includes(issue.rule)) this.layoutFaults.push({ key: gateKey(issue.rule, widget, issue.where), text: issue.text, detail: issue.detail })
          if (layoutDir) await this.saveLayoutIssue(layoutDir, issue)
        })
      ])
    }
  }

  private async saveLayoutIssue (dir: string, issue: LayoutIssue) {
    const widget = this.config?.widgets.find((w: { wmId: number }) => `widget-${w.wmId}` === issue.widget)?.wmType ?? issue.widget
    const key = crypto.createHash('sha1').update(`${issue.rule}|${widget}|${issue.where}|${issue.text}`).digest('hex').slice(0, 12)
    const vp = this.page.viewportSize()
    const shots = path.join(dir, 'shots')
    fs.mkdirSync(shots, { recursive: true })
    const shot = path.join(shots, `${key}.png`)
    if (!fs.existsSync(shot)) {
      const f = issue.frame ?? issue.rect
      const pad = 24
      const x = Math.max(0, Math.min(f.x, issue.rect.x) - pad)
      const y = Math.max(0, Math.min(f.y, issue.rect.y) - pad)
      const right = Math.min(vp?.width ?? 1920, Math.max(f.x + f.w, issue.rect.x + issue.rect.w) + pad)
      const bottom = Math.min(vp?.height ?? 1080, Math.max(f.y + f.h, issue.rect.y + issue.rect.h) + pad)
      if (right - x > 4 && bottom - y > 4) {
        await this.page.screenshot({ path: shot, clip: { x, y, width: right - x, height: bottom - y }, animations: 'disabled' }).catch(() => {})
      }
    }
    fs.appendFileSync(path.join(dir, 'issues.jsonl'), JSON.stringify({
      ...issue, widget, key, viewport: vp ? `${vp.width}x${vp.height}` : null,
      textScale: process.env.WOKE_TEXT_SCALE ?? '100', test: this.testInfo.titlePath.join(' › ')
    }) + '\n')
  }

  // Items shown without the item tooltip on hover, since the page last loaded
  // (tip-audit.ts). The harness fails a test that leaves any.
  async tipGaps (): Promise<TipGap[]> {
    if (this.page.isClosed() || this.page.url() === 'about:blank') return this.pastGaps
    const now = await this.page.evaluate(() => {
      const w = window as unknown as { __wokeTipGaps?: TipGap[], __wokeTipAudit?: () => void }
      w.__wokeTipAudit?.()
      return w.__wokeTipGaps ?? []
    }).catch(() => [] as TipGap[])
    const type = (id: string | null) => this.config?.widgets.find((w: { wmId: number }) => `widget-${w.wmId}` === id)?.wmType ?? id
    return [...this.pastGaps, ...now.map(g => ({ ...g, widget: type(g.widget) }))]
  }

  private auditReady: Promise<unknown>

  // Lets the layout audit finish a second look still due and send its faults.
  async settleLayout () {
    if (this.page.isClosed() || this.page.url() === 'about:blank') return
    await this.page.evaluate(() => (window as unknown as { __wokeLayoutSettle?: () => Promise<void> }).__wokeLayoutSettle?.()).catch(() => {})
  }
  // Gated layout faults seen in this test (layout-audit.ts).
  readonly layoutFaults: Array<{ key: string, text: string, detail: string }> = []

  // Gaps from pages a test has since left (a second boot reloads the page).
  private pastGaps: TipGap[] = []

  // The config APT writes on first start (defaults + upgrades), captured once.
  private async defaultConfig (): Promise<any> { // eslint-disable-line @typescript-eslint/no-explicit-any
    if (!defaultConfigJson) {
      fs.rmSync(this.app.configPath(), { force: true })
      this.app.clearReceived()
      this.ninjaInFlight.clear()
      await this.page.goto(this.app.url)
      await this.app.waitForReceived('CLIENT->MAIN::update-host-config', undefined, 20_000)
    // A line written before the watcher is following the file counts as old and
    // is never seen. The extra moment is for watchFile's first look at the file.
    await this.app.logWatcherReady
    await this.page.waitForTimeout(150)
      // The overlay saves its settings when it loses focus.
      await this.page.evaluate(() => window.dispatchEvent(new Event('blur')))
      const saved = await this.app.waitForReceived('CLIENT->MAIN::save-config')
      defaultConfigJson = saved.contents as string
    }
    return JSON.parse(defaultConfigJson)
  }

  // Starts the overlay with this setup: writes config.json, loads the page
  // and waits until it has connected and sent its hotkeys to the app.
  async boot (opts: BootOptions = {}) {
    await this.auditReady
    // WOKE_TEST_CPU=6 runs the page six times slower, to look for tests that
    // only fail on a busy machine.
    const slow = Number(process.env.WOKE_TEST_CPU)
    if (slow > 1) {
      this.slowCpu ??= await this.page.context().newCDPSession(this.page)
      await this.slowCpu.send('Emulation.setCPUThrottlingRate', { rate: slow })
    }
    // WOKE_UI_ART=poe1|poe2 runs a test in that UI style, to look over each.
    const art = process.env.WOKE_UI_ART
    if (art) await this.page.addInitScript(a => { try { localStorage.setItem('woke.uiArt', a); localStorage.setItem('woke.uiArt.poe2', a) } catch {} }, art)
    // WOKE_TEXT_SCALE=125 runs a test with Settings > Text size at 125%.
    const textScale = process.env.WOKE_TEXT_SCALE
    if (textScale) await this.page.addInitScript(v => { try { localStorage.setItem('woke.textScale', v) } catch {} }, textScale)
    if (!opts.titleTips) await this.page.addInitScript(() => { (window as unknown as { __wokeNativeTitles?: boolean }).__wokeNativeTitles = true })
    const config = await this.defaultConfig()
    config.leagueId = 'Testleague'
    config.woke = { ...(config.woke ?? {}), setupDone: !opts.firstRun, off: opts.off ?? [] }
    if (!opts.tips) config.woke.hints = { off: true }
    // A test's loot filter keeps the presets it was given: the one-time
    // "Loot tab on for everyone" fix-up (Config.ts) is for real configs.
    config.woke.lootOnByDefault = true
    // whatsNew: every line unseen, or just the ids listed.
    if (opts.whatsNew !== true) config.woke.seenNews = NEWS.map(n => n.id).filter(id => !(Array.isArray(opts.whatsNew) && opts.whatsNew.includes(id)))
    let nextId = Math.max(0, ...config.widgets.map((w: { wmId: number }) => w.wmId)) + 1
    const seeded: number[] = []
    for (const seed of opts.widgets ?? []) {
      const { wmType, wmWants, wmFlags, ...rest } = seed
      // A widget of a module switched off never mounts (module ids are mostly the type's name).
      if (!opts.off?.includes(wmType.replace(/^woke-/, ''))) seeded.push(nextId)
      config.widgets.push({
        wmId: nextId++,
        wmType,
        wmTitle: '',
        wmWants: wmWants ?? 'hide',
        wmZorder: null,
        wmFlags: wmFlags ?? ['uninitialized'],
        ...rest,
        // A given list stays as given: the ready-made Levelling folder has its own spec (smarter-search).
        ...wmType === 'woke-trade-searches' && 'entries' in rest && !('levelling' in rest) ? { levelling: true, poe2: { entries: [], levelling: true, ...(rest as { poe2?: object }).poe2 } } : {}
      })
    }
    const priceCheck = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
    // Both price check keys: Ctrl + D closes on a mouse move here, Ctrl + Alt + D stays.
    // The app's default is Ctrl + D for the one that stays (new-defaults.spec.ts).
    if (priceCheck && !this.appDefaults) Object.assign(priceCheck, { hotkey: 'D', hotkeyHold: 'Ctrl', hotkeyLocked: 'Ctrl + Alt + D' })
    opts.patch?.(config)
    // The website's pictures: real PoE 2 prices, a search window that fits a card.
    await siteWorld(this.page, opts.game ?? 'poe1', config, this.siteItem)
    // Leave the page that's open (the default config capture, or an earlier
    // boot) first: it can still save its own settings on the way out, which
    // would land over the config written here.
    if (this.page.url() !== 'about:blank') {
      // Only a booted page's: the default-config capture isn't any test's screen.
      this.pastGaps = this.config ? await this.tipGaps() : []
      if (this.config) await this.settleLayout()
      this.ninjaInFlight.clear()
      await this.page.goto('about:blank')
      await this.app.settled(300, 5000)
    }
    await this.app.writeConfig(config)
    this.app.setGame(opts.game ?? 'poe1')
    this.app.newClientLog(typeof opts.logBefore === 'string' ? logFixture(opts.logBefore) : opts.logBefore ?? [])
    this.app.clearReceived()
    this.app.dockTold = null
    this.app.game.resetInputLog()
    this.firstCheck = true
    this.ninjaDoneAt = 0
    // The fake app lives for the whole worker, so the mouse is wherever the
    // last test left it, over whatever item it hovered. A dock icon that
    // appears under it opens its card, which then covers what this test clicks
    // (the stack sizes flake), and Ctrl + D finds the old item (the "no item
    // under the mouse" flake). Every test starts as the first one does: the
    // mouse in the middle, over nothing.
    if (!opts.keepMouse) {
      this.app.hoverItem(null)
      this.app.moveMouse(960, 540)
    }
    this.app.focusGame(true)
    // Set before the page loads, so a fault seen while it boots names its widget type.
    this.config = config
    this.ninjaInFlight.clear()
    await this.page.goto(this.app.url)
    await this.app.waitForReceived('CLIENT->MAIN::update-host-config', undefined, 20_000)
    // A line written before the watcher is following the file counts as old and
    // is never seen. The extra moment is for watchFile's first look at the file.
    await this.app.logWatcherReady
    await this.page.waitForTimeout(150)
    // Hotkeys register once the game window is attached and focused.
    await expect.poll(() => this.app.registeredHotkeys().length).toBeGreaterThan(0)
    // A placed widget's hotkeys register from the saved config, before its lazy
    // chunk has loaded and it listens; a key pressed in between is lost (the
    // loot filter editor flake, under CI load). Its element appears once it
    // has mounted. Bounded: a widget that renders nothing never shows one.
    // All at once, so two of the other game's widgets don't wait twice.
    await Promise.all([...seeded].map(id =>
      this.page.locator(`#widget-${id}`).waitFor({ state: 'attached', timeout: 15_000 }).catch(() => {})))
    if (opts.overlayActive) await this.pressHotkey(config.overlayKey)
    return config
  }

  // A placed widget's element, by type (the first one of that type).
  widget (wmType: string) {
    const w = this.config?.widgets.find((w: { wmType: string }) => w.wmType === wmType)
    if (!w) throw new Error(`No ${wmType} widget in the booted config`)
    return this.page.locator(`#widget-${w.wmId}`)
  }

  // A module's icon in the dock (the row of icons shown while you play).
  dockIcon (moduleId: string) {
    return this.page.locator(`[data-dock="${moduleId}"]`)
  }

  // Icons in the page's row that its last word to the native app doesn't show.
  async untoldIcons (): Promise<string[]> {
    const row = await this.page.evaluate(() => [...document.querySelectorAll<HTMLElement>('[data-dock]')].filter(e => e.offsetWidth > 0).map(e => e.dataset.dock!))
    const told = new Set(this.app.dockTold?.icons.filter(i => i.show).map(i => i.id))
    return row.filter(id => !told.has(id))
  }

  // A tool's message lines in the shelf beside the icon row (newest first).
  shelfLines (moduleId: string) {
    return this.page.locator(`[data-shelf-line][data-shelf-from="${moduleId}"]`)
  }

  // A What's new line in the dock card, by a bit of its text. Lines fold
  // under their tool's heading: its heading is opened first if need be.
  async whatsNewLine (text: string) {
    const card = this.dockIcon('whats-new')
    const line = card.locator('[data-whats-new-line]').filter({ hasText: text })
    await expect(card.locator('[data-whats-new-group]').first()).toBeVisible()
    const inGroup = this.page.locator('[data-whats-new-line]').filter({ hasText: text })
    const group = card.locator('[data-whats-new-group]').filter({ has: inGroup }).first()
    const head = group.locator('[data-whats-new-group-head]')
    if (await head.count() && await group.getAttribute('data-open') === null) await head.click()
    await expect(line.first()).toBeVisible()
    return line
  }

  // Rests the mouse on a dock icon until its card opens (main's hover
  // tracker sees the mouse; the overlay doesn't get mouse events in game).
  async hoverDockIcon (moduleId: string) {
    const box = await this.dockIcon(moduleId).boundingBox()
    if (!box) throw new Error(`Dock icon ${moduleId} is not on screen`)
    await this.moveMouse(Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2))
  }

  // A widget's saved config, as the app last wrote it to config.json.
  savedWidget (wmType: string): any { // eslint-disable-line @typescript-eslint/no-explicit-any
    return this.app.readConfig()?.widgets.find((w: { wmType: string }) => w.wmType === wmType)
  }

  // Appends lines to the game's Client.txt (see fixtures/client-logs) and
  // waits for the app's log watcher to pick them up.
  async log (lines: string[]) {
    // The watcher opens the file a moment after the config arrives, later under
    // load. Bounded: with no module reading the log, it never opens.
    for (let waited = 0; waited < 5000 && !this.app.logFollowed; waited += 50) await this.page.waitForTimeout(50)
    this.app.appendClientLog(lines)
    await this.page.waitForTimeout(700)
  }

  async replayLog (fixture: string) {
    await this.log(logFixture(fixture))
  }

  // Hover an item in game and press a hotkey, e.g. price check (Ctrl + D).
  async copyItem (fixture: string, hotkey = 'Ctrl + D') {
    const text = fixture.includes('\n') ? fixture : fixtureText((siteDir && SITE_ITEMS[fixture]) || fixture)
    this.app.hoverItem(text)
    this.siteItem.item = text
    // The price check picks the instant card or the window when the key is
    // pressed, from the poe.ninja prices it has then. Pressed while the boot's
    // download is still running, it opens the window (the instant card flakes
    // under load): wait for that download, and a moment to read it.
    // Only the first check: a later one may itself have started a download,
    // and waiting for it would spoil "the key again on the same item".
    if (this.firstCheck && /\bD$/.test(hotkey)) {
      this.firstCheck = false
      // On a slow page it may not even have started. Bounded: some specs' boots
      // never ask poe.ninja.
      for (let waited = 0; waited < 3000 && !this.ninjaDoneAt && !this.ninjaInFlight.size; waited += 50) await this.page.waitForTimeout(50)
      for (let waited = 0; waited < 15_000 && this.ninjaInFlight.size > 0; waited += 50) await this.page.waitForTimeout(50)
      const sinceDone = Date.now() - this.ninjaDoneAt
      if (sinceDone < 300) await this.page.waitForTimeout(300 - sinceDone)
      // And until the page has a moment free, so a slow one has read it.
      await this.page.evaluate(() => new Promise<void>(resolve => { requestIdleCallback(() => resolve(), { timeout: 3000 }) }))
    }
    await this.pressHotkey(hotkey)
  }

  // Waits for the hotkey to be registered first: a widget placed at boot
  // sets its default hotkeys on mount, and main registers them a moment later.
  async pressHotkey (shortcut: string) {
    for (let waited = 0; ; waited += 100) {
      try {
        this.app.pressHotkey(shortcut)
        break
      } catch (err) {
        if (waited >= 5000) throw err
        await this.page.waitForTimeout(100)
      }
    }
    await this.page.waitForTimeout(100)
  }

  // Shows a screenshot as the game's screen; also used as the page
  // background, so test screenshots look like the overlay over the game.
  async showScreen (fixture: string) {
    this.app.showScreen(path.join(FIXTURES, fixture))
    await this.page.evaluate((url) => {
      document.documentElement.style.background = `#000 url(${url}) 0 0 / 100% 100% no-repeat`
    }, `/__fake/screen.png?${Date.now()}`)
  }

  // Until the price check has readied itself after launch: its hidden samples
  // have drawn (price-check/warm-check.ts) and are taken down again.
  async priceCheckReady () {
    await this.page.locator('[data-wm-type="price-check"][data-price-ready]').waitFor({ state: 'attached', timeout: 20_000 })
  }

  // Search (Ctrl + Space) has what lands after it first opens: poe.ninja's
  // prices in PoE 1 (up to a second after a boot, priced rows go on top), its
  // own answers in PoE 2. A row hovered before then slides away or is replaced
  // under the mouse, and its tooltip closes or becomes the next row's.
  async searchReady (game: 'poe1' | 'poe2') {
    if (game === 'poe2') {
      // Every answer's chunk is in: plain item rows turn into cards then. (No wait for prices: without routePoe2 there are none.)
      await this.page.locator('[data-poe2-answers]').waitFor({ state: 'attached', timeout: 15_000 })
    } else await this.searchPrices()
  }

  // Search's list has the prices: 'none' comes first, once they're downloaded.
  async searchPrices () {
    await expect(this.page.locator('[data-price-state]')).toHaveAttribute('data-price-state', /^(fresh|aging|stale)$/, { timeout: 15_000 })
  }

  // Waits for the short UI motions (rows falling in, a tab page sliding) to
  // end, before a test measures where something is. Endless ones don't count.
  async motionDone () {
    await this.page.waitForFunction(() => document.getAnimations().every(a => {
      const t = a.effect?.getComputedTiming()
      return a.playState !== 'running' || t?.iterations === Infinity
    }), null, { polling: 'raf', timeout: 5000 })
  }

  // Full-window screenshot, attached to the test report.
  async snap (name: string) {
    // WOKE_SITE_SHOTS=some/folder: the website's pictures (site-snap.ts).
    if (siteDir) {
      // Its prices first: many specs don't wait for them.
      for (let waited = 0; waited < 25_000 && (this.ninjaInFlight.size > 0 || Date.now() - this.ninjaDoneAt < 1500); waited += 100) await this.page.waitForTimeout(100)
      await saveSiteSnap(this.page, path.basename(this.testInfo.file, '.spec.ts'), name)
    }
    const body = await this.page.screenshot()
    await this.testInfo.attach(name, { body, contentType: 'image/png' })
    // WOKE_SNAP_DIR=some/folder keeps every snapshot as a file, to look over.
    const dir = process.env.WOKE_SNAP_DIR
    if (dir) {
      fs.mkdirSync(dir, { recursive: true })
      const slug = (s: string) => s.replace(/[^\w-]+/g, '-').replace(/^-|-$/g, '').slice(0, 60)
      fs.writeFileSync(path.join(dir, `${slug(this.testInfo.title)}--${slug(name)}.png`), body)
    }
    return body
  }

  // Moves the mouse in game (the overlay doesn't get mouse events while the
  // game has focus; the app's global mouse hook does).
  async moveMouse (x: number, y: number) {
    this.app.moveMouse(x, y)
    await this.page.waitForTimeout(50)
  }

  async dragMouse (x: number, y: number) {
    this.app.dragMouse(x, y)
    await this.page.waitForTimeout(50)
  }

  // Clicks a dock icon in game, then leaves it straight away, so only the
  // click can have opened its card (the hover delay gets cancelled).
  // A real click: the mouse rests on the icon first, so the overlay takes it.
  async restAndClickDockIcon (moduleId: string) {
    const box = await this.dockIcon(moduleId).boundingBox()
    if (!box) throw new Error(`Dock icon ${moduleId} is not on screen`)
    const [x, y] = [Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2)]
    await this.moveMouse(x, y)
    this.app.pressMouse(x, y)
    this.app.releaseMouse()
    await this.moveMouse(300, 500)
  }

  async clickDockIconAndLeave (moduleId: string) {
    const box = await this.dockIcon(moduleId).boundingBox()
    if (!box) throw new Error(`Dock icon ${moduleId} is not on screen`)
    this.app.pressMouse(Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2))
    this.app.moveMouse(300, 500)
  }
}

let baseline: Set<string> | undefined
function layoutBaseline () {
  baseline ??= new Set((JSON.parse(fs.readFileSync(path.join(here, 'layout-baseline.json'), 'utf-8')) as string[]).map(normalizeGateKey))
  return baseline
}

// A temp folder for a test or a spec file, removed when its worker ends.
const madeDirs: string[] = []
// A boot patch that opens a window every config already has (a seed would place a second one).
export const openWindow = (wmType: string) => (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.widgets.find((w: { wmType: string }) => w.wmType === wmType).wmWants = 'show'
}

export function tempDir (prefix: string): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix))
  madeDirs.push(dir)
  return dir
}

export const test = base.extend<{ overlay: Overlay }, { fakeApp: FakeApp, ownApp: boolean | string }>({
  // `test.use({ ownApp: true })`: the file's tests get a worker (so a fake
  // app) of their own, for a spec that leaves main-side state behind (a
  // stash sync's cooldown, its left-out categories) other specs start without.
  // A name instead of true: not even other ownApp specs share it.
  ownApp: [false, { scope: 'worker', option: true }],
  fakeApp: [async ({ ownApp: _ownApp }, use, workerInfo) => {
    const userData = fs.mkdtempSync(path.join(os.tmpdir(), `woke-e2e-${workerInfo.workerIndex}-`))
    if (fs.existsSync(OCR_DIR)) {
      fs.cpSync(OCR_DIR, path.join(userData, 'apt-data', 'cv-ocr'), { recursive: true })
    }
    const app = await loadFakeApp().startFakeApp({ userData, httpFixtures: path.join(FIXTURES, 'http') })
    await use(app)
    // The worker is done: its app's folder (with its OCR copy) and the folders
    // its tests made with tempDir go, or a test box's temp space fills up.
    for (const dir of [userData, ...madeDirs.splice(0)]) {
      try { fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 }) } catch {}
    }
  }, { scope: 'worker' }],

  // The app lets its own windows in before they load the page (main.ts).
  context: async ({ context, fakeApp }, use) => {
    await context.addCookies([fakeApp.pageCookie])
    await use(context)
  },

  overlay: async ({ page, fakeApp }, use, testInfo) => {
    await page.route('**/__fake/screen.png*', async (route) => {
      const file = fakeApp.game.screenFile
      if (!file) return await route.fulfill({ status: 404 })
      await route.fulfill({ path: file, contentType: 'image/png' })
    })
    // Without a connection (WOKE_OFFLINE=1) every item picture is the app's icon.
    if (process.env.WOKE_OFFLINE) {
      await page.route('https://web.poecdn.com/**', async (route) => { await route.fulfill({ path: path.join(FIXTURES, '../../renderer/public/icon.png'), contentType: 'image/png' }) })
    }
    // The fake app lives for the whole worker: poe.ninja prices an earlier test
    // routed would be this one's until its own are in (the essence outlines
    // flake). Here, not in boot(): a test may write its own prices before it.
    await fakeApp.clearMarket()
    const overlay = new Overlay(page, fakeApp, testInfo)
    await use(overlay)
    const unmocked = fakeApp.unmockedRequests()
    if (unmocked.length) {
      await testInfo.attach('unmocked requests', { body: unmocked.map(r => `${r.method} ${r.url}`).join('\n'), contentType: 'text/plain' })
    }
    fakeApp.requests.length = 0
    expect(overlay.errors, 'errors in the overlay page').toEqual([])
    // On the native parts: the app draws the icons, from what the page tells it.
    // Every one in the page's own row has to be told as shown.
    if (process.env.WOKE_NATIVE_HOST && overlay.config && !page.isClosed()) {
      await expect.poll(async () => await overlay.untoldIcons(), { message: 'dock icons the native app was not told of', timeout: 5000 }).toEqual([])
    }
    // An item named on screen shows the item tooltip on hover. Put
    // v-item-tip (or WItemRow) on its row; see tip-audit.ts for the rare
    // name that rightly has none.
    const gaps = (await overlay.tipGaps()).map(g => `${g.name} — in ${g.widget ?? 'the page'}: ${g.where}`)
    expect(gaps, 'items shown without the item tooltip (testing/e2e/tip-audit.ts)').toEqual([])
    // Layout gate: no new text cut off, box out of its window, sideways
    // scrollbar, wrapped button row or text under 11px (layout-audit.ts).
    const gate = process.env.WOKE_LAYOUT_GATE
    if (gate) {
      await overlay.settleLayout()
      const known = layoutBaseline()
      const fresh = [...new Map(overlay.layoutFaults.filter(f => !known.has(f.key)).map(f => [f.key, f])).values()]
      if (gate === 'write') {
        for (const f of fresh) fs.appendFileSync(path.join(here, 'layout-baseline.new'), f.key + '\n')
      } else {
        expect(fresh.map(f => `${f.key}  "${f.text}" (${f.detail})`),
          'new layout faults: fix them, or mark a deliberate one with data-layout-ok="<why>" (testing/e2e/layout-audit.ts)').toEqual([])
      }
    }
    // Last, after the page's checks: the next test on this worker starts signed out.
    await fakeApp.signOut()
  }
})

// Settings › All modules is open: signs in to the test's pathofexile.com from
// Net worth's row (`site.reply` answers /my-account as Tester#1234).
export async function signInStash (settings: Locator) {
  await settings.getByRole('button', { name: 'Sign in', exact: true }).click()
  await expect(settings.getByText('Signed in as Tester#1234')).toBeVisible()
}

// Presses a price check's Search without moving the mouse. The mouse coming
// onto the Search row from the filters searches at once (hover to search), so
// on a busy machine the results replaced the button mid-click and the click
// then waited 45 s for it. cluster-type.spec.ts (PoE 1) and
// poe2-price-check.spec.ts (PoE 2) click it for real, the mouse moved away first.
export const pressSearch = (scope: Locator) => pressButton(scope.getByRole('button', { name: 'Search', exact: true }))

// The same for a button already found.
export async function pressButton (button: Locator) {
  await expect(button).toBeVisible()
  await expect(button).toBeEnabled()
  await button.dispatchEvent('click')
}

export { expect }
