// League mechanics: the panel's tabs must not sit under the app's tool rail.
import { expect } from './harness'
import type { Overlay } from './harness'

// The first mechanic tab's left edge is right of the tool rail's right edge:
// at 2% the panel sat under the rail, and "CNQ" read "NQ" at 1920 wide.
export async function expectTabsClearOfRail (overlay: Overlay) {
  const toolRail = overlay.widget('menu').locator('.w-surface').first()
  const firstTab = overlay.widget('woke-mechanics').locator('[data-mech-rail]').getByRole('tab').first()
  await expect(firstTab).toBeVisible()
  const railBox = (await toolRail.boundingBox())!
  const tabBox = (await firstTab.boundingBox())!
  expect(railBox.width).toBeGreaterThan(0)
  expect(tabBox.x).toBeGreaterThan(railBox.x + railBox.width)
}
