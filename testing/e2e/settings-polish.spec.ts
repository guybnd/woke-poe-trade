// Settings polish (WOKEPOET-1097, picks all A): grouped search with values and
// arrow keys, a tick and a title-bar Undo instead of the "Change saved" note,
// changed-from-default marks, hotkey clash chips that jump to the other row,
// On/Off in the sidebar, league chips with "+ Private", and updates only on
// Install & updates. Each runs in PoE 1 and PoE 2.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Game = 'poe1' | 'poe2'
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Patch = (config: any) => void

async function openSettings (overlay: Overlay, game: Game, patch?: Patch) {
  if (game === 'poe2') await routePoe2(overlay)
  await overlay.boot({
    overlayActive: true,
    game,
    widgets: [],
    patch: c => { if (game === 'poe2') poe2League(c); patch?.(c) }
  })
  await overlay.widget('menu').locator('.fa-cog').click()
  const win = overlay.widget('settings')
  await expect(win.locator('[data-page-head]')).toBeVisible()
  return win
}

async function openPage (overlay: Overlay, name: string) {
  const win = overlay.widget('settings')
  await win.locator('nav').getByText(name, { exact: true }).click()
  await expect(win.locator('[data-page-head]')).toContainText(name)
  // A page fills in its defaults when it opens; changes count after that (SettingsShell quietUntil).
  await overlay.page.waitForTimeout(900)
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`search: results grouped by page, the value beside each, arrow keys and Enter (${game})`, async ({ overlay }) => {
    const win = await openSettings(overlay, game)
    const box = win.getByPlaceholder('Search settings')
    await box.fill('prices in')
    await expect(win.locator('[data-search-group]').first()).toContainText('Game & league')
    const lit = win.locator('[data-lit]')
    await expect(lit).toContainText('Prices in')
    // The unit each game starts with.
    await expect(lit).toContainText(game === 'poe2' ? 'Exalted' : 'Chaos')
    await expect(lit.locator('mark')).toHaveText('Prices in')

    await box.fill('pri')
    const first = await lit.innerText()
    await box.press('ArrowDown')
    await expect(lit).not.toHaveText(first)
    await box.press('ArrowUp')
    await expect(lit).toHaveText(first)
    await overlay.snap(`settings search grouped ${game}`)
    await box.press('Enter')
    await expect(win.locator('[data-search-results]')).toHaveCount(0)
    expect(overlay.errors).toEqual([])
  })

  test(`a change: tick beside the row, Undo in the title bar, the changed mark resets it (${game})`, async ({ overlay }) => {
    const win = await openSettings(overlay, game)
    await openPage(overlay, 'Look & icon row')
    const row = win.locator('[data-setting="Say when the overlay is ready"]')
    const sw = row.getByRole('switch')
    const undo = win.locator('[data-settings-undo]')
    const mark = row.locator('[data-setting-reset]')
    await expect(sw).toHaveAttribute('aria-checked', 'true')
    await expect(undo).toBeDisabled()
    await expect(mark).toHaveCount(0)
    // No note pops over the page any more.
    await expect(win.getByText('Changes save as you go')).toHaveCount(0)

    await sw.click()
    await expect(sw).toHaveAttribute('aria-checked', 'false')
    await expect(row).toHaveClass(/w-saved/)
    await expect(undo).toBeEnabled()
    await expect(undo).toHaveAttribute('title', /Say when the overlay is ready/)
    await expect(mark).toHaveAttribute('title', 'Changed. Default: On. Click to reset.')
    await expect(overlay.page.getByText('Change saved')).toHaveCount(0)
    await overlay.snap(`settings saved tick ${game}`)

    await undo.click()
    await expect(sw).toHaveAttribute('aria-checked', 'true')
    await expect(mark).toHaveCount(0)
    await expect(undo).toBeDisabled()

    await sw.click()
    await expect(mark).toBeVisible()
    // Past the 250 ms save, so the reset is a change of its own.
    await overlay.page.waitForTimeout(500)
    await mark.click()
    await expect(sw).toHaveAttribute('aria-checked', 'true')
    await expect(mark).toHaveCount(0)
    // Ctrl + Z steps back the reset.
    await overlay.page.keyboard.press('Control+z')
    await expect(sw).toHaveAttribute('aria-checked', 'false')
    expect(overlay.errors).toEqual([])
  })

  test(`sidebar: a module's On/Off switches it without opening its page (${game})`, async ({ overlay }) => {
    const win = await openSettings(overlay, game)
    const sw = win.locator('[data-nav-switch]').first()
    await expect(sw).toHaveAttribute('aria-pressed', 'true')
    await expect(sw).toHaveText('On')
    const head = (await win.locator('[data-page-head]').textContent()) ?? ''
    await sw.click()
    await expect(sw).toHaveAttribute('aria-pressed', 'false')
    await expect(sw).toHaveText('Off')
    await expect(win.locator('[data-page-head]')).toHaveText(head)
    await overlay.snap(`settings sidebar switch ${game}`)
    await sw.click()
    await expect(sw).toHaveAttribute('aria-pressed', 'true')
    expect(overlay.errors).toEqual([])
  })

  test(`hotkeys: a clash names the other action and jumps to it (${game})`, async ({ overlay }) => {
    // /exit on /hideout's key.
    const win = await openSettings(overlay, game, c => { c.commands[1].hotkey = c.commands[0].hotkey })
    await openPage(overlay, 'Hotkeys')
    await expect(win.locator('[data-clash-chip]')).toContainText('Clashes · 1')
    const exit = win.locator('[data-hotkey-label="Chat: /exit"]')
    const also = exit.locator('[data-clash-also]')
    await expect(also).toContainText('also Chat: /hideout')
    await expect(also).toHaveAttribute('title', /Same key as Chat: \/hideout/)
    await overlay.snap(`settings hotkey clash ${game}`)
    await also.click()
    await expect(win.locator('[data-hotkey-label="Chat: /hideout"]')).toHaveClass(/w-flash/)
    expect(overlay.errors).toEqual([])
  })

  test(`league: one chip row, "+ Private" turns into a name field (${game})`, async ({ overlay }) => {
    const win = await openSettings(overlay, game)
    const chips = win.locator('[data-league-chips]')
    await expect(chips.getByRole('radio', { checked: true })).toHaveCount(1)
    await expect(win.locator('[data-setting="Private league"]')).toHaveCount(1)
    await chips.locator('[data-league-private]').click()
    const field = chips.locator('[data-league-private-field]')
    await field.fill('My League (PL12345)')
    await field.press('Enter')
    await expect(chips.getByRole('radio', { name: 'My League (PL12345)' })).toHaveAttribute('aria-checked', 'true')
    await overlay.snap(`settings league chips ${game}`)
    expect(overlay.errors).toEqual([])
  })

  test(`updates: About links to Install & updates, the one place with the check (${game})`, async ({ overlay }) => {
    const win = await openSettings(overlay, game)
    await openPage(overlay, 'About')
    await expect(win.getByRole('button', { name: 'Check now' })).toHaveCount(0)
    await win.locator('[data-updates-link]').click()
    await expect(win.locator('[data-page-head]')).toContainText('Install & updates')
    await expect(win.locator('[data-setting="Check for updates"]').getByRole('button', { name: 'Check now' })).toBeVisible()
    expect(overlay.errors).toEqual([])
  })
}
