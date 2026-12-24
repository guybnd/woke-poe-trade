// Every tool in Ctrl+Space opens its window, in both games, and Campaign, an
// icon over the game with no window, opens its page in Settings.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'
import { MODULES } from './woke-modules'

/** From the game, where the key opens it; the first time also waits for its code. */
async function palette (overlay: Overlay) {
  const box = overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!overlay.app.registeredHotkeys().includes('Ctrl+Space')) {
      overlay.app.focusGame(true)
      await expect.poll(() => overlay.app.registeredHotkeys()).toContain('Ctrl+Space')
      await overlay.page.waitForTimeout(300)
    }
    // The key also shuts it.
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 3000 })
    await overlay.page.waitForTimeout(150)
    await expect(box).toBeFocused({ timeout: 100 })
  }).toPass({ timeout: 30_000 })
  return box
}
const drawnNow = (overlay: Overlay, type: string) => overlay.widget(type).evaluateAll(all => all.some(w => [...w.querySelectorAll('*')].some(e => e.getBoundingClientRect().width > 60 && e.checkVisibility({ visibilityProperty: true }))))
/** Something of its window is on screen: its outer element has no size of its own. */
const drawn = (overlay: Overlay, type: string) => overlay.page.waitForFunction(t => {
  const w = document.querySelector<HTMLElement>(`#overlay-window > [data-wm-type="${t}"]`)
  return !!w && [...w.querySelectorAll('*')].some(e => { const b = e.getBoundingClientRect(); return b.width > 60 && b.height > 20 && e.checkVisibility({ visibilityProperty: true }) })
}, type, { timeout: 8000, polling: 100 }).then(() => true, () => false)
const named = (name: string) => new RegExp(`^\\s*${name}\\s*Tool\\s*$`)
const page = (overlay: Overlay) => overlay.widget('settings').getByText('Campaign & run timer').first()

// Where the window's own title differs from its name in Settings.
const ROW_NAMES: Record<string, string> = { 'woke-loot-filter': 'Loot filter', 'woke-lab': 'Labyrinth', 'woke-challenges': 'Challenges', 'woke-wickerman': 'Wickerman' }
const toolsOf = (game: 'poe1' | 'poe2') => MODULES
  .filter(m => (m.games ?? ['poe1']).includes(game)).flatMap(m => m.widgetTypes.map(type => ({ type, name: ROW_NAMES[type] ?? m.name })))
  .filter(t => t.type !== 'woke-campaign')
for (const game of ['poe1', 'poe2'] as const) {
  test(`every tool in Ctrl + Space opens (${game})`, async ({ overlay }) => {
    test.slow()
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({
      game,
      patch: c => {
        if (game === 'poe2') poe2League(c)
        let id = Math.max(...c.widgets.map((w: { wmId: number }) => w.wmId))
        // The other game's too, as a settings file from before can hold.
        for (const { type } of [...toolsOf('poe1'), ...toolsOf('poe2')]) {
          const has = c.widgets.find((w: { wmType: string }) => w.wmType === type)
          if (has) has.wmWants = 'hide'
          else c.widgets.push({ wmId: ++id, wmType: type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
        }
      }
    })
    const rows = overlay.widget('woke-search').locator('button').filter({ hasText: /Tool$/ })
    const missing: string[] = []
    const own = toolsOf(game)
    for (const { type, name } of own) {
      const box = await palette(overlay)
      await box.fill(name, { timeout: 5000 })
      const row = rows.filter({ hasText: named(name) }).first()
      if (!await row.waitFor({ timeout: 4000 }).then(() => true, () => false)) { missing.push(`${type}: no row`); continue }
      if (await drawnNow(overlay, type)) missing.push(`${type}: there before it was opened`)
      await row.click()
      await box.press('Enter')
      // The native app draws the loot filter itself.
      if (process.env.WOKE_NATIVE_HOST && type === 'woke-loot-filter') continue
      if (!await drawn(overlay, type)) missing.push(`${type}: no window`)
    }
    expect(missing).toEqual([])
    // The other game's tools aren't there, whatever the settings hold.
    const others = toolsOf(game === 'poe1' ? 'poe2' : 'poe1').filter(t => !own.some(o => o.type === t.type))
    expect(others.length).toBeGreaterThan(0)
    for (const { name } of others) {
      const box = await palette(overlay)
      await box.fill('market')
      await expect(rows.filter({ hasText: named('Market') })).toHaveCount(1)
      await box.fill(name)
      await expect(rows.filter({ hasText: named('Market') })).toHaveCount(0)
      await expect(rows.filter({ hasText: named(name) }), name).toHaveCount(0)
    }
    // Campaign isn't one of them: it has no window.
    await (await palette(overlay)).fill('campaign')
    await expect(rows.filter({ hasText: named('Campaign') })).toHaveCount(0)
  })
}
test('PoE 2: Open Campaign on a zone in Ctrl + Space opens its settings', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-campaign', wmWants: 'hide', wmFlags: ['uninitialized'] }] })
  const box = await palette(overlay)
  const zone = overlay.widget('woke-search').getByRole('button', { name: /Clearfell/ }).first()
  await expect(async () => {
    await box.fill('')
    await box.fill('clearfell')
    await expect(zone).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 15_000 })
  await zone.click()
  await overlay.widget('woke-search').getByRole('button', { name: 'Open Campaign' }).click()
  await expect(page(overlay)).toBeVisible()
})
