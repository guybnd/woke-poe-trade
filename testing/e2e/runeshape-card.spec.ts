// Expedition Solver's dock card (PoE 2): a Watch button, three steps with the
// marks legend under step 2, and the "Taking to the next Remnant" rune grid.
// PoE 1 has no Expedition Solver (runeshape-scan.spec.ts checks that).
import { test, expect, haveOcr } from './harness'
import type { Overlay } from './harness'
import { poe2League } from './poe2-world'


// Opens the card: the mouse on the icon. A toast under the dock (CI's port
// notice) can take the card's place, so it's dismissed and the hover retried.
async function openCard (overlay: Overlay) {
  const icon = overlay.dockIcon('runeshape-scan')
  await expect(icon).toBeVisible()
  const dismiss = overlay.page.getByRole('button', { name: 'Dismiss' })
  if (await dismiss.first().isVisible()) await dismiss.first().click()
  await expect(async () => {
    // The hover zones follow the game's mouse (main's hook), not the page's.
    await overlay.moveMouse(5, 500)
    await overlay.hoverDockIcon('runeshape-scan')
    await expect(icon.getByTestId('runeshape-card')).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 20_000 })
  return icon
}

const WIDGET = { wmType: 'woke-runeshape-scan', wmWants: 'hide', wmFlags: ['invisible-on-blur'], hotkey: null, scanHotkey: 'Alt + Q', keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G', iconOn: true }

test('PoE 2: the card says what each key does, shows the marks legend and the list', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ ...WIDGET, carried: ['opulent', 'power', 'rebirth'] }] })
  // The card opens with the mouse on the icon (a click opens the full window).
  const icon = await openCard(overlay)
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  // The mode switch: Passive lit, Always on beside it.
  await expect(card.getByTestId('runeshape-passive')).toHaveAttribute('aria-pressed', 'true')
  await expect(card.getByTestId('runeshape-watch')).toHaveAttribute('aria-pressed', 'false')
  await expect(card).toContainText('Reads only when you press Alt + Q')
  await expect(card).toContainText('a left-click on the dock icon switches too')
  await expect(card).toContainText('Open the Expedition Combinations panel in game.')
  await expect(card).toContainText('reads the panel once (OCR)')
  await expect(card).toContainText('or right-click it')
  await expect(card).toContainText('also rates Island Rumours')
  // The legend, under step 2: one line per mark the panel can show.
  const legend = card.getByTestId('runeshape-legend')
  for (const line of ['worth carrying', 'best pick', 'weight 2 or less', 'already in your list', 'not recognised', 'poe.ninja']) {
    await expect(legend).toContainText(line)
  }
  await expect(card).toContainText('Taking to the next Remnant')
  await expect(card).not.toContainText('Carried this run')
  await expect(card).not.toContainText('Runeshape')
  // The list is a grid of rune icons with one count badge; each name is in its hover.
  await expect(card.locator('.w-count')).toHaveText('3')
  for (const name of ['Opulent', 'Power', 'Rebirth']) {
    await expect(card.locator(`[data-testid="runeshape-carried"] [data-rune-name="${name}"]`)).toHaveAttribute('title', new RegExp(`^${name} Rune: `))
  }
  await overlay.snap('expedition solver card off')
})

test('PoE 2: the switch goes Passive to Always on and back', async ({ overlay }) => {
  test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
  // The game has focus (as when playing): the scan only starts for a focused game.
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET] })
  await overlay.showScreen('screens/runeshape-combos-1080p.png')
  const icon = await openCard(overlay)
  const watch = icon.getByTestId('runeshape-watch')
  await expect(watch).toBeVisible()
  // Straight from the icon into the card: the card stays open under the mouse.
  await watch.click()
  await expect(watch).toHaveAttribute('aria-pressed', 'true', { timeout: 10_000 })
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  await expect(card).toContainText('Stops by itself after 30 min out of game')
  await expect(card).toContainText('Marks appear on their own')
  await expect(card).toContainText('What the marks mean')
  await overlay.snap('expedition solver card watching')
  // Starting opens the Expedition Solver window, which may sit over the card.
  await icon.getByTestId('runeshape-passive').dispatchEvent('click')
  await expect(icon.getByTestId('runeshape-passive')).toHaveAttribute('aria-pressed', 'true', { timeout: 10_000 })
})
