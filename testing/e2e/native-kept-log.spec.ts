// The native app's settings come to the page whole. What a tool read from the
// game's log just before has to outlive them, saved or not: the cards of a
// stacked deck session (saved 2 s after the last one), and a campaign run.
// The app's own page script runs here on the real page; the test is the app.
import fs from 'fs'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'has the page script already')
test.describe.configure({ mode: 'parallel' })

/* eslint-disable @typescript-eslint/no-explicit-any */
const PARTS = fileURLToPath(new URL('../../spike/native/crates/pages/src/', import.meta.url))
const part = (name: string) => fs.readFileSync(PARTS + name, 'utf8')
const SHIM = () => part('shim.js').replace('native: [] }', "native: ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices'] }")
  .replace('/*unsaved*/', () => part('unsaved.js')).replace('/*holds*/', () => part('holds.js'))
  .replace("'wss://woke.invalid/events'", "'ws://' + location.host + '/events'")

const CARDS = ['The Doctor', 'Rain of Chaos', 'The Nurse']
const stamp = () => { const d = new Date(), p = (n: number) => String(n).padStart(2, '0'); return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} ${Date.now() % 1e9} cff94598` }
const entered = (id: string) => [`${stamp()} [DEBUG Client 21088] Generating level 1 area "${id}" with seed 1`]
/** What the log says, and what the tool has kept of it in its settings. */
const RECORDS = [
  {
    name: 'cards', game: 'poe1', type: 'woke-stacked-decks', more: {}, waits: [-600, 0, 900, 1500, 2200, 'crossed'],
    lines: () => CARDS.map(c => `${stamp()} [INFO Client 21088] : Card drawn from the deck: <divination>{${c}}`),
    kept: (w: any) => w.session?.draws, want: CARDS, sign: 'Rain of Chaos'
  },
  ...(['poe1', 'poe2'] as const).map(game => ({
    name: 'a run', game, type: 'woke-run-timer', more: { autoStart: true, lastLogAt: 1 }, waits: [-600, 0, 'crossed'],
    lines: () => entered(game === 'poe1' ? '1_1_1' : 'G1_1'),
    kept: (w: any) => (game === 'poe2' ? w.poe2 : w)?.run?.act, want: 1, sign: '\\"runningSince\\"'
  })),
  ...(['poe1', 'poe2'] as const).map(game => ({
    name: 'a campaign zone', game, type: 'woke-campaign', more: {}, waits: ['crossed'],
    lines: () => entered(game === 'poe1' ? '1_1_2' : 'G1_2'),
    kept: (w: any) => (game === 'poe2' ? w.poe2 : w)?.state?.areaId || undefined, want: game === 'poe1' ? '1_1_2' : 'G1_2', sign: game === 'poe1' ? '\\"areaId\\":\\"1_1_2' : '\\"areaId\\":\\"G1_2'
  })),
  // Logged by hand, with the tool open.
  ...(['poe1', 'poe2'] as const).map(game => ({
    name: 'a boss kill', game, type: 'woke-boss-runs', more: {}, waits: ['crossed'],
    lines: () => [],
    byHand: async (page: Page) => {
      const tool = page.locator('[data-wm-type="woke-boss-runs"]')
      await tool.getByRole('button', { name: 'Log a kill' }).click()
      await tool.getByRole('button', { name: 'Save kill' }).click()
      // Saved as you go back to the game, not before.
      await page.evaluate(() => { window.dispatchEvent(new Event('blur')) })
    },
    kept: (w: any) => Object.values((game === 'poe2' ? w.poe2 : w)?.kills ?? {}).flat().length || undefined, want: 1, sign: '\\"drops\\":[],\\"league'
  }))
] as const
const when = (w: number | string) => typeof w === 'string' ? 'saved as the app opens the tool' : w < 0 ? `${-w} ms after the app opened the tool` : `${w} ms before the app opens the tool`

for (const r of RECORDS) {
  // `crossed`: the page's save is still on its way as the app sends its own settings.
  // `heard`: the page had settings of the app before. After a start it has none, until a tool is opened.
  for (const heard of [false, true]) {
    for (const wait of heard ? ['crossed'] as const : r.waits) {
      test(`${r.name} read ${when(wait)}: kept, ${heard ? 'other settings came before' : 'the first settings that came'} (${r.game})`, async ({ overlay, page }) => {
        const { app } = overlay
        await page.addInitScript({ content: `if (location.host) {
          {
            const app = new EventTarget(), Real = window.WebSocket, waits = []
            const ws = new Real('ws://' + location.host + '/events')
            // After a crossing the app has no echo for the page, only word that it has the save. The fake app echoes all.
            ws.onmessage = e => { if (window.crossed && e.data.includes('config-changed') && !e.data.includes('"nth":')) return; app.dispatchEvent(new MessageEvent('message', { data: e.data })) }
            ws.onopen = () => { for (const m of waits.splice(0)) ws.send(m) }
            window.saves = []
            app.postMessage = text => {
              if (text[0] === '!') return
              if (text.includes('CLIENT->MAIN::save-config') && !JSON.parse(text).payload.isTemporary) {
                window.saves.push(JSON.parse(text).payload.contents)
                // Sent by the app before it heard of this save, and here after it was made.
                const c = window.crosses
                if (c && text.includes(c.sign)) {
                  window.crosses = null
                  window.crossed = true
                  const hear = data => { app.dispatchEvent(new MessageEvent('message', { data })) }
                  setTimeout(() => { hear(c.word); hear('!' + JSON.stringify({ has: window.saves.length })) })
                }
              }
              if (ws.readyState === 1) ws.send(text); else waits.push(text)
            }
            window.chrome = Object.assign(window.chrome ?? {}, { webview: app })
          }
          ${SHIM()} }` })
        if (r.game === 'poe2') await routePoe2(overlay)
        let first = ''
        await overlay.boot({
          overlayActive: true,
          game: r.game,
          patch: (all: any) => {
            if (r.game === 'poe2') poe2League(all)
            all.widgets = all.widgets.filter((w: any) => w.wmType !== r.type)
            all.widgets.push({ wmId: Math.max(...all.widgets.map((w: any) => w.wmId)) + 1, wmType: r.type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], ...r.more })
            first = JSON.stringify(all)
          }
        })
        const saves = () => page.evaluate(() => (window as any).saves as string[])
        const mine = (contents: string) => JSON.parse(contents).widgets.find((w: any) => w.wmType === r.type)
        let nth = 0
        /** As crates/app/src/held.rs: the settings as the app has them after so many of the page's saves. */
        const word = (had: string[], wants: string) => {
          const c = JSON.parse(had.at(-1) ?? first)
          c.widgets.find((w: any) => w.wmType === r.type).wmWants = wants
          return { name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c), had: had.length, nth: ++nth, from: had.length || nth > 1 ? undefined : first } } as any
        }
        const send = (had: string[], wants: string) => { app.sendToOverlay(word(had, wants)) }
        await page.waitForTimeout(2500)
        if (heard) {
          send(await saves(), 'show')
          await page.waitForTimeout(700)
          send(await saves(), 'hide')
          await page.waitForTimeout(3000)
        }

        const byHand = 'byHand' in r ? r.byHand : null
        if (byHand) { send(await saves(), 'show'); await page.waitForTimeout(3000) }
        const before = await saves()
        expect(before.map(mine).map(r.kept).filter(v => v !== undefined)).toEqual([])
        if (wait === 'crossed') {
          await page.evaluate(c => { (window as any).crosses = c }, { sign: r.sign, word: JSON.stringify(word(before, 'show')) })
          if (byHand) await byHand(page)
          else app.appendClientLog(r.lines())
          await expect.poll(() => page.evaluate(() => (window as any).crossed), { timeout: 8000 }).toBe(true)
        } else {
          if (wait < 0) { send(before, 'show'); await page.waitForTimeout(-wait) }
          app.appendClientLog(r.lines())
          if (wait >= 0) { await page.waitForTimeout(wait); send(await saves(), 'show') }
        }
        await page.waitForTimeout(4000)
        // As the page has it now, asked as the app asks before it ends.
        const n = (await saves()).length
        app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined } as any)
        await expect.poll(async () => (await saves()).length).toBeGreaterThan(n)
        expect(r.kept(mine((await saves()).at(-1)!))).toEqual(r.want)
        if (r.type === 'woke-stacked-decks') await expect(page.locator(`[data-wm-type="${r.type}"]`)).toContainText('The Doctor')
        expect(overlay.errors).toEqual([])
      })
    }
  }
}
