// The loot filter editor on our own filter, saved into a temp filter folder.
// The dock card and icon, the way back from a rule, and window sizes.
import fs from 'fs'
import path from 'path'
import { test, expect, tempDir } from './harness'
import { filterFolder, lootFilter, openEditor, ORPHAN_EDIT, buildGap } from './loot-filter-kit'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

test('dock card: its button goes straight to the notice\'s tab, without the overlay key', async ({ overlay, fakeApp }) => {
  test.slow()
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), edits: ORPHAN_EDIT }] })
  const page = overlay.page
  fakeApp.focusGame(true)
  const review = page.getByRole('button', { name: 'Fix it' })
  await expect(async () => {
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(review).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  await overlay.snap('loot filter card with its button')
  const box = (await review.boundingBox())!
  await overlay.moveMouse(Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2))
  await review.click()
  await expect(page.getByRole('tab', { name: /^History/ })).toHaveAttribute('aria-selected', 'true', { timeout: 5000 })
  await expect.poll(() => fakeApp.game.focused).toBe(false)
  await expect(review).toHaveCount(0)
  fakeApp.focusGame(true) // Tests in a file share the fake game.
})


test('dock icon: a click goes straight to the first notice\'s tab', async ({ overlay, fakeApp }) => {
  test.slow()
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), edits: ORPHAN_EDIT }] })
  const page = overlay.page
  fakeApp.focusGame(true)
  await expect(async () => {
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Fix it' })).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  await overlay.moveMouse(300, 500)
  await overlay.restAndClickDockIcon('loot-filter')
  await expect(page.getByRole('tab', { name: /^History/ })).toHaveAttribute('aria-selected', 'true', { timeout: 5000 })
  await expect.poll(() => fakeApp.game.focused).toBe(false)
  fakeApp.focusGame(true) // Tests in a file share the fake game.
})


test('dock card: click or scroll a strictness, then reload from there', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [lootFilter(folder, 2)] })
  const page = overlay.page
  fakeApp.focusGame(true)
  const level = (name: string) => page.getByRole('button', { name, exact: true })
  // The game starts on another filter (a note), so the icon is up while you play;
  // the end of this test shows it going once that's settled. With the overlay
  // open it's there for the picker, never with the strictness on it.
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(overlay.dockIcon('loot-filter')).toBeVisible({ timeout: 20_000 })
  await expect(overlay.dockIcon('loot-filter')).not.toContainText('SS')
  await expect(async () => {
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(level('Strict')).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  const out = path.join(folder, 'NeverSink (woke).filter')
  const saved = () => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''

  // Each map band of auto's ladder sits under the strictness it picks.
  for (const [band, name] of [['Acts', 'Regular'], ['T11-T15', 'Strict'], ['T16+', 'Very strict']]) {
    const b = (await page.getByText(band, { exact: true }).last().boundingBox())!
    const l = (await level(name).boundingBox())!
    expect(Math.abs((b.x + b.width / 2) - (l.x + l.width / 2))).toBeLessThan(3)
  }

  // A click saves, pauses auto and leaves the reload to you.
  await level('Strict').click()
  await expect(level('Strict')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.getByText('auto paused')).toBeVisible()
  await expect(page.getByRole('button', { name: 'Reload now' }).last()).toBeVisible()
  await expect.poll(() => /STRICT/i.test(saved())).toBe(true)
  await overlay.snap('dock card with a level picked')
  expect(fakeApp.game.chat).toEqual([])

  // Scrolling steps at once and saves once, when it stops.
  await level('Strict').hover()
  await page.mouse.wheel(0, 100)
  await expect(level('Very strict')).toHaveAttribute('aria-pressed', 'true')
  await page.waitForTimeout(100)
  await page.mouse.wheel(0, 100)
  await expect(level('Uber strict')).toHaveAttribute('aria-pressed', 'true')
  // The file with that level, not just a newer one: "Reload now" pressed before
  // it's written leaves a reload waiting, rightly.
  await expect.poll(() => saved().includes('own loot filter, Uber strict,'), { timeout: 10_000 }).toBe(true)
  expect(fakeApp.game.chat).toEqual([])

  await page.getByRole('button', { name: 'Reload now' }).last().click()
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])

  // The reload hands the game focus back: open the card again.
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(async () => {
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Back to auto' })).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await page.getByRole('button', { name: 'Back to auto' }).click()
  await expect(page.getByRole('button', { name: 'Back to auto' })).toHaveCount(0)

  // Reloaded, back in the game: no Reload left, and never the strictness. (The
  // icon may stay for a note, such as the fake league having no prices.)
  await overlay.moveMouse(300, 500)
  fakeApp.focusGame(true)
  await expect(overlay.dockIcon('loot-filter').filter({ hasText: 'Reload' })).toHaveCount(0, { timeout: 10_000 })
  await expect(overlay.dockIcon('loot-filter').filter({ hasText: 'U' })).toHaveCount(0)
})

test('a short panel scrolls its columns: nothing runs under the footer', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  // The last row of the Loot tab's list.
  const field = page.locator('[data-currency-cat]').last()
  await expect(field).toBeVisible()
  const save = page.getByRole('button', { name: /Save \+ reload/ })
  for (const height of [320, 450, 560]) {
    await field.evaluate((el, h) => { const p = el.closest('.w-surface') as HTMLElement; p.style.height = `${h}px`; p.style.maxHeight = `${h}px` }, height)
    await field.scrollIntoViewIfNeeded()
    const box = (await field.boundingBox())!
    const footer = (await save.boundingBox())!
    expect(box.y + Math.min(box.height, 24), `height ${height}`).toBeLessThanOrEqual(footer.y)
    const onTop = await field.evaluate((el) => { const r = el.getBoundingClientRect(); return el.contains(document.elementFromPoint(r.left + r.width / 2, r.top + 12)) })
    expect(onTop, `height ${height}`).toBe(true)
  }

})


test('a save nobody asked to reload waits on the dock icon, and one key sends it once', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [lootFilter(folder, 2)] })
  const page = overlay.page
  // With nothing to tell, the icon is there while the overlay is open.
  fakeApp.focusGame(true)
  await overlay.pressHotkey(overlay.config.overlayKey)
  // A Strictness picked on the dock card saves without asking the game to reload.
  await expect(async () => {
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Strict', exact: true })).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await page.getByRole('button', { name: 'Strict', exact: true }).click()
  await expect.poll(() => fs.existsSync(path.join(folder, 'NeverSink (woke).filter'))).toBe(true)
  expect(fakeApp.game.chat).toEqual([])

  // Back in the game: nothing has been typed, and the icon says what's waiting.
  fakeApp.focusGame(true)
  await expect(overlay.dockIcon('loot-filter')).toContainText('Reload')
  await expect(async () => {
    // Off and back on: the card opens on arriving, not on a mouse already there.
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Reload now' }).last()).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(page.getByText('The game still uses your old filter.')).toBeVisible()
  await overlay.snap('reload waiting on the dock card')
  await overlay.moveMouse(300, 500)
  await page.waitForTimeout(100)
  expect(fakeApp.game.chat).toEqual([])

  await overlay.pressHotkey('Ctrl + Alt + F')
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
  await expect(overlay.dockIcon('loot-filter').filter({ hasText: 'Reload' })).toHaveCount(0)
})


test('back from a rule returns to the same pile, by button and by the mouse back button', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Preview' }).click()
  await page.getByRole('button', { name: 'Real pile' }).click()
  await page.locator('[data-preview-area]').click()
  await page.getByRole('menuitemcheckbox', { name: 'Acts', exact: true }).click()
  await page.getByRole('button', { name: 'Reroll' }).click()
  await page.getByRole('button', { name: 'Reroll' }).click()
  const labels = page.locator('[class*="_drop_"]')
  await expect(labels.first()).toBeVisible()
  const ruled = page.locator('[class*="_drop_"]:not([title*="no rule"])')
  const pile = async () => await labels.evaluateAll(els => els.map(e => e.getAttribute('title') + e.textContent).join('|'))
  const before = await pile()
  // Hidden items are on by default, so the whole pile is there.
  expect(await labels.count()).toBe(40)

  const backButton = page.locator('[data-back-link]', { hasText: 'Preview' })
  await ruled.first().dispatchEvent('click')
  await expect(backButton).toBeVisible()
  await expect(page.getByRole('tab', { name: 'Preview' })).toHaveAttribute('aria-selected', 'false')
  await backButton.click()
  await expect(labels.first()).toBeVisible()
  expect(await pile()).toBe(before)
  await expect(backButton).toHaveCount(0)

  await ruled.first().dispatchEvent('click')
  await expect(backButton).toBeVisible()
  await page.getByRole('tab', { name: /^Loot/ }).dispatchEvent('mouseup', { button: 3, bubbles: true })
  await expect(labels.first()).toBeVisible()
  expect(await pile()).toBe(before)
})

// A window made taller than a tab's usual height: the tab's list fills it, no
// blank band under it. A window never resized keeps a short tab short.
test('a taller window: the list fills it to the bottom', async ({ overlay, fakeApp }) => {
  // 700px fits any test screen and is well over a tab's own 36rem.
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), wokeSizes: { main: { h: 700 } } } as never] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^History/ }).click()
  await expect.poll(() => buildGap(page)).toBeLessThan(4)
})


test('a window never resized keeps a short tab short', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [lootFilter(filterFolder())] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^History/ }).click()
  await expect(page.locator('[data-filter-history-tab]')).toBeVisible()
  expect(await buildGap(page)).toBeLessThan(4)
  const panel = (await page.locator('[data-w-panel]').filter({ has: page.locator('[data-filter-history-tab]') }).first().boundingBox())!
  // Its own rows' height, not stretched to the window's 85vh.
  const vh = page.viewportSize()!.height
  expect(panel.height).toBeLessThan(vh * 0.85 - 40)
})
