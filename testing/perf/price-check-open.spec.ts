// How long a price check takes to finish: from the hotkey press to the last
// thing drawn (every row, roll bar, tile, chip and side card, the fade-in
// over). The trade site's reply is held back, so listings never count.
// See README.md, "Price check, key press to finished".
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { test, FIXTURES } from '../e2e/harness'
import { MODULES } from '../e2e/woke-modules'
import { poe2League, routePoe2 } from '../e2e/poe2-world'

const here = path.dirname(fileURLToPath(import.meta.url))
const RESULTS = path.resolve(here, '../perf-results')
const WIDGET_TYPES = MODULES.flatMap(m => m.widgetTypes)
// Long enough for anything that fills in late to show up in the numbers.
const WATCH_MS = Number(process.env.WOKE_PC_WATCH_MS) || 1500

const listItems = (dir: string, re: RegExp) => fs.readdirSync(path.join(FIXTURES, dir)).filter(f => re.test(f)).map(f => `${dir}/${f}`)
// Heavy ones: many rows, side cards, the versions lookup, the map strip. WOKE_PC_ITEMS=all runs every fixture.
const HEAVY = ['items/rare-ring.txt', 'items/rare-sword-ele-chaos.txt', 'items/unique-watchers-eye.txt', 'items/map-originator-special.txt',
  'poe2/RareRingResLife.txt', 'poe2/ItemAllTheModifierTypes.txt', 'poe2/UniqueMageblood.txt', 'poe2/RareWaystoneT15Corrupted.txt']
const pick = process.env.WOKE_PC_ITEMS === 'all' ? null : process.env.WOKE_PC_ITEMS?.split(',') ?? HEAVY
// Guy's limit (23 Dec), with some room for CI's shared machines (about 125 ms there).
const LIMIT_MS = process.env.CI ? 200 : 150
const FRESH = !!process.env.WOKE_PC_FRESH
const ROUNDS = Number(process.env.WOKE_PC_ROUNDS) || 2

interface Seen { last: number, shown: number, opaque: number, late: Array<{ at: number, what: string }>, frames: number }

for (const game of ['poe1', 'poe2'] as const) {
  if (process.env.WOKE_PC_GAME && process.env.WOKE_PC_GAME !== game) continue
  test(`price check, key press to finished: ${game}`, async ({ overlay, fakeApp }) => {
    test.setTimeout(900_000)
    const page = overlay.page
    overlay.appDefaults = true
    await page.setViewportSize({ width: 2560, height: 1440 })
    if (game === 'poe2') await routePoe2(overlay)
    // The trade site doesn't answer: its reply is not part of the measure.
    await page.route(/\/api\/trade2?\/(search|fetch|exchange)\//, () => {})
    await page.addInitScript(() => {
      const w = window as unknown as Record<string, any> // eslint-disable-line @typescript-eslint/no-explicit-any
      const name = (n: Node) => {
        const el = (n instanceof Element ? n : n.parentElement)
        if (!el) return '?'
        const cls = (el.getAttribute('class') ?? '').split(' ').slice(0, 2).join('.')
        const data = [...el.attributes].filter(a => a.name.startsWith('data-')).map(a => a.name)[0] ?? ''
        return `${el.tagName.toLowerCase()}.${cls}${data ? `[${data}]` : ''}`
      }
      w.__pcWatch = (id: string) => {
        const root = document.getElementById(id)!
        const events: Array<{ at: number, what: string }> = []
        const now = () => performance.timeOrigin + performance.now()
        // The countdowns and bars that wait for the trade site aren't the check's own drawing.
        const waiting = (n: Node) => !!(n instanceof Element ? n : n.parentElement)?.closest('[data-trade-wait], .w-pc-wait, .w-pc-wait-clock, .w-pc-scroll')
        const add = (what: string) => events.push({ at: now(), what })
        const mo = new MutationObserver(list => {
          for (const m of list) if (!waiting(m.target)) add(`${m.type}${m.attributeName ? `:${m.attributeName}` : ''} ${name(m.target)}${m.addedNodes.length ? ` +${name(m.addedNodes[0])}` : ''}`)
        })
        mo.observe(root, { subtree: true, childList: true, attributes: true, characterData: true })
        const onLoad = (e: Event) => { if (e.target instanceof HTMLImageElement && root.contains(e.target)) add(`image ${e.target.src.split('/').pop()}`) }
        document.addEventListener('load', onLoad, true)
        let shown = 0
        let opaque = 0
        let frames = 0
        let on = true
        const frame = () => {
          if (!on) return
          frames++
          const anims = root.getAnimations({ subtree: true }).filter(a => a.playState === 'running' && a.effect?.getComputedTiming().iterations !== Infinity)
          for (const a of anims) if (!waiting((a.effect as KeyframeEffect).target!)) add(`animation ${name((a.effect as KeyframeEffect).target!)}`)
          const win = root.querySelector('#price-window, [data-testid="instant-ninja-card"]')
          if (win && (win as HTMLElement).offsetParent !== undefined && win.getBoundingClientRect().height > 80) {
            let o = 1
            for (let el: Element | null = win; el; el = el.parentElement) o *= Number(getComputedStyle(el).opacity)
            if (o > 0.05 && !shown) shown = now()
            if (o > 0.99 && !opaque) opaque = now()
          }
          requestAnimationFrame(frame)
        }
        requestAnimationFrame(frame)
        w.__pcStop = () => {
          on = false
          mo.disconnect()
          document.removeEventListener('load', onLoad, true)
          return { last: Math.max(opaque, ...events.map(e => e.at)), shown, opaque, frames, late: events }
        }
      }
    })
    const patch = (c: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
      if (game === 'poe2') poe2League(c)
      let id = Math.max(0, ...c.widgets.map((w: { wmId: number }) => w.wmId)) + 1
      for (const wmType of WIDGET_TYPES) {
        if (c.widgets.some((w: { wmType: string }) => w.wmType === wmType)) continue
        c.widgets.push({ wmId: id++, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
      }
    }
    let id = ''
    const start = async () => {
      await overlay.boot({ game, patch })
      await fakeApp.settled(1000, 15_000)
      await page.waitForTimeout(2000)
      id = await overlay.widget('price-check').evaluate(el => el.id)
    }
    await start()

    const items = pick ? pick.filter(i => (game === 'poe2') === i.startsWith('poe2')) : game === 'poe1' ? listItems('items', /\.txt$/) : listItems('poe2', /\.txt$/)
    const rows: Array<{ item: string, n: number, copied: number, shown: number, opaque: number, done: number, after: string[] }> = []
    let n = 0
    for (let round = 0; round < ROUNDS; round++) {
      for (const item of items) {
        // Each check the first one after a launch.
        if (FRESH && n) await start()
        // Closed as in the game: the mouse moves off the item, then rests on the next one.
        fakeApp.focusGame(true)
        fakeApp.moveMouse(1300 + 300 * (n % 2), 1000)
        fakeApp.moveMouse(1900 - 300 * (n % 2), 700)
        await page.waitForTimeout(700)
        await page.evaluate((i) => (window as any).__pcWatch(i), id) // eslint-disable-line @typescript-eslint/no-explicit-any
        await page.waitForTimeout(50)
        const wait = overlay as unknown as { firstCheck: boolean }
        wait.firstCheck = false
        const press = Date.now()
        await overlay.copyItem(item)
        await page.waitForTimeout(WATCH_MS)
        const seen: Seen = await page.evaluate(() => (window as any).__pcStop()) // eslint-disable-line @typescript-eslint/no-explicit-any
        const first = Math.min(...seen.late.map(e => e.at))
        const rel = (t: number) => t ? Math.round(t - press) : -1
        const by = new Map<string, number>()
        for (const e of seen.late) by.set(e.what, rel(e.at))
        const after = [...by].sort((a, b) => b[1] - a[1]).slice(0, 14).map(([w, t]) => `${t} ${w}`)
        rows.push({ item, n: n++, copied: rel(first), shown: rel(seen.shown), opaque: rel(seen.opaque), done: rel(seen.last), after })
        fs.mkdirSync(RESULTS, { recursive: true })
        fs.writeFileSync(path.join(RESULTS, `price-check-${game}.json`), JSON.stringify(rows, null, 1))
        const r = rows[rows.length - 1]
        console.log(`${game} #${r.n} ${item}: first change ${r.copied}, shown ${r.shown}, solid ${r.opaque}, finished ${r.done}`)
      }
    }
    // A time depends on the machine: over it warns, as perf.spec.ts's times do.
    const times = rows.map(r => r.done).sort((a, b) => a - b)
    const median = times[times.length >> 1]
    const line = `Price check, key press to finished (${game}): median ${median} ms, slowest ${times[times.length - 1]} ms, limit ${LIMIT_MS} ms`
    console.log(median > LIMIT_MS ? `::warning title=Price check is slow to open::${line}` : line)
  })
}
