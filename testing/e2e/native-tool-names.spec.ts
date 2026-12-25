// The Windows test opens each tool as a player does: its name typed in All tools, then Enter. A name
// that finds nothing, or another tool, only shows on Windows: here each is typed into today's All tools.
// The titles the tools give themselves are kept for the native All tools (crates/dock/src/tests.rs).
import fs from 'fs'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'All tools is the native app\'s own there: crates/dock/src/tests.rs types them')

const tools = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../spike/native/tools/test')
const TITLES = path.join(tools, 'titles.json')

interface Tool { type: string, name: string, game?: 1 | 2 }
interface Settings { widgets: Array<{ wmType: string, wmTitle: string, wmWants: string }> }

for (const game of [1, 2] as const) {
  test(`PoE ${game}: every tool's name in the Windows test finds that tool first in All tools`, async ({ overlay, fakeApp, page }) => {
    test.setTimeout(180_000)
    const { EVERY, SETTINGS } = await import(pathToFileURL(path.join(tools, 'parts/tool-windows.mjs')).href) as { EVERY: Tool[], SETTINGS: { tools: (c: unknown, game: number) => void } }
    await page.addInitScript(() => { (window as unknown as { wokeNative: string[] }).wokeNative = [] })
    if (game === 2) await routePoe2(overlay)
    // Those the test adds are as the toolbar adds them here, without the title it has for each: that comes from the page.
    await overlay.boot({
      game: `poe${game}`,
      overlayActive: true,
      patch: c => {
        if (game === 2) poe2League(c)
        const had = new Set(c.widgets.map((w: { wmType: string }) => w.wmType))
        SETTINGS.tools(c, game)
        for (const w of c.widgets) if (!had.has(w.wmType)) Object.assign(w, { wmFlags: ['uninitialized'], wmTitle: '', anchor: undefined })
      }
    })
    const flushed = async () => {
      fakeApp.clearReceived()
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
      await fakeApp.waitForReceived('CLIENT->MAIN::config-flushed')
      return JSON.parse(fakeApp.lastSavedContents()!) as Settings
    }
    const send = (c: Settings) => { fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } }) }
    const mine = EVERY.filter(t => !t.game || t.game === game)
    // Each gives itself its title as it first shows.
    await expect.poll(async () => { const c = await flushed(); return mine.filter(t => !c.widgets.find(w => w.wmType === t.type)?.wmTitle).map(t => t.type) }, { timeout: 30_000 }).toEqual([])

    const shutAll = async () => {
      const c = await flushed()
      for (const w of c.widgets) if (w.wmType !== 'menu') w.wmWants = 'hide'
      send(c)
      return c
    }
    // A new tool shows itself once, a moment after it has its title: only then do they stay shut.
    await expect(async () => {
      await shutAll()
      await page.waitForTimeout(700)
      expect((await flushed()).widgets.filter(w => w.wmWants === 'show' && w.wmType !== 'menu').map(w => w.wmType)).toEqual([])
    }).toPass({ timeout: 30_000 })
    const wrong: string[] = []
    for (const t of mine) {
      await shutAll()
      await expect(overlay.widget(t.type)).toBeHidden()
      await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
      await page.keyboard.type(t.name)
      await page.keyboard.press('Enter')
      await expect(overlay.widget(t.type)).toBeVisible({ timeout: 3000 }).catch(() => {})
      const open = (await flushed()).widgets.filter(w => w.wmWants === 'show' && w.wmType !== 'menu').map(w => w.wmType)
      if (open.join() !== t.type) wrong.push(`"${t.name}" opens ${open.join() || 'nothing'}, not ${t.type}`)
      // It stays up when it found nothing.
      if (await page.locator('[data-w-popup] textarea').isVisible()) await page.mouse.click(1700, 1000)
    }
    expect(wrong).toEqual([])

    const now = Object.fromEntries((await shutAll()).widgets.filter(w => mine.some(t => t.type === w.wmType)).map(w => [w.wmType, w.wmTitle]).sort(([a], [b]) => a < b ? -1 : 1))
    const kept = fs.existsSync(TITLES) ? JSON.parse(fs.readFileSync(TITLES, 'utf8')) : {}
    if (process.env.WOKE_TITLES) fs.writeFileSync(TITLES, JSON.stringify({ ...kept, [`poe${game}`]: now }, null, 2) + '\n')
    else expect(now, 'WOKE_TITLES=1 with one worker writes titles.json anew').toEqual(kept[`poe${game}`])
  })
}
