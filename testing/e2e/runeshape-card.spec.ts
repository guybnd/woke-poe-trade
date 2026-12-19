// Expedition Solver's dock card (PoE 2): a Watch button, three steps with the
// marks legend under step 2, and the "Taking to the next Remnant" list.
// PoE 1 has no Expedition Solver (runeshape-scan.spec.ts checks that).
import { test, expect, haveOcr } from './harness'
import { poe2League } from './poe2-world'

const WIDGET = { wmType: 'woke-runeshape-scan', wmWants: 'hide', wmFlags: ['invisible-on-blur'], hotkey: null, scanHotkey: 'Alt + Q', keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G', iconOn: true }

test('PoE 2: the card says what each key does, shows the marks legend and the list', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ ...WIDGET, carried: ['opulent', 'power', 'rebirth'] }], overlayActive: true })
  const icon = overlay.dockIcon('runeshape-scan')
  await expect(icon).toBeVisible()
  // The card opens with the mouse on the icon (a click opens the full window).
  await icon.hover()
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  await expect(card.getByTestId('runeshape-watch')).toHaveText(/Always on/)
  await expect(card).toContainText('Same as a left-click on the dock icon')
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
  for (const name of ['Opulent', 'Power', 'Rebirth']) await expect(card).toContainText(name)
  await overlay.snap('expedition solver card off')
})

test('PoE 2: Always on in the card starts watching; the card says how to stop', async ({ overlay }) => {
  test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [WIDGET], overlayActive: true })
  const icon = overlay.dockIcon('runeshape-scan')
  await icon.hover()
  const watch = icon.getByTestId('runeshape-watch')
  await expect(watch).toBeVisible()
  // Straight from the icon into the card: the card stays open under the mouse.
  await watch.click()
  await expect(watch).toHaveText(/Turn off/, { timeout: 10_000 })
  const card = icon.locator('[data-testid="runeshape-card"]').locator('..')
  await expect(card).toContainText('Always on')
  await expect(card).toContainText('Marks appear on their own')
  await expect(card).toContainText('What the marks mean')
  await overlay.snap('expedition solver card watching')
  // Starting opens the Expedition Solver window, which may sit over the card.
  await watch.dispatchEvent('click')
  await expect(watch).toHaveText(/^\s*Always on\s*$/, { timeout: 10_000 })
})
