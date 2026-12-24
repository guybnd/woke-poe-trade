// The screen reader loads when its tool is opened, so that the first read
// doesn't wait for it; never at start-up.
import { test, expect, haveOcr } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')

for (const [game, wmType, name] of [
  ['poe1', 'woke-essence-scan', /Essence scan/],
  ['poe2', 'woke-runeshape-scan', /Expedition Solver/]
] as const) {
  test(`${game}: opening ${name.source} loads the screen reader`, async ({ overlay, fakeApp }) => {
    if (game === 'poe2') await routePoe2(overlay)
    // Another test's reader may still be up: it goes after ten idle minutes.
    const before = fakeApp.ocrWorkers()
    await overlay.boot({ game, ...game === 'poe2' ? { patch: poe2League } : {}, widgets: [{ wmType, wmWants: 'hide' }], overlayActive: true })
    await overlay.page.waitForTimeout(1500)
    expect(fakeApp.ocrWorkers()).toBe(before)
    await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
    await overlay.page.locator('[data-w-popup]').getByRole('button', { name }).first().click()
    await expect(overlay.widget(wmType)).toBeVisible()
    await expect.poll(() => fakeApp.ocrWorkers()).toBe(1)
  })
}
