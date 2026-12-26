// Ctrl+Space on a PoE 2 zone: "Open Campaign" opens the campaign's page in
// Settings, as the tool has no window of its own.
import { test, expect } from './harness'

for (const placed of [true, false]) {
  test(`PoE 2: Open Campaign on a zone opens its Settings page${placed ? '' : ', with Campaign never placed'}`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 1920, height: 1080 })
    await overlay.boot({ game: 'poe2', widgets: placed ? [{ wmType: 'woke-campaign' }] : [] })
    const panel = overlay.widget('woke-search')
    const box = panel.getByRole('textbox', { name: 'Search', exact: true })
    await expect(async () => {
      if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
      await expect(box).toBeFocused({ timeout: 1000 })
    }).toPass({ timeout: 15_000 })
    const open = panel.getByRole('button', { name: 'Open Campaign' }).first()
    await expect(async () => {
      await box.fill('clearfell')
      await expect(open).toBeVisible({ timeout: 1000 })
    }).toPass({ timeout: 20_000 })
    await overlay.snap('poe2 zone card')
    await open.click()
    await expect(overlay.widget('settings').getByText('Next steps for your act, and act splits').first()).toBeVisible()
    if (placed) await expect(overlay.widget('settings').getByText('Finished steps on the card')).toBeVisible()
    await overlay.snap('poe2 open campaign')
  })
}

// Campaign adds the Run timer by itself. When the timer's code came in after
// the search was opened, the timer showing itself closed the search.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the Run timer Campaign adds doesn't close a search opened before it loaded`, async ({ overlay }) => {
    let release = () => {}
    const held = new Promise<void>(resolve => { release = resolve })
    let asked = false
    await overlay.page.route(/\/WidgetRunTimer-[^/]*\.js/, async route => { asked = true; await held; await route.fallback() })
    await overlay.boot({ game, widgets: [{ wmType: 'woke-campaign' }] })
    const box = overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })
    await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused()
    await expect.poll(() => asked).toBe(true)
    release()
    // Loaded: it gives itself a name and a place.
    await expect.poll(() => overlay.app.readConfig()?.widgets.find((w: { wmType: string }) => w.wmType === 'woke-run-timer')?.wmTitle).toBe('Run timer')
    await expect(box).toBeFocused()
  })
}
