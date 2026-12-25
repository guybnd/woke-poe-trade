// Tools whose windows the native app draws itself (spike/native/crates/app/src/features.rs): today's page
// inside it has nothing of them. No window, no icon, no answer to their keys, and nothing written down twice.
import fs from 'fs'
import path from 'path'
import { test, expect, logFixture } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')

const OWN = ['woke-campaign', 'woke-run-timer', 'woke-lab', 'woke-trade', 'woke-trade-searches', 'woke-boss-runs']

for (const game of ['poe1', 'poe2'] as const) {
  test(`the page leaves the native windows to the app (${game})`, async ({ overlay, fakeApp, page }) => {
    const wrong: string[] = []
    page.on('pageerror', e => { wrong.push(e.message) })
    await page.addInitScript(own => { (window as unknown as { wokeNative: string[] }).wokeNative = ['menu', 'price-check', ...own] }, OWN)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({
      game,
      overlayActive: true,
      widgets: [{ wmType: 'woke-trade', stepHotkey: 'F3', ping: false }],
      patch: c => {
        if (game === 'poe2') poe2League(c)
        for (const wmType of [...OWN, 'woke-net-worth']) {
          let w = c.widgets.find((w: { wmType: string }) => w.wmType === wmType)
          if (!w) c.widgets.push(w = { wmId: Math.max(...c.widgets.map((w: { wmId: number }) => w.wmId)) + 1, wmType, wmTitle: '', wmZorder: null, wmFlags: ['uninitialized'] })
          w.wmWants = 'show'
        }
      }
    })
    // The page's own tools are there.
    await expect.poll(() => overlay.widget('woke-net-worth').innerText()).not.toBe('')
    for (const kind of OWN) expect(await page.locator(`#overlay-window > [data-wm-type="${kind}"]`).evaluateAll(all => all.map(e => e.innerHTML).join('')), kind).toBe('')

    // A buyer whispers, comes and pays. Nothing of it is the page's.
    await overlay.log(logFixture('client-logs/trade-hideout.txt'))
    fakeApp.focusGame(true)
    await expect.poll(() => fakeApp.registeredHotkeys().length).toBeGreaterThan(1)
    if (fakeApp.registeredHotkeys().includes('F3')) await overlay.pressHotkey('F3')
    await page.waitForTimeout(1500)
    expect(fakeApp.game.chat).toEqual([])
    for (const icon of ['trade', 'campaign', 'run-timer', 'boss-runs']) await expect(overlay.dockIcon(icon)).toHaveCount(0)
    const kept = fs.readdirSync(fakeApp.opts.userData).filter(f => /^woke-(trades|offer-history|run-timeline)/.test(f)).flatMap(f => fs.readdirSync(path.join(fakeApp.opts.userData, f)))
    expect(kept).toEqual([])
    expect(wrong).toEqual([])
  })
}
