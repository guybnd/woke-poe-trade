// The Toolkit health card: each problem line opens the Settings page that
// fixes it (a key another program holds → Hotkeys), and so does the
// "Settings › Hotkeys" hint under them. Both games.
import { test, expect } from './harness'

const SLOW = { timeout: 20_000 }

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a click on a Toolkit problem line opens its Settings page`, async ({ overlay }) => {
    await overlay.boot({ game, widgets: [], overlayActive: true })
    overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::woke-event', payload: { topic: 'hotkeys', data: { failed: ['Ctrl + Alt + G'] } } } as never)
    const icon = overlay.dockIcon('toolkit')
    await expect(icon).toBeVisible(SLOW)
    const line = overlay.page.getByRole('button', { name: /Held by another program: Ctrl \+ Alt \+ G/ })
    await expect(async () => {
      await overlay.hoverDockIcon('toolkit')
      await expect(line).toBeVisible({ timeout: 2000 })
    }).toPass(SLOW)
    await overlay.snap(`${game} toolkit card, clickable lines`)
    await line.click()
    const head = overlay.widget('settings').locator('[data-page-head]')
    await expect(head).toBeVisible(SLOW)
    await expect(head).toContainText('Hotkeys')

    // The hint under the lines goes to the same page.
    // Settings closed first (v-show keeps it in the page), so only the hint can reopen it.
    await overlay.widget('settings').getByTitle('Close').first().click()
    await expect(head).toBeHidden(SLOW)
    await expect(async () => {
      await overlay.hoverDockIcon('toolkit')
      await expect(overlay.page.getByRole('button', { name: /Settings › Hotkeys/ })).toBeVisible({ timeout: 2000 })
    }).toPass(SLOW)
    await overlay.page.getByRole('button', { name: /Settings › Hotkeys/ }).click()
    await expect(head).toBeVisible(SLOW)
    await expect(head).toContainText('Hotkeys')
    expect(overlay.errors).toEqual([])
  })
}
