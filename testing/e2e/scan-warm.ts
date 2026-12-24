import { expect } from './harness'
import type { FakeApp, Overlay } from './harness'

// Opens a scan tool from All tools: the screen reader loads then, not before.
// The spec needs an app of its own: a reader stays up for ten idle minutes.
export async function opensWarm (overlay: Overlay, fakeApp: FakeApp, wmType: string, name: string) {
  await overlay.page.waitForTimeout(1500)
  expect(fakeApp.ocrWorkers(), 'at start-up').toBe(0)
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name, exact: true }).last().click()
  await expect(overlay.widget(wmType)).toBeVisible()
  await expect.poll(() => fakeApp.ocrWorkers()).toBe(1)
}
