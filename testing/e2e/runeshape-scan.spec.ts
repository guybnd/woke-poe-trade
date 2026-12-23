// Expedition Solver (PoE 2, OCR): Alt+Q turns Expedition mode on, Alt+V reads the screen once; the Combinations
// panel's gilded runes get marked (Power, worth carrying, starred), Alt+G
// over one marks it carried, and the Uncharted Waters panel gets tier chips.
// PoE 1 has no such panels: the tool and its keys aren't there.
import { test, expect, haveOcr } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')

// The mode on its own key here (Ctrl + Alt + Q; no key by default), the read on Alt + Q.
const WIDGET = { wmType: 'woke-runeshape-scan', wmWants: 'show', wmFlags: ['invisible-on-blur'], hotkey: 'Ctrl + Alt + Q', scanHotkey: 'Alt + Q', keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G' }

test('PoE 2: gilded runes get marked, the carry key slashes one, rumours get tiers', async ({ overlay }) => {
  // poe.ninja's real PoE 2 replies: each Divine Orb reward gets its price.
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  // A 1080p window with the Combinations panel open (RuneTracker's capture):
  // four Divine Orb rows, Power gilded in each; the top one is cut off.
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.moveMouse(1400, 900)
  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(overlay.dockIcon('runeshape-scan')).toBeVisible({ timeout: 10_000 })

  const marks = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune]')
  await expect(marks.filter({ has: overlay.page.locator('.fa-star') })).toHaveCount(1, { timeout: 20_000 })
  // Three whole rows; the clipped top row may name its Power by glyph too.
  const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
  await expect.poll(async () => await power.count()).toBeGreaterThanOrEqual(3)
  const powers = await power.count()
  await expect(overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"][data-mark="valuable"]')).toHaveCount(powers)
  // Every Divine Orb reward priced (poe.ninja's chip before its name).
  const prices = overlay.page.locator('[data-testid="runeshape-price"]')
  await expect.poll(async () => await prices.count()).toBeGreaterThanOrEqual(3)
  await expect(overlay.page.locator('[data-testid="runeshape-price"][data-priced="false"]')).toHaveCount(0, { timeout: 15_000 })
  // Whole divines read as divines: "1x Divine Orb" once showed "404" exalts.
  await expect(prices.filter({ hasText: /\b40\d\b/ })).toHaveCount(0)
  // 10x, 3x, 2x and 1x Divine Orb: the 10x row alone is outlined, its chip lit.
  await expect(overlay.page.locator('[data-testid="runeshape-best"]')).toHaveCount(1)
  await expect(overlay.page.locator('[data-testid="runeshape-price"][data-best="true"]')).toContainText('10')
  await overlay.snap('runeshape combinations marks')

  // The carry key over a Power rune: every Power is carried now (slashed).
  const box = await overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]').last().boundingBox()
  await overlay.moveMouse(Math.round(box!.x + box!.width / 2), Math.round(box!.y + box!.height / 2))
  await overlay.pressHotkey('Alt + G')
  const carried = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"][data-mark="carried"]')
  await expect(carried).toHaveCount(powers)
  // A right-click on it in the game: not carried after all; again: carried.
  const [cx, cy] = [Math.round(box!.x + box!.width / 2), Math.round(box!.y + box!.height / 2)]
  overlay.app.pressMouse(cx, cy, 2)
  overlay.app.releaseMouse(2)
  await expect(carried).toHaveCount(0)
  overlay.app.pressMouse(cx, cy, 2)
  overlay.app.releaseMouse(2)
  await expect(carried).toHaveCount(powers)
  // In the window's rune grid: Power's icon, its name in the hover.
  await expect(overlay.widget('woke-runeshape-scan').locator('[data-testid="runeshape-carried"] [data-rune-name="Power"]')).toHaveCount(1)

  // Uncharted Waters: three rumours, Cold as ice (A+) starred.
  await overlay.showScreen('screens/runeshape-rumours.png')
  const rumours = overlay.page.locator('[data-testid="runeshape-rumours"]')
  await expect(rumours).toContainText('A+', { timeout: 20_000 })
  await expect(rumours).toContainText('Frigid Bluffs')
  await expect(rumours.locator('.fa-star')).toHaveCount(1)
  await overlay.snap('runeshape rumour tiers')

  // A charted island's tooltip: its map's name says which rumour it was.
  await overlay.showScreen('screens/runeshape-map-tooltip.png')
  await overlay.moveMouse(1010, 250)
  await expect(overlay.page.locator('[data-testid="runeshape-map-tip"]')).toContainText("It's Dry At Least", { timeout: 20_000 })
  // Right of the tooltip, clear of the cursor over the island.
  const tip = (await overlay.page.locator('[data-testid="runeshape-map-tip"] > div').boundingBox())!
  expect(tip.x).toBeGreaterThan(1010 + 40)
  await overlay.snap('runeshape charted island')

  // A new run forgets the carried runes.
  await overlay.pressHotkey('Ctrl + Alt + G')
  await expect(overlay.widget('woke-runeshape-scan').locator('[data-rune-name="Power"]')).toHaveCount(0)

  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(rumours).toHaveCount(0)
  await expect(overlay.page.locator('[data-testid="runeshape-map-tip"]')).toHaveCount(0)
})

test('PoE 2: the best-paying reward is outlined green, its chip lit; chips read at 1440p', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  // RuneTracker's 1440p capture: Greater Regal, Chaos and Exalted Orb rows.
  await overlay.showScreen('screens/runeshape-combos-1440p-orbs.png')
  await overlay.moveMouse(2000, 1200)
  await overlay.pressHotkey('Ctrl + Alt + Q')
  const { page } = overlay
  const prices = page.locator('[data-testid="runeshape-price"][data-priced="true"]')
  await expect.poll(async () => await prices.count(), { timeout: 20_000 }).toBeGreaterThanOrEqual(3)
  const best = page.locator('[data-testid="runeshape-price"][data-best="true"]')
  await expect(best.first()).toBeVisible({ timeout: 15_000 })
  await expect(page.locator('[data-testid="runeshape-best"]')).toHaveCount(await best.count())
  // Not every row: the outline picks out the best one(s).
  expect(await best.count()).toBeLessThan(await prices.count())
  // Big enough to read at a glance: at least 14px text.
  const px = await prices.first().evaluate(el => parseFloat(getComputedStyle(el).fontSize))
  expect(px).toBeGreaterThanOrEqual(14)
  // One column right of the rows: every chip starts at the same x, past the
  // outlined reward text.
  const lefts = await prices.evaluateAll(els => els.map(e => Math.round(e.getBoundingClientRect().left)))
  expect(Math.max(...lefts) - Math.min(...lefts)).toBeLessThanOrEqual(1)
  const outline = (await page.locator('[data-testid="runeshape-best"]').first().boundingBox())!
  expect(lefts[0]).toBeGreaterThanOrEqual(Math.round(outline.x + outline.width))
  await overlay.snap('runeshape best reward')
})

test('PoE 2: the Area chip shows the box at the built-in place; a moved box is saved, Automatic undoes it', async ({ overlay }) => {
  // The panel takes clicks with the overlay open.
  const { overlayKey } = await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET], overlayActive: true })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  const { page } = overlay
  await overlay.widget('woke-runeshape-scan').getByTestId('runeshape-area-open').click()
  const box = page.locator('[data-testid="runeshape-area-box"]')
  await expect(box).toBeVisible()
  // The built-in place at 1080p: the left of the screen, under the top bar.
  const vw = page.viewportSize()!.width
  const at = (await box.boundingBox())!
  expect(at.x / vw).toBeLessThan(0.1)
  await overlay.snap('runeshape scan area setup')

  // Drag it right by a quarter of the screen and save.
  const from = { x: at.x + at.width / 2, y: at.y + at.height / 2 }
  await page.mouse.move(from.x, from.y)
  await page.mouse.down()
  await page.mouse.move(from.x + vw / 4, from.y, { steps: 5 })
  await page.mouse.up()
  await page.locator('[data-testid="runeshape-area-save"]').click()
  await expect(box).toHaveCount(0)
  await expect.poll(() => overlay.savedWidget('woke-runeshape-scan')?.area?.x ?? 0).toBeGreaterThan(0.2)
  await expect(overlay.widget('woke-runeshape-scan')).toContainText('Area: set')

  // Back to the game; the panel isn't under the moved box: nothing is marked.
  overlay.app.focusGame(true)
  await overlay.moveMouse(1400, 900)
  await overlay.pressHotkey('Ctrl + Alt + Q')
  const marks = page.locator('[data-testid="runeshape-marks"] [data-rune]')
  await page.waitForTimeout(3000)
  await expect(marks).toHaveCount(0)

  // Automatic again: the built-in place reads the panel.
  await overlay.pressHotkey(overlayKey)
  await overlay.widget('woke-runeshape-scan').getByTestId('runeshape-area-open').click()
  await page.getByRole('button', { name: 'Automatic' }).click()
  await expect.poll(() => overlay.savedWidget('woke-runeshape-scan')?.area ?? null).toBeNull()
  // Going back to the game with the box up puts it away: it never sits there.
  await overlay.widget('woke-runeshape-scan').getByTestId('runeshape-area-open').click()
  await expect(box).toBeVisible()
  overlay.app.focusGame(true)
  await expect(box).toHaveCount(0)
  await overlay.pressHotkey('Alt + Q')
  await expect(page.locator('[data-testid="runeshape-marks"] [data-rune="power"]').first()).toBeVisible({ timeout: 20_000 })
})

test('PoE 2: Alt + Q reads the panel once; a click in the game puts it away', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.moveMouse(1400, 900)
  await overlay.pressHotkey('Alt + Q')
  const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
  await expect(power.first()).toBeVisible({ timeout: 20_000 })
  await expect(overlay.page.locator('[data-testid="runeshape-price"]').first()).toBeVisible()
  // A click in the game: the marks go and the scan stops.
  overlay.app.pressMouse(1400, 900, 1)
  overlay.app.releaseMouse(1)
  await expect(power).toHaveCount(0, { timeout: 10_000 })
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'false', { timeout: 10_000 })
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-read')).toHaveAttribute('aria-pressed', 'false')
})

test('PoE 2: once Expedition mode was on, its icon stays; a click turns it off and on', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.moveMouse(1400, 900)
  const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
  // Never turned on yet: no icon in the row.
  await expect(overlay.dockIcon('runeshape-scan')).toHaveCount(0)
  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(power.first()).toBeVisible({ timeout: 20_000 })
  // A click on the icon: off, and the icon stays.
  await overlay.restAndClickDockIcon('runeshape-scan')
  await expect(power).toHaveCount(0, { timeout: 10_000 })
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'false', { timeout: 10_000 })
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-read')).toHaveAttribute('aria-pressed', 'false')
  await expect(overlay.dockIcon('runeshape-scan')).toBeVisible()
  // Another: on again, and it keeps watching.
  await overlay.restAndClickDockIcon('runeshape-scan')
  await expect(power.first()).toBeVisible({ timeout: 20_000 })
  await overlay.page.waitForTimeout(4000)
  await expect(power.first()).toBeVisible()
  // A click the game got too, walking off the icon: it keeps watching.
  await overlay.clickDockIconAndLeave('runeshape-scan')
  overlay.app.releaseMouse()
  await overlay.page.waitForTimeout(800)
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'true')
  // Off again: main's scanner outlives the page, and the next test starts from off.
  await overlay.restAndClickDockIcon('runeshape-scan')
  await expect(power).toHaveCount(0, { timeout: 10_000 })
})

test('PoE 2: Alt + Q, then Expedition mode: a click in the game no longer stops it', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.moveMouse(1400, 900)
  await overlay.pressHotkey('Alt + Q')
  const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
  await expect(power.first()).toBeVisible({ timeout: 20_000 })
  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(overlay.dockIcon('runeshape-scan')).toBeVisible({ timeout: 10_000 })
  // Closing the panel with a click: still watching.
  overlay.app.pressMouse(1400, 900, 1)
  overlay.app.releaseMouse(1)
  await overlay.page.waitForTimeout(2000)
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'true')
  await expect(power.first()).toBeVisible()
  // Off again: main's scanner outlives the page.
  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(power).toHaveCount(0, { timeout: 10_000 })
})

test('PoE 2: Esc takes the marks down at once; a panel still open shows them again', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.moveMouse(1400, 900)
  await overlay.pressHotkey('Ctrl + Alt + Q')
  const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
  await expect(power.first()).toBeVisible({ timeout: 20_000 })
  // The gap before the panel (still on screen here) is read again is short, so
  // the page watches every change to the marks, set up before Esc is pressed.
  // (A poll started alongside the key could miss the whole gap when the page
  // was slow to set it up.)
  await overlay.page.evaluate(() => {
    const w = window as unknown as { __marksGone?: Promise<void> }
    const left = () => document.querySelectorAll('[data-testid="runeshape-marks"] [data-rune="power"]').length
    w.__marksGone = new Promise<void>(resolve => {
      const watch = new MutationObserver(() => { if (left() === 0) { watch.disconnect(); resolve() } })
      watch.observe(document.body, { childList: true, subtree: true })
    })
  })
  overlay.app.pressKey('Escape')
  await overlay.page.evaluate(() => Promise.race([
    (window as unknown as { __marksGone?: Promise<void> }).__marksGone ?? Promise.reject(new Error('the page lost its watch on the marks')),
    new Promise((_resolve, reject) => setTimeout(() => reject(new Error('the marks were still up 5 s after Esc')), 5000))
  ]))
  await expect(power.first()).toBeVisible({ timeout: 10_000 })
  // A left click in the game: it looks again soon, and keeps watching.
  overlay.app.pressMouse(1400, 900, 1)
  overlay.app.releaseMouse(1)
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'true')
  await expect(power.first()).toBeVisible()
  // Off again: main's scanner outlives the page.
  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(power).toHaveCount(0, { timeout: 10_000 })
})

// Guy's report: Start on the panel (now its Watch tile), a rune panel is marked, a click in the
// game (outside it, or picking a row) closes it, and the scan stopped: the
// button's click event was taken as "read once".
test('PoE 2: the panel\'s Watch tile is Expedition mode: a click in the game doesn\'t stop it', async ({ overlay }) => {
  await routePoe2(overlay)
  // The panel takes clicks with the overlay open.
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET], overlayActive: true })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.moveMouse(1400, 900)
  await overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch').click()
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  overlay.app.focusGame(true)
  const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
  await expect(power.first()).toBeVisible({ timeout: 20_000 })
  // A click in the game: it keeps watching, and the panel is marked again.
  overlay.app.pressMouse(1400, 900, 1)
  overlay.app.releaseMouse(1)
  await overlay.page.waitForTimeout(2000)
  await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'true')
  await expect(power.first()).toBeVisible()
  // Off again: main's scanner outlives the page.
  await overlay.pressHotkey('Ctrl + Alt + Q')
  await expect(power).toHaveCount(0, { timeout: 10_000 })
})

// Expedition mode on, a rune panel is marked, the panel closes,
// and the next panel gets nothing. Closed by Esc and by a click, onto the
// Expedition screen (an island tooltip) and onto a screen with nothing on it.
for (const how of ['Esc', 'click'] as const) {
  for (const between of ['screens/runeshape-map-tooltip.png', 'screens/atlas-tree-planner.png']) {
    test(`PoE 2: Expedition mode keeps marking the next panel after one is closed (${how}, then ${between.replace(/^screens\/|\.png$/g, '')})`, async ({ overlay }) => {
      await routePoe2(overlay)
      await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
      await overlay.showScreen('screens/runeshape-combos-1080p.png')
      await overlay.moveMouse(1400, 900)
      await overlay.pressHotkey('Ctrl + Alt + Q')
      const power = overlay.page.locator('[data-testid="runeshape-marks"] [data-rune="power"]')
      await expect(power.first()).toBeVisible({ timeout: 20_000 })
      // The panel closes.
      if (how === 'Esc') overlay.app.pressKey('Escape')
      else { overlay.app.pressMouse(1400, 900, 1); overlay.app.releaseMouse(1) }
      await overlay.showScreen(between)
      await expect(power).toHaveCount(0, { timeout: 10_000 })
      await overlay.page.waitForTimeout(2000)
      await expect(overlay.widget('woke-runeshape-scan').getByTestId('runeshape-tile-watch')).toHaveAttribute('aria-pressed', 'true')
      // A panel again: marked again.
      await overlay.showScreen('screens/runeshape-combos-1080p.png')
      await expect(power.first()).toBeVisible({ timeout: 10_000 })
      // Off again: main's scanner outlives the page.
      await overlay.pressHotkey('Ctrl + Alt + Q')
      await expect(power).toHaveCount(0, { timeout: 10_000 })
    })
  }
}

test('PoE 1: no Expedition Solver, and its key does nothing', async ({ overlay }) => {
  await overlay.boot({ widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  await overlay.pressHotkey('Alt + Q').catch(() => {})
  await overlay.page.waitForTimeout(1500)
  await expect(overlay.widget('woke-runeshape-scan')).toHaveCount(0)
  await expect(overlay.dockIcon('runeshape-scan')).toHaveCount(0)
  await expect(overlay.page.locator('[data-testid="runeshape-marks"]')).toHaveCount(0)
})
