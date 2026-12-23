// Guy's defaults of 23 Dec: Ctrl + D's price check stays open, the icon row
// sits bottom middle, and Settings › Hotkeys explains every key.
import { expect, test } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const ITEM = { poe1: 'items/rare-belt-catalysed.txt', poe2: poe2Item('RareRingResLife') }

const area = (id: string) => `2026/11/12 12:00:00 3725546 1186a8a3 [DEBUG Client 25552] Generating level 83 area "${id}" with seed 1`
const AREA = { poe1: area('HideoutLuxurious'), poe2: area('HideoutFelled') }
const COUNTER = {
  wmType: 'woke-drop-counter',
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'cc', x: 50, y: 50 },
  items: [{ type: 'Currency', name: 'Divine Orb', drops: [4] }],
  maps: 10,
  autoCountMaps: true,
  layout: 'list',
  hotkey: null
}

for (const game of ['poe1', 'poe2'] as const) {
  const start = async (overlay: import('./harness').Overlay, overlayActive: boolean, widgets: Array<typeof COUNTER> = []) => {
    overlay.appDefaults = true
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, overlayActive, widgets, patch: game === 'poe2' ? poe2League : undefined })
  }

  test(`${game}: Ctrl + D's price check stays open when the mouse moves away`, async ({ overlay, fakeApp }) => {
    await start(overlay, false)
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Ctrl+D')
    const keys = fakeApp.registeredHotkeys()
    for (const k of ['Ctrl+Alt+D', 'Alt+Shift+R']) expect(keys).not.toContain(k)
    for (const k of ['Alt+Shift+F', 'Ctrl+Alt+F', ...(game === 'poe2' ? ['Alt+U'] : [])]) expect(keys).toContain(k)

    await overlay.copyItem(ITEM[game])
    await expect(overlay.widget('price-check')).toBeVisible()
    // Ctrl stays held at the press, so a second D isn't a plain D in the game.
    // It's let go as the window opens, for plain clicks and keys there.
    expect(fakeApp.game.heldAfterHotkey).toEqual(['Ctrl'])
    expect(fakeApp.game.keyTaps).toEqual([{ key: 'C', mods: ['Ctrl'] }])
    await expect.poll(() => fakeApp.game.letGo).toEqual(['D', 'Ctrl'])
    // The overlay has the mouse, and nothing watches for it leaving.
    await expect.poll(() => fakeApp.overlayTakesClicks()).toBe(true)
    // A long list of listings reaches the icon row's spot: nothing of the row is over it.
    await expect(overlay.page.locator('[data-dock-row]')).toHaveCount(0)
    await overlay.moveMouse(40, 700)
    await overlay.page.waitForTimeout(500)
    expect(fakeApp.received.filter(r => r.name === 'OVERLAY->MAIN::track-area')).toHaveLength(0)
    await expect(overlay.widget('price-check')).toBeVisible()
    await overlay.snap(`price check stays ${game}`)
  })

  test(`${game}: Ctrl + D on empty space brings the last check back, and lets go of Ctrl as it opens`, async ({ overlay, fakeApp }) => {
    await start(overlay, false)
    await overlay.copyItem(ITEM[game])
    await expect(overlay.widget('price-check')).toBeVisible()
    await expect.poll(() => fakeApp.overlayTakesClicks()).toBe(true)
    fakeApp.focusGame(true)
    await expect(overlay.widget('price-check')).toBeHidden()

    fakeApp.hoverItem(null)
    fakeApp.game.resetInputLog()
    await overlay.pressHotkey('Ctrl + D')
    expect(fakeApp.game.heldAfterHotkey).toEqual(['Ctrl'])
    await expect(overlay.widget('price-check')).toBeVisible()
    await expect.poll(() => fakeApp.game.letGo).toEqual(['D', 'Ctrl'])
  })

  test(`${game}: the icon row is bottom middle, and stays where it's dragged`, async ({ overlay, fakeApp }) => {
    await start(overlay, true)
    const page = overlay.page
    const row = page.locator('[data-dock-row]')
    for (const [width, height] of [[3440, 1440], [2560, 1440], [1920, 1080]]) {
      await page.setViewportSize({ width, height })
      await expect.poll(async () => {
        const b = (await row.boundingBox())!
        const ok = Math.abs(b.x + b.width / 2 - width / 2) < 2 && b.y > height * 0.9 && b.y + b.height < height - 20
        return ok ? 'bottom middle' : `${JSON.stringify(b)} ${await row.getAttribute('style')}`
      }, { message: `${width}x${height}` }).toBe('bottom middle')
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
    await expect.poll(() => fakeApp.readConfig()?.woke.dock.y).toBeLessThan(50)
    expect(fakeApp.readConfig()?.woke.dock.centred).toBeUndefined()
  })

  test(`${game}: notes and pinned cards stand above the icon row, on screen`, async ({ overlay, fakeApp }) => {
    await start(overlay, false, [COUNTER])
    await overlay.log([AREA[game]])
    const page = overlay.page
    const row = page.locator('[data-dock-row]')
    const icon = overlay.dockIcon('drop-counter')
    await expect(icon).toBeVisible()
    // Nothing under the mouse, and no check yet to bring back.
    await overlay.pressHotkey('Ctrl + D')
    const note = page.getByText(/No item under the mouse/)
    await expect(note).toBeVisible()
    // The game keeps the keyboard, so Ctrl is left as the player has it.
    expect(fakeApp.game.heldAfterHotkey).toEqual(['Ctrl'])
    expect(fakeApp.game.letGo).toEqual(['D'])
    const top = (await row.boundingBox())!.y
    const n = (await note.boundingBox())!
    expect(n.y + n.height).toBeLessThanOrEqual(top)

    await overlay.pressHotkey('Shift + Space')
    await icon.locator('[data-woke-frame]').first().click({ button: 'right' })
    await page.locator('[data-menu-pin-card]').click()
    const pin = page.locator('[data-pin="dock:drop-counter"]')
    await expect(pin).toBeVisible()
    await expect.poll(async () => { const b = (await pin.boundingBox())!; return b.y >= 0 && b.y + b.height <= top }).toBe(true)
    await overlay.snap(`pin above the row ${game}`)
  })

  test(`${game}: Settings › Hotkeys: the main tools come after Price check, each key with a "?"`, async ({ overlay }) => {
    await start(overlay, true)
    await overlay.widget('menu').locator('.fa-cog').click()
    const win = overlay.widget('settings')
    await win.locator('nav').getByText('Hotkeys', { exact: true }).click()
    const reload = win.locator('[data-hotkey-label="Reload the saved loot filter in game"]')
    await expect(reload).toBeVisible()
    // From the page's own first section on: the list of pages has the same names.
    const all = (await win.innerText()).toLowerCase()
    const text = all.slice(all.indexOf('show / hide the overlay'))
    const at = ['price check', 'toolkit', 'craft', 'loot filter editor', ...(game === 'poe2' ? ['expedition solver'] : []), 'item info'].map(n => text.search(new RegExp(`^${n}$`, 'm')))
    expect(at.every(i => i >= 0), `${at}`).toBe(true)
    expect([...at].sort((a, b) => a - b)).toEqual(at)
    const rows = win.locator('[data-hotkey-label]')
    expect(await rows.count()).toBeGreaterThan(20)
    await expect(rows.locator('.w-info')).toHaveCount(await rows.count())
    await overlay.snap(`hotkeys ${game}`)
    // A scroll closes the help, and hover() scrolls to the "?" first.
    await reload.scrollIntoViewIfNeeded()
    await overlay.page.waitForTimeout(300)
    await reload.locator('.w-info').hover()
    await expect(overlay.page.getByText('Makes the game load the filter you last saved')).toBeVisible()
    await overlay.snap(`hotkey help ${game}`)
  })
}
