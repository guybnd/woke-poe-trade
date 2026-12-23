// Guy's defaults of 23 Dec: Ctrl + D's price check stays open, the icon row
// sits bottom middle, and Settings › Hotkeys explains every key.
import { expect, test } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const ITEM = { poe1: 'items/rare-belt-catalysed.txt', poe2: poe2Item('RareRingResLife') }

for (const game of ['poe1', 'poe2'] as const) {
  const start = async (overlay: import('./harness').Overlay, overlayActive: boolean) => {
    overlay.appDefaults = true
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, overlayActive, patch: game === 'poe2' ? poe2League : undefined })
  }

  test(`${game}: Ctrl + D's price check stays open when the mouse moves away`, async ({ overlay, fakeApp }) => {
    await start(overlay, false)
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Ctrl+D')
    const keys = fakeApp.registeredHotkeys()
    for (const k of ['Ctrl+Alt+D', 'Alt+Shift+R']) expect(keys).not.toContain(k)
    for (const k of ['Alt+Shift+F', 'Ctrl+Alt+F', ...(game === 'poe2' ? ['Alt+U'] : [])]) expect(keys).toContain(k)

    await overlay.copyItem(ITEM[game])
    await expect(overlay.widget('price-check')).toBeVisible()
    // The overlay has the mouse, and nothing watches for it leaving.
    await expect.poll(() => fakeApp.overlayTakesClicks()).toBe(true)
    await overlay.moveMouse(40, 700)
    await overlay.page.waitForTimeout(500)
    expect(fakeApp.received.filter(r => r.name === 'OVERLAY->MAIN::track-area')).toHaveLength(0)
    await expect(overlay.widget('price-check')).toBeVisible()
    await overlay.snap(`price check stays ${game}`)
  })

  test(`${game}: the icon row is bottom middle, and stays where it's dragged`, async ({ overlay, fakeApp }) => {
    await start(overlay, true)
    const page = overlay.page
    const row = page.locator('[data-dock-row]')
    for (const [width, height] of [[3440, 1440], [2560, 1440], [1920, 1080]]) {
      await page.setViewportSize({ width, height })
      await expect.poll(async () => {
        const b = await row.boundingBox()
        return b && Math.abs(b.x + b.width / 2 - width / 2) < 2 && b.y > height * 0.9 && b.y + b.height < height - 20
      }).toBe(true)
      await overlay.snap(`icon row ${game} ${width}x${height}`)
    }
    const from = (await row.boundingBox())!
    await page.mouse.move(from.x + 6, from.y + 15)
    await page.mouse.down()
    await page.mouse.move(306, 415, { steps: 5 })
    await page.mouse.up()
    const to = (await row.boundingBox())!
    expect(Math.abs(to.x - 300)).toBeLessThan(4)
    expect(Math.abs(to.y - 400)).toBeLessThan(4)
    await expect.poll(() => fakeApp.readConfig()?.woke.dock.centred).toBeUndefined()
  })

  test(`${game}: Settings › Hotkeys: the main tools come after Price check, each key with a "?"`, async ({ overlay }) => {
    await start(overlay, true)
    await overlay.widget('menu').locator('.fa-cog').click()
    const win = overlay.widget('settings')
    await win.locator('nav').getByText('Hotkeys', { exact: true }).click()
    const reload = win.locator('[data-hotkey-label="Reload the saved loot filter in game"]')
    await expect(reload).toBeVisible()
    const text = (await win.innerText()).toLowerCase()
    const at = ['price check', 'toolkit', 'craft', 'loot filter editor', ...(game === 'poe2' ? ['expedition solver'] : []), 'item info'].map(n => text.search(new RegExp(`^${n}$`, 'm')))
    expect(at.every(i => i >= 0), `${at}`).toBe(true)
    expect([...at].sort((a, b) => a - b)).toEqual(at)
    const rows = win.locator('[data-hotkey-label]')
    expect(await rows.count()).toBeGreaterThan(20)
    await expect(rows.locator('.w-info')).toHaveCount(await rows.count())
    await overlay.snap(`hotkeys ${game}`)
    await reload.locator('.w-info').hover()
    await expect(overlay.page.getByText('Makes the game load the filter you last saved')).toBeVisible()
    await overlay.snap(`hotkey help ${game}`)
  })
}
