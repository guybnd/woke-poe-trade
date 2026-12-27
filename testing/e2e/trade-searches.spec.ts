// Saved trade searches: the price check's save box and the folder window.
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const url = (id: string, live = false) => `https://www.pathofexile.com/trade/search/Standard/${id}${live ? '/live' : ''}`
const DAY = 86_400_000

test('the save box offers the item as the name and saves into a folder', async ({ overlay }) => {
  await overlay.boot({ widgets: [{ wmType: 'woke-trade-searches' }] })
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  // Its title and icon change once saved, so find it by either icon.
  const save = panel.locator('button').filter({ has: overlay.page.locator('i.fa-bookmark, i.fa-check') }).first()
  await expect(save).toBeVisible({ timeout: 15_000 })
  await save.click()

  const box = overlay.page.locator('form').filter({ has: overlay.page.getByRole('textbox', { name: 'Name' }) })
  await expect(box).toBeVisible()
  const name = box.locator('input').first()
  await expect(name).toBeFocused()
  const proposed = await name.inputValue()
  expect(proposed).not.toBe('Saved search')
  expect(proposed.length).toBeGreaterThan(3)
  // ts-save: folders are chips; New types a new one. No system dropdowns.
  await expect(box.locator('select, datalist')).toHaveCount(0)
  await expect(box.locator('[data-folder="Saved from price check"]')).toHaveAttribute('aria-pressed', 'true')
  await box.locator('[data-qa="save-folder-new"]').click()
  await expect(box.locator('[data-qa="save-search-folder"]')).toBeFocused()
  await box.locator('[data-qa="save-search-folder"]').fill('Rings to flip')
  await expect(box.getByRole('button', { name: /^Save\b/ }).locator('kbd')).toHaveText('Enter')
  await overlay.snap('save box')
  await name.press('Enter')
  await expect(box).toHaveCount(0)
  await expect(save.locator('i')).toHaveClass(/fa-check/)

  // Saved already: the box says so and keeps the name.
  await expect(save.locator('i')).toHaveClass(/fa-bookmark/, { timeout: 3000 })
  await save.click()
  // What saving will do is a chip; its sentence is the hover.
  const state = box.locator('[data-qa="save-state"]')
  await expect(state).toContainText('renames the saved one')
  await expect(state).toHaveAttribute('title', 'Already saved. Saving renames it.')
  await expect(name).toHaveValue(proposed)
  await expect(box.locator('[data-folder="Rings to flip"]')).toHaveAttribute('aria-pressed', 'true')

  // The game-look Replace list works from the keyboard: arrows open and move, Enter picks, Esc closes only the list.
  const replace = box.locator('[data-qa="save-search-replace"]')
  const list = box.getByRole('listbox')
  await replace.focus()
  await overlay.page.keyboard.press('ArrowDown')
  await expect(list).toBeVisible()
  await expect(list.getByRole('option')).toHaveCount(2)
  await overlay.snap('save box replace list')
  await overlay.page.keyboard.press('ArrowDown')
  await overlay.page.keyboard.press('Enter')
  await expect(list).toHaveCount(0)
  await expect(replace).toContainText(proposed)
  await expect(state).toHaveAttribute('title', 'Saving replaces its search.')
  await overlay.page.keyboard.press('ArrowDown')
  await expect(list).toBeVisible()
  await overlay.page.keyboard.press('Escape')
  await expect(list).toHaveCount(0)
  await expect(box).toBeVisible()
  // A click picks too.
  await replace.click()
  await list.getByRole('option', { name: 'New search' }).click()
  await expect(replace).toContainText('New search')
  await overlay.page.keyboard.press('Escape')
  await expect(box).toHaveCount(0)
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: no saved searches shows art, a short line and a button to paste a trade link`, async ({ overlay }) => {
    await overlay.boot({
      game,
      overlayActive: true,
      widgets: [{ wmType: 'woke-trade-searches', wmWants: 'show', wmFlags: [], wmTitle: 'Trade searches', enableHotkeys: false, anchor: { pos: 'tl', x: 20, y: 12 }, entries: [] }]
    })
    const w = overlay.widget('woke-trade-searches')
    const empty = w.locator('[data-empty="searches"]')
    await expect(empty).toContainText('No saved searches', { timeout: 15_000 })
    await expect(empty).toHaveAttribute('title', /bookmark next to Trade in price check/)
    await expect(empty.locator('i.fa-bookmark')).toBeVisible()
    await overlay.snap(`${game} trade searches empty`)
    await empty.getByRole('button', { name: /Paste a trade link/ }).click()
    await expect(overlay.page.getByText('Paste a pathofexile.com/trade search link')).toBeVisible()
  })
}

// The chip that says what saving will do has a line of its own: beside Cancel
// and Save it pushed Save onto a second line. The layout gate saw it only when
// the box stayed open long enough, so it's measured here.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the save box keeps Cancel and Save on one line, its chip above them`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot(game === 'poe2'
      ? { game, patch: poe2League, widgets: [{ wmType: 'woke-trade-searches' }] }
      : { widgets: [{ wmType: 'woke-trade-searches' }] })
    await overlay.copyItem(game === 'poe2' ? 'poe2/RareRingResLife.txt' : 'items/rare-ring.txt')
    const panel = overlay.widget('price-check')
    const save = panel.locator('button').filter({ has: overlay.page.locator('i.fa-bookmark, i.fa-check') }).first()
    await expect(save).toBeVisible({ timeout: 15_000 })
    await save.click()
    const box = overlay.page.locator('form').filter({ has: overlay.page.getByRole('textbox', { name: 'Name' }) })
    await box.locator('input').first().press('Enter')
    await expect(box).toHaveCount(0)
    await expect(save.locator('i')).toHaveClass(/fa-bookmark/, { timeout: 3000 })
    await save.click()
    const state = box.locator('[data-qa="save-state"]')
    await expect(state).toContainText('renames the saved one')
    await overlay.motionDone()
    const cancel = (await box.getByRole('button', { name: /^Cancel\b/ }).boundingBox())!
    const ok = (await box.getByRole('button', { name: /^Save\b/ }).boundingBox())!
    const chip = (await state.boundingBox())!
    expect(Math.abs((ok.y + ok.height / 2) - (cancel.y + cancel.height / 2)), 'Cancel and Save on one line').toBeLessThan(2)
    expect(chip.y + chip.height, 'the chip above the buttons').toBeLessThanOrEqual(cancel.y)
    await overlay.snap(`${game} save box, saved already`)
  })
}

test('the rail picks a view; folders with icons are in the list, and a drag moves a search into one', async ({ overlay }) => {
  const now = Date.now()
  await overlay.boot({
    overlayActive: true,
    widgets: [{
      wmType: 'woke-trade-searches',
      wmWants: 'show',
      wmFlags: [],
      wmTitle: 'Trade searches',
      enableHotkeys: false,
      anchor: { pos: 'tl', x: 20, y: 12 },
      folders: [{ name: 'Boots to flip', icon: 'item:Divine Orb' }, { name: 'Gems', icon: 'mechanic:essence' }],
      entries: [
        { id: 1, name: 'Two-Toned Boots: Fire Resistance, Movement Speed', url: url('a'), category: 'Boots to flip', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, lastOpened: now - 60_000, openCount: 7 },
        { id: 2, name: 'Two-Toned Boots: Cold Resistance, Movement Speed', url: url('b'), category: 'Boots to flip', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, lastOpened: now - 3 * DAY, openCount: 4 },
        { id: 3, name: 'Mageblood live snipe', url: url('c', true), category: 'Uniques', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, pinned: true, lastOpened: now - 2 * 3600_000, openCount: 12 },
        { id: 4, name: 'Spark 21/20', url: url('d'), category: 'Gems', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, lastOpened: now - DAY, openCount: 1 },
        { id: 5, name: 'Awakened Multistrike Support 5/20', url: url('e'), category: 'Saved from price check', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null },
        { id: 6, name: 'Rare ring: life, two resistances', url: url('f'), category: 'Boots to flip', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null }
      ]
    }]
  })
  const w = overlay.widget('woke-trade-searches')
  const rail = w.getByRole('navigation', { name: 'Folders' })
  await expect(rail).toBeVisible({ timeout: 15_000 })
  // The rail picks a view; folders are in the list (shared saved tree).
  await expect(rail.getByRole('button')).toContainText(['All', 'Pinned', 'Recently opened', 'Live searches', 'New folder'])
  const row = (key: string) => w.locator(`[data-row="${key}"]`)
  for (const f of ['Boots to flip', 'Gems', 'Saved from price check', 'Uniques']) await expect(row(`f:${f}`)).toBeVisible()
  await expect(row('f:Boots to flip').locator('img.w-game-icon')).toBeVisible()
  // ts-art: a search shows its item's art; one for no single item shows its folder's icon, faint.
  for (const id of [1, 3, 4, 5]) await expect(row(`s:${id}`).locator('[data-search-art]')).toBeVisible()
  await expect(row('s:1').locator('[data-search-art]')).toHaveCSS('opacity', '1')
  await expect(row('s:6').locator('[data-search-art]')).toHaveCSS('opacity', '0.45')
  // ts-league: saved in another league is a league chip; the clock icon only means Recently opened.
  await expect(row('s:1').locator('[data-league-chip]')).toHaveText('Standard')
  await expect(row('s:1').locator('[data-league-chip]')).toHaveAttribute('title', /^Saved in Standard\. Opens in /)
  await expect(w.locator('[data-row^="s:"] .fa-history')).toHaveCount(0)
  await overlay.snap('all')

  // Pinned: only the pinned search, with its folder.
  await rail.getByRole('button', { name: /Pinned/ }).click()
  await expect(w.getByRole('button', { name: /Mageblood/ })).toHaveCount(1)
  await expect(w.getByRole('button', { name: /Spark/ })).toHaveCount(0)
  await rail.getByRole('button').filter({ hasText: 'All' }).first().click()

  // Drag Spark into Boots to flip.
  await row('s:4').dragTo(row('f:Boots to flip'), { targetPosition: { x: 40, y: 10 } })
  await expect.poll(async () => (await w.locator('[data-row]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.row))).indexOf('s:4'))
    .toBeLessThan(await w.locator('[data-row]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.row)).then(o => o.indexOf('f:Gems')))
  await overlay.snap('folder')

  // Icon picker from the folder's right-click menu.
  await row('f:Gems').click({ button: 'right' })
  await overlay.page.getByRole('menuitem', { name: 'Change icon' }).click()
  await expect(w.getByRole('group', { name: 'Icon for Gems' })).toBeVisible()

  // A renamed folder keeps its icon.
  await row('f:Boots to flip').focus()
  await overlay.page.keyboard.press('F2')
  await w.locator('input[data-draft]').fill('Boots')
  await w.locator('input[data-draft]').press('Enter')
  await expect(row('f:Boots').locator('img.w-game-icon')).toBeVisible()
  await overlay.snap('icon picker')
})

// The list used to stay in the page while you play: with the ready-made
// Levelling folder, a thousand page elements nobody saw.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game === 'poe1' ? 'PoE 1' : 'PoE 2'}: the list's rows are drawn only while it's on screen, and come back as you left them`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const entries = Array.from({ length: 40 }, (_, i) => ({ id: i + 1, name: `Search ${i + 1}`, url: url(`s${i + 1}`), category: i < 5 ? 'Boots' : 'Rings', pinned: false, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null }))
    const list = { entries, levelling: true, closedFolders: ['Boots'] }
    await overlay.boot({
      game,
      overlayActive: true,
      ...(game === 'poe2' ? { patch: poe2League } : {}),
      widgets: [{ wmType: 'woke-trade-searches', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 5 }, ...(game === 'poe2' ? { entries: [], poe2: list } : list) }]
    })
    const w = overlay.widget('woke-trade-searches')
    const rows = w.locator('[data-row^="s:"]')
    await expect(rows).toHaveCount(35)
    const last = rows.last()
    await last.scrollIntoViewIfNeeded()
    await overlay.motionDone()
    const before = (await last.boundingBox())!

    overlay.app.focusGame(true)
    await expect(w.locator('[data-row]')).toHaveCount(0)
    await overlay.pressHotkey(overlay.config.overlayKey)
    await expect(rows).toHaveCount(35)
    await overlay.motionDone()
    // The same place in the list, and the folder still folded.
    await expect(last).toBeInViewport()
    expect(Math.abs((await last.boundingBox())!.y - before.y)).toBeLessThan(2)
    await expect(w.locator('[data-row="f:Boots"]')).toHaveAttribute('aria-expanded', 'false')
    expect(overlay.errors).toEqual([])
  })
}

// Its dock icon says a live search runs. Only the native app ends one from
// outside (you signed out, or its page kept crashing): the icon goes with it.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game === 'poe1' ? 'PoE 1' : 'PoE 2'}: a live search whose page is gone for good is over, dock icon and all`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const site = `https://www.pathofexile.com/${game === 'poe2' ? 'trade2/search/poe2' : 'trade/search'}/Standard`
    const one = { category: 'Rings', pinned: false, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null }
    const list = { levelling: true, entries: [{ id: 1, name: 'Live one', url: `${site}/a/live`, ...one }, { id: 2, name: 'Plain one', url: `${site}/b`, ...one }] }
    await overlay.boot({
      game,
      overlayActive: true,
      ...(game === 'poe2' ? { patch: poe2League } : {}),
      widgets: [{ wmType: 'woke-trade-searches', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 5 }, ...(game === 'poe2' ? { entries: [], poe2: list } : list) }]
    })
    const w = overlay.widget('woke-trade-searches')
    const view = w.locator('webview')
    const gone = () => view.dispatchEvent('woke-over')
    await w.locator('[data-row="s:1"]').getByText('Live one').click()
    await expect(overlay.dockIcon('trade-live')).toBeVisible()
    await gone()
    await expect(overlay.dockIcon('trade-live')).toHaveCount(0)
    await expect(view).toHaveCount(0)
    await expect(overlay.page.getByText('The live search stopped')).toBeVisible()
    // Opened again it runs again; any other search isn't its business.
    await w.locator('[data-row="s:1"]').getByText('Live one').click()
    await expect(overlay.dockIcon('trade-live')).toBeVisible()
    await w.locator('[data-row="s:2"]').getByText('Plain one').click()
    await expect(overlay.dockIcon('trade-live')).toHaveCount(0)
    await gone()
    await expect(view).toHaveCount(1)
    expect(overlay.errors).toEqual([])
  })
}
