// UI/UX tour (probe, not a real test): walks a fresh profile through the main
// flows in PoE 1 and PoE 2 and records what the screen does frame by frame:
// the CDP screencast (every painted frame, with its time) plus an in-page probe
// that logs each window's box per animation frame, layout shifts and long tasks.
// Output: WOKE_UI_TOUR_OUT (default testing/ui-tour), one folder per flow.
//
//   WOKE_UI_TOUR=1 npx playwright test ui-tour
import fs from 'fs'
import path from 'path'
import type { CDPSession } from '@playwright/test'
import { test, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { localIcons } from './profit-showcase'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const OUT = process.env.WOKE_UI_TOUR_OUT ?? path.resolve('ui-tour')
test.skip(!process.env.WOKE_UI_TOUR, 'Set WOKE_UI_TOUR=1 to run the UI tour')
test.describe.configure({ mode: 'parallel' })
test.setTimeout(150_000)

// Real-world waits: the trade site and poe.ninja are not instant.
async function realLatency (overlay: Overlay) {
  await overlay.page.route(/\/api\/trade2?\//, async (route) => {
    await new Promise(r => setTimeout(r, 650))
    await route.fallback()
  })
}

const PROBE = () => {
  type Box = { id: string, x: number, y: number, w: number, h: number, o: number }
  const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
  let on = false
  let log: Array<{ t: number, boxes: Box[] }> = []
  let shifts: Array<{ t: number, v: number, srcs: string[] }> = []
  let longs: Array<{ t: number, d: number }> = []
  let last = ''
  const sel = '[id^="widget-"], [data-testid="instant-ninja-card"], [data-w-popup], [data-w-panel], [role="menu"], [role="tooltip"]'
  const name = (el: Element) => el.id || el.getAttribute('data-testid') || el.getAttribute('data-wm-type') || (el.getAttribute('role') ?? el.tagName.toLowerCase()) + (el.className && typeof el.className === 'string' ? '.' + el.className.split(' ')[0] : '')
  const tick = () => {
    if (!on) return
    const boxes: Box[] = []
    for (const el of Array.from(document.querySelectorAll(sel))) {
      const r = el.getBoundingClientRect()
      if (r.width < 2 || r.height < 2) continue
      const cs = getComputedStyle(el)
      if (cs.display === 'none' || cs.visibility === 'hidden') continue
      boxes.push({ id: name(el), x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height), o: Math.round(Number(cs.opacity) * 100) / 100 })
    }
    const key = JSON.stringify(boxes)
    if (key !== last) { log.push({ t: performance.now(), boxes }); last = key }
    requestAnimationFrame(tick)
  }
  try {
    new PerformanceObserver((list) => {
      if (!on) return
      for (const e of list.getEntries() as any[]) { // eslint-disable-line @typescript-eslint/no-explicit-any
        shifts.push({ t: e.startTime, v: e.value, srcs: (e.sources ?? []).map((s: any) => { const n = s.node as Element | null; return n ? (n.nodeType === 1 ? (n as Element).tagName + '.' + ((n as Element).className?.toString?.().split(' ')[0] ?? '') : '#text') : '?' }).slice(0, 4) }) // eslint-disable-line @typescript-eslint/no-explicit-any
      }
    }).observe({ type: 'layout-shift', buffered: false })
  } catch {}
  try {
    new PerformanceObserver((list) => {
      if (!on) return
      for (const e of list.getEntries()) longs.push({ t: e.startTime, d: Math.round(e.duration) })
    }).observe({ type: 'longtask', buffered: false })
  } catch {}
  w.__uiProbe = {
    start () { on = true; log = []; shifts = []; longs = []; last = ''; const t0 = performance.now(); requestAnimationFrame(tick); return { t0, wall: Date.now() } },
    stop () { on = false; return { log, shifts, longs } }
  }
}

class Rec {
  private cdp!: CDPSession
  private frames: Array<{ t: number, data: Buffer }> = []
  private marks: Array<{ label: string, t: number }> = []
  private wall0 = 0
  private perf0 = 0
  readonly dir: string
  notes: string[] = []
  constructor (private overlay: Overlay, readonly name: string, private frames_ = true) {
    this.dir = path.join(OUT, name)
    fs.mkdirSync(this.dir, { recursive: true })
  }

  async start () {
    const page = this.overlay.page
    this.cdp = await page.context().newCDPSession(page)
    this.cdp.on('Page.screencastFrame', (f) => {
      this.frames.push({ t: f.metadata.timestamp! * 1000, data: Buffer.from(f.data, 'base64') })
      this.cdp.send('Page.screencastFrameAck', { sessionId: f.sessionId }).catch(() => {})
    })
    const s = await page.evaluate(() => (window as any).__uiProbe.start()) // eslint-disable-line @typescript-eslint/no-explicit-any
    this.wall0 = s.wall
    this.perf0 = s.t0
    if (this.frames_) await this.cdp.send('Page.startScreencast', { format: 'jpeg', quality: 72, maxWidth: 1920, maxHeight: 1080, everyNthFrame: 1 })
    this.mark('start')
  }

  mark (label: string) { this.marks.push({ label, t: Date.now() - this.wall0 }) }

  async step (label: string, fn: () => Promise<unknown>) {
    this.mark(label)
    try { await fn() } catch (e) { this.notes.push(`${label}: ${(e as Error).message.split('\n')[0]}`) }
  }

  async still (label: string) {
    const png = await this.overlay.page.screenshot()
    fs.writeFileSync(path.join(this.dir, `still-${label.replace(/[^a-z0-9]+/gi, '-')}.png`), png)
  }

  async stop () {
    await this.cdp.send('Page.stopScreencast').catch(() => {})
    const probe = await this.overlay.page.evaluate(() => (window as any).__uiProbe.stop()) // eslint-disable-line @typescript-eslint/no-explicit-any
    const fdir = path.join(this.dir, 'frames')
    fs.mkdirSync(fdir, { recursive: true })
    const frames = this.frames.map((f, i) => {
      const ms = Math.round(f.t - this.wall0)
      const file = `${String(i).padStart(4, '0')}_${String(Math.max(0, ms)).padStart(6, '0')}ms.jpg`
      fs.writeFileSync(path.join(fdir, file), f.data)
      return { file, ms }
    })
    const rel = (t: number) => Math.round(t - this.perf0)
    fs.writeFileSync(path.join(this.dir, 'timeline.json'), JSON.stringify({
      marks: this.marks,
      notes: this.notes,
      frames,
      boxes: probe.log.map((l: { t: number, boxes: unknown[] }) => ({ t: rel(l.t), boxes: l.boxes })),
      shifts: probe.shifts.map((s: { t: number }) => ({ ...s, t: rel(s.t) })),
      longs: probe.longs.map((s: { t: number }) => ({ ...s, t: rel(s.t) }))
    }, null, 1))
  }
}

async function setup (overlay: Overlay) {
  overlay.appDefaults = true
  await localIcons(overlay)
  await overlay.page.addInitScript(PROBE)
}

async function backdrop (overlay: Overlay, file = 'screenshot-0010.jpg') {
  const jpg = fs.readFileSync(path.join(FIXTURES, 'screens/landing', file)).toString('base64')
  await overlay.page.evaluate((url) => {
    const root = document.documentElement
    root.style.minHeight = '100vh'
    root.style.background = `#000 url(${url}) center / cover no-repeat`
  }, `data:image/jpeg;base64,${jpg}`)
}

const wait = (overlay: Overlay, ms: number) => overlay.page.waitForTimeout(ms)

// What the page offers: rail buttons, dock icons, open windows.
async function inventory (overlay: Overlay, rec: Rec, label: string) {
  const inv = await overlay.page.evaluate(() => {
    const vis = (el: Element) => { const r = el.getBoundingClientRect(); return r.width > 1 && r.height > 1 && getComputedStyle(el).visibility !== 'hidden' }
    const btn = (el: Element) => (el.getAttribute('aria-label') || el.getAttribute('title') || (el as HTMLElement).innerText || '').trim().slice(0, 60)
    return {
      widgets: Array.from(document.querySelectorAll('[id^="widget-"]')).filter(vis).map(el => ({ id: el.id, type: el.getAttribute('data-wm-type'), text: (el as HTMLElement).innerText.slice(0, 120).replace(/\s+/g, ' ') })),
      dock: Array.from(document.querySelectorAll('[data-dock]')).filter(vis).map(el => el.getAttribute('data-dock')),
      buttons: Array.from(document.querySelectorAll('button, [role="button"], [role="tab"]')).filter(vis).map(btn).filter(Boolean).slice(0, 200)
    }
  })
  fs.writeFileSync(path.join(rec.dir, `inventory-${label}.json`), JSON.stringify(inv, null, 1))
  return inv
}

// ---------------- PoE 1 ----------------

test('p1 first run setup', async ({ overlay }) => {
  await setup(overlay)
  await overlay.boot({ firstRun: true, overlayActive: true })
  await overlay.page.goto(`${overlay.app.url}#setup`)
  await overlay.page.reload()
  const rec = new Rec(overlay, 'p1-setup')
  await rec.start()
  await wait(overlay, 1200)
  await rec.still('step1')
  for (let i = 0; i < 6; i++) {
    await rec.step(`next ${i + 1}`, async () => {
      const next = overlay.page.getByRole('button', { name: /^(Next|Start|Done|Finish|Let's go|Continue)/i }).first()
      await next.click({ timeout: 3000 })
    })
    await wait(overlay, 900)
    await rec.still(`step${i + 2}`)
  }
  await inventory(overlay, rec, 'after')
  await rec.stop()
})

for (const [name, item] of [
  ['p1-pc-rare', 'items/rare-body-armour-es.txt'],
  ['p1-pc-unique', 'items/unique-headhunter.txt'],
  ['p1-pc-currency', 'items/currency-divine.txt'],
  ['p1-pc-map', 'items/map-rare-t16-deadly.txt'],
  ['p1-pc-card', 'items/card-the-doctor.txt']
] as const) {
  test(`${name}`, async ({ overlay }) => {
    await setup(overlay)
    await realLatency(overlay)
    await overlay.boot()
    await backdrop(overlay, 'screenshot-0017.jpg')
    await wait(overlay, 1500)
    const rec = new Rec(overlay, name)
    await rec.start()
    await rec.step('hotkey', () => overlay.copyItem(item))
    await wait(overlay, 3500)
    await rec.still('open')
    await inventory(overlay, rec, 'open')
    // Live check: the key again on the same item.
    await rec.step('hotkey again', () => overlay.pressHotkey('Ctrl + D'))
    await wait(overlay, 3000)
    await rec.still('again')
    // A search button, if the rare waits for one.
    await rec.step('search', async () => {
      const b = overlay.widget('price-check').getByRole('button', { name: 'Search', exact: true })
      if (await b.isVisible()) { await b.click(); await wait(overlay, 2500) }
    })
    await rec.still('searched')
    // Mouse away closes it.
    await rec.step('mouse away', () => overlay.moveMouse(1800, 1000))
    await wait(overlay, 1200)
    await rec.still('closed')
    await rec.stop()
  })
}

test('p1 ctrl space', async ({ overlay }) => {
  await setup(overlay)
  await overlay.boot()
  await backdrop(overlay, 'screenshot-0020.jpg')
  await wait(overlay, 1500)
  const rec = new Rec(overlay, 'p1-ctrl-space')
  await rec.start()
  await rec.step('open', () => overlay.pressHotkey('Ctrl + Space'))
  await wait(overlay, 1200)
  await rec.still('empty')
  await inventory(overlay, rec, 'empty')
  await rec.step('type divine', () => overlay.page.keyboard.type('divine', { delay: 90 }))
  await wait(overlay, 1500)
  await rec.still('divine')
  await rec.step('down', async () => { await overlay.page.keyboard.press('ArrowDown'); await wait(overlay, 250); await overlay.page.keyboard.press('ArrowDown') })
  await wait(overlay, 800)
  await rec.still('down')
  await rec.step('clear + headhunter', async () => { await overlay.page.keyboard.press('Control+A'); await overlay.page.keyboard.type('headhunter', { delay: 70 }) })
  await wait(overlay, 1500)
  await rec.still('headhunter')
  await rec.step('enter', () => overlay.page.keyboard.press('Enter'))
  await wait(overlay, 1500)
  await rec.still('enter')
  await rec.step('escape', () => overlay.page.keyboard.press('Escape'))
  await wait(overlay, 1000)
  await rec.still('escaped')
  await rec.stop()
})

const TOOLS = ['Market', 'Map mods', 'Loot filter', 'Campaign', 'PoB builds', 'Trades', 'Craft', 'League mechanics', 'Session analytics', 'Regex library']

async function railTour (overlay: Overlay, prefix: string) {
  const rec = new Rec(overlay, `${prefix}-rail`, false)
  await rec.start()
  await rec.step('overlay key', () => overlay.pressHotkey('Shift + Space'))
  await wait(overlay, 1500)
  await rec.still('overlay')
  const rail = overlay.widget('menu')
  let i = 0
  for (const n of TOOLS) {
    i++
    const tag = `${String(i).padStart(2, '0')}-${n}`
    await rec.step(`menu for ${n}`, () => rail.getByRole('button', { name: 'All tools', exact: true }).first().click({ timeout: 2500 }))
    await wait(overlay, 500)
    await rec.step(`open ${n}`, () => overlay.page.locator('[role="menu"], [data-w-popup]').getByText(n, { exact: true }).first().click({ timeout: 2500 }))
    await wait(overlay, 1800)
    await rec.still(tag)
    await rec.step(`tab in ${n}`, async () => {
      const tabs = overlay.page.locator('[role="tab"]:visible')
      if (await tabs.count() > 1) { await tabs.nth(1).click({ timeout: 1500 }); await wait(overlay, 1200); await rec.still(`${tag}-tab2`); await tabs.nth(0).click({ timeout: 1500 }); await wait(overlay, 900) }
    })
    await rec.step(`fold in ${n}`, async () => {
      const fold = overlay.page.locator('[data-w-panel] [aria-expanded="false"]:visible').first()
      if (await fold.count()) { await fold.click({ timeout: 1500 }); await wait(overlay, 900); await rec.still(`${tag}-fold`) }
    })
    await rec.step(`close ${n}`, async () => {
      const close = overlay.page.locator('[data-w-panel]:visible').getByRole('button', { name: /^Close/ }).first()
      if (await close.count()) await close.click({ timeout: 1500 })
      else await overlay.page.keyboard.press('Escape')
    })
    await wait(overlay, 700)
  }
  await inventory(overlay, rec, 'end')
  await rec.step('overlay key off', () => overlay.pressHotkey('Shift + Space'))
  await wait(overlay, 1000)
  await rec.still('off')
  await rec.stop()
}

test('p1 rail tour', async ({ overlay }) => {
  await setup(overlay)
  await realLatency(overlay)
  await overlay.boot()
  await backdrop(overlay, 'screenshot-0007.jpg')
  await wait(overlay, 1500)
  await railTour(overlay, 'p1')
})

test('p1 dock hover', async ({ overlay }) => {
  await setup(overlay)
  await overlay.boot()
  await backdrop(overlay, 'screenshot-0025.jpg')
  await wait(overlay, 2000)
  const rec = new Rec(overlay, 'p1-dock')
  await rec.start()
  const inv = await inventory(overlay, rec, 'dock')
  for (const id of inv.dock.slice(0, 8)) {
    if (!id) continue
    await rec.step(`hover ${id}`, () => overlay.hoverDockIcon(id))
    await wait(overlay, 1300)
    await rec.still(`hover-${id}`)
    await rec.step(`leave ${id}`, () => overlay.moveMouse(960, 540))
    await wait(overlay, 700)
  }
  await rec.stop()
})

// ---------------- PoE 2 ----------------

for (const [name, item] of [
  ['p2-pc-rare', 'RareRingResLife'],
  ['p2-pc-unique', 'UniqueMageblood']
] as const) {
  test(`${name}`, async ({ overlay }) => {
    await setup(overlay)
    await routePoe2(overlay)
    await realLatency(overlay)
    await overlay.boot({ game: 'poe2', patch: poe2League })
    await backdrop(overlay, 'screenshot-0012.jpg')
    await wait(overlay, 1500)
    const rec = new Rec(overlay, name)
    await rec.start()
    await rec.step('hotkey', () => overlay.copyItem(poe2Item(item)))
    await wait(overlay, 3500)
    await rec.still('open')
    await inventory(overlay, rec, 'open')
    await rec.step('search', async () => {
      const b = overlay.widget('price-check').getByRole('button', { name: 'Search', exact: true })
      if (await b.isVisible()) { await b.click(); await wait(overlay, 2500) }
    })
    await rec.still('searched')
    await rec.step('mouse away', () => overlay.moveMouse(1800, 1000))
    await wait(overlay, 1200)
    await rec.still('closed')
    await rec.stop()
  })
}

test('p2 ctrl space + rail', async ({ overlay }) => {
  await setup(overlay)
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await backdrop(overlay, 'screenshot-0026.jpg')
  await wait(overlay, 1500)
  const rec = new Rec(overlay, 'p2-ctrl-space')
  await rec.start()
  await rec.step('open', () => overlay.pressHotkey('Ctrl + Space'))
  await wait(overlay, 1200)
  await rec.still('empty')
  await rec.step('type', () => overlay.page.keyboard.type('mageblood', { delay: 90 }))
  await wait(overlay, 1500)
  await rec.still('mageblood')
  await rec.step('escape', () => overlay.page.keyboard.press('Escape'))
  await wait(overlay, 800)
  await rec.stop()
  await railTour(overlay, 'p2')
})
