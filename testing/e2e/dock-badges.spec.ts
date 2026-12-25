// What stands out of a dock icon lies over the whole row: the next icon doesn't
// cut a count bubble off, and Campaign's progress ring doesn't run across it.
import { test, expect } from './harness'
import type { Overlay } from './harness'

// What's drawn on top at points around each bubble's rim, where that isn't the bubble.
const covered = (overlay: Overlay) => overlay.page.evaluate(() => {
  // Bubbles and rings let the mouse through, and elementFromPoint skips those.
  const style = document.head.appendChild(document.createElement('style'))
  style.textContent = '[data-dock-row] * { pointer-events: auto !important; }'
  const out: Record<string, string[]> = {}
  for (const badge of document.querySelectorAll('[data-dock-row] [data-layout-ok^="the badge"]')) {
    const r = badge.getBoundingClientRect()
    const [cx, cy, a, b] = [r.x + r.width / 2, r.y + r.height / 2, r.width / 2 - 1.5, r.height / 2 - 1.5]
    const over = new Set<string>()
    for (let i = 0; i < 32; i++) {
      const t = i / 32 * 2 * Math.PI
      const el = document.elementFromPoint(cx + a * Math.cos(t), cy + b * Math.sin(t))
      if (el !== badge) over.add(`${el?.tagName} of ${el?.closest('[data-dock]')?.getAttribute('data-dock')}`)
    }
    out[badge.closest('[data-dock]')!.getAttribute('data-dock')!] = [...over]
  }
  style.remove()
  return out
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: count bubbles lie over the next icon and over the progress ring`, async ({ overlay }) => {
    await overlay.boot({
      game,
      widgets: [{ wmType: 'woke-campaign', wmWants: 'show' }, { wmType: 'woke-run-timer', wmWants: 'show' }],
      whatsNew: true,
      overlayActive: true
    })
    const zones = game === 'poe1' ? ['1_1_1', '1_1_2', '1_1_3'] : ['G1_1', 'G1_2', 'G1_4']
    await overlay.log(zones.map((id, i) => `2026/12/14 10:0${i}:00 ${i + 1} abc [DEBUG Client 1] Generating level ${i + 2} area "${id}" with seed 1`))
    await expect(overlay.dockIcon('whats-new').locator('[data-layout-ok^="the badge"]')).toBeVisible()
    await expect(overlay.dockIcon('campaign').locator('[data-layout-ok^="the badge"]')).toBeVisible()
    await expect(overlay.dockIcon('campaign').locator('svg circle')).toHaveCount(2)
    await overlay.page.mouse.move(5, 5)
    await overlay.snap(`${game} icon row with bubbles`)
    expect(await covered(overlay)).toEqual({ 'whats-new': [], 'campaign': [] })
  })
}
