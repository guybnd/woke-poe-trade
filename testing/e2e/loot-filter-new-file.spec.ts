// The first save of a filter while the game runs (Guy, 2026-12-23): the game
// can't load a file it hasn't listed, so a pop-up gives the steps in its
// options. It shows at each save until "I've done it", which loads the filter.
import fs from 'fs'
import path from 'path'
import { test, expect, tempDir } from './harness'
import type { FakeApp, Overlay } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const widget = () => ({ ...lootFilter(tempDir('woke-filters-')), sourceName: '', ownBase: true, reloadWhenSafe: false })

async function firstSave (overlay: Overlay, fakeApp: FakeApp, game: string) {
  // The window's buttons wait for the filter to be built.
  fakeApp.newFilterFiles = true
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const save = page.getByRole('button', { name: /Save \+ reload/ })
  await expect(save).toBeEnabled({ timeout: 20_000 })
  await save.click()
  const popup = page.locator('[data-filter-new-popup]')
  await expect(popup).toBeVisible({ timeout: 20_000 })
  await expect(popup).toContainText(`${game} can't see a new filter`)
  await expect(popup.getByRole('listitem')).toHaveText(['In game, open Options and go to the Game tab.', 'Next to Item Filter, press Reload.', 'Pick Loot filter (woke) in that list.'])
  await expect(popup).toContainText('Finish this in game')
  // The line beside Save says it whole, with Undo showing too (PoE 2 cut it off).
  const foot = page.locator('[data-filter-foot]')
  await expect(foot).toHaveText(/Loot filter \(woke\)\.filter\s*· not in game yet/)
  expect(await foot.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0)
  await overlay.snap('first save pop-up')

  // Later: gone until the next save. Nothing typed in the game.
  await popup.getByRole('button', { name: 'Later' }).click()
  await expect(popup).toHaveCount(0)
  await save.click()
  await expect(popup).toBeVisible()
  expect(fakeApp.game.chat).toEqual([])

  // Off to the game's options and back: it's still there to answer.
  fakeApp.focusGame(true)
  await expect(popup).toHaveCount(0)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await popup.getByRole('button', { name: 'I\'ve done it' }).click()
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter Loot filter (woke)'])
  await expect(popup).toHaveCount(0)
}

test('PoE 1: the first save says how to reload the game\'s filter list', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [widget()] })
  await firstSave(overlay, fakeApp, 'Path of Exile')
})

test('PoE 2: the first save says how to reload the game\'s filter list', async ({ overlay, fakeApp }) => {
  // PoE 2 has its own settings, on the game's own folder: there while it runs.
  const folder = path.join(fakeApp.opts.userData, 'Documents', 'My Games', 'Path of Exile 2')
  fs.rmSync(folder, { recursive: true, force: true })
  fs.mkdirSync(folder, { recursive: true })
  try {
    await routePoe2(overlay)
    await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
    await firstSave(overlay, fakeApp, 'Path of Exile 2')
  } finally {
    fs.rmSync(folder, { recursive: true, force: true })
  }
})
