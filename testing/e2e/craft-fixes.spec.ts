// Craft bug hunt (16 Dec), both games: the held currency's cursor follows the
// currency picked; undo leaves presses another window took alone; a mod's menu
// closes on undo; an unidentified copy asks to be identified.
import { test, expect, type Overlay } from './harness'

const SLOW = { timeout: 20_000 }
// A 1x1 PNG: the currency pictures load without the CDN.
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64')

async function open (overlay: Overlay, fixture: string, game: 'poe1' | 'poe2') {
  await overlay.page.route('**/web.poecdn.com/**', route => route.fulfill({ body: PNG, contentType: 'image/png' }))
  await overlay.boot(game === 'poe2' ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  // The card, not just the window: tests count its mods next.
  await expect(win.locator('[data-craft-card] [data-craft-mod]').first()).toBeVisible(SLOW)
  return win
}
// The cursor sheets CraftHeld put in the page's head.
const cursorSheets = (overlay: Overlay) => overlay.page.evaluate(() => [...document.head.querySelectorAll('style')].map(s => s.textContent ?? '').filter(t => t.includes('cursor: url(')))

for (const [game, fixture, unid] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'items/rare-unid-gloves.txt'],
  ['poe2', 'poe2/RareRingResLife.txt', 'poe2/UnidentifiedBase.txt']
] as const) {
  test(`Craft, ${game}: picking another currency while one is held changes the cursor to it`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game)
    await win.locator('[data-craft-action="exalt"]').click()
    const held = overlay.page.locator('[data-craft-held] img')
    await expect(held).toHaveCount(1)
    const exalt = (await held.getAttribute('src'))!
    await expect.poll(async () => (await cursorSheets(overlay)).some(t => t.includes(exalt)), SLOW).toBe(true)
    await win.locator('[data-craft-action="chaos"]').click()
    await expect(held).not.toHaveAttribute('src', exalt)
    const chaos = (await held.getAttribute('src'))!
    await expect.poll(async () => {
      const sheets = await cursorSheets(overlay)
      return sheets.length === 1 && sheets[0].includes(chaos)
    }, SLOW).toBe(true)
  })

  if (game === 'poe2') {
    test('Craft, poe2: omens show their tooltip while a currency is held', async ({ overlay }) => {
      const win = await open(overlay, fixture, game)
      await win.locator('[data-craft-action="exalt"]').click()
      await expect(overlay.page.locator('[data-craft-held]')).toHaveCount(1)
      const omen = win.locator('[data-craft-omen]').first()
      await omen.hover()
      await expect(overlay.page.getByRole('tooltip')).toBeVisible()
    })
  }

  test(`Craft, ${game}: undo leaves another window's press alone; a mod's menu closes on undo`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game)
    const mods = win.locator('[data-craft-card] [data-craft-mod]')
    const start = await mods.count()
    await win.locator('[data-craft-action="exalt"]').click()
    await win.locator('[data-craft-use]').click()
    await expect(mods).toHaveCount(start + 1)
    // Escape puts the orb down (known: it doesn't close Craft).
    await overlay.page.keyboard.press('Escape')

    // A Ctrl+Z another window (or a note's Undo) took first: Craft doesn't undo too.
    await overlay.page.evaluate(() => {
      (window as unknown as { takeZ: (e: KeyboardEvent) => void }).takeZ = (e: KeyboardEvent) => { if (e.ctrlKey && e.key.toLowerCase() === 'z') e.preventDefault() }
      window.addEventListener('keydown', (window as unknown as { takeZ: (e: KeyboardEvent) => void }).takeZ, true)
    })
    await overlay.page.keyboard.press('Control+z')
    await overlay.page.waitForTimeout(200)
    await expect(mods).toHaveCount(start + 1)
    await overlay.page.evaluate(() => window.removeEventListener('keydown', (window as unknown as { takeZ: (e: KeyboardEvent) => void }).takeZ, true))

    // The mouse's Back on another window is that window's, not Craft's.
    const other = await overlay.page.evaluate(() => {
      const w = [...document.querySelectorAll('[id^="widget-"]')].find(x => !x.querySelector('[data-craft]'))
      if (!w) return false
      const el = w.querySelector('*') ?? w
      el.dispatchEvent(new MouseEvent('mouseup', { button: 3, bubbles: true }))
      return true
    })
    expect(other).toBe(true)
    await overlay.page.waitForTimeout(200)
    await expect(mods).toHaveCount(start + 1)

    // A mod's menu, then undo: the menu goes with the step it opened on.
    await win.locator('[data-craft-card] [data-craft-mod]').last().click({ button: 'right' })
    await expect(overlay.page.locator('[data-craft-menu]')).toBeVisible()
    await overlay.page.keyboard.press('Control+z')
    await expect(mods).toHaveCount(start)
    await expect(overlay.page.locator('[data-craft-menu]')).toHaveCount(0)
    // Redo still there.
    await overlay.page.keyboard.press('Control+y')
    await expect(mods).toHaveCount(start + 1)
  })

  test(`Craft, ${game}: an unidentified item asks to be identified`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game } : {})
    await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
    await overlay.copyItem(unid, 'Alt + V')
    const win = overlay.widget('woke-craft')
    await expect(win).toContainText('Identify it first', SLOW)
    await expect(win.locator('[data-craft-card]')).toHaveCount(0)
  })
}
