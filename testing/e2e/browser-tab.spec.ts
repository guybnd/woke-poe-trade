// A browser tab opened from the tray (Open in Browser): let in by its link
// alone, and it follows the game and the settings of the app.
import { test, expect } from './harness'

// The tests' own name is Electron's, as the overlay's is.
const BROWSER = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36'

for (const game of ['poe1', 'poe2'] as const) {
  test(`a tab opened from the tray runs for ${game}`, async ({ overlay, fakeApp, browser }) => {
    await overlay.boot({ game })
    // No cookie from the app.
    const ctx = await browser.newContext({ userAgent: BROWSER })
    const tab = await ctx.newPage()
    const errors: string[] = []
    tab.on('pageerror', e => { errors.push(e.message) })
    const base = `${new URL(fakeApp.browserLink()).origin}/`

    expect((await tab.goto(base))?.status()).toBe(403)
    await expect(tab.getByText('pick Open in Browser')).toBeVisible()

    const asked = tab.waitForResponse(r => r.url() === `${base}config`)
    await tab.goto(fakeApp.browserLink())
    expect((await asked).status()).toBe(200)
    await expect(tab).toHaveURL(base)
    await expect.poll(() => tab.evaluate(() => document.querySelector('#app')?.childElementCount ?? 0)).toBeGreaterThan(0)
    // The game's own item data, not PoE 1's for both.
    const loaded = await tab.evaluate(() => performance.getEntriesByType('resource').map(e => e.name).filter(n => n.includes('/data/')))
    expect(loaded.length).toBeGreaterThan(0)
    expect(loaded.some(n => n.includes('/data/poe2/'))).toBe(game === 'poe2')
    // Its key works on a reload, and the page can't read it.
    expect((await tab.reload())?.status()).toBe(200)
    expect(await tab.evaluate(() => document.cookie)).toBe('')
    expect(errors).toEqual([])
    await ctx.close()
  })
}

test('a tab whose line drops comes back with the settings as they are now, or says how to open it again', async ({ overlay, fakeApp, browser }) => {
  await overlay.boot()
  const ctx = await browser.newContext({ userAgent: BROWSER })
  const tab = await ctx.newPage()
  let drop = () => {}
  await tab.routeWebSocket(/\/events$/, ws => {
    ws.connectToServer()
    drop = () => { void ws.close({ code: 1011 }) }
  })
  await tab.goto(fakeApp.browserLink())
  const mounted = () => tab.evaluate(() => document.querySelector('#app')?.childElementCount ?? 0).catch(() => 0)
  await expect.poll(mounted).toBeGreaterThan(0)

  const reloaded = tab.waitForEvent('load')
  drop()
  await reloaded
  await expect.poll(mounted).toBeGreaterThan(0)

  // The app has restarted: its old key is no good.
  await ctx.clearCookies()
  drop()
  await expect(tab.getByText('pick Open in Browser')).toBeVisible()
  await ctx.close()
})
