// Picking several rows with Ctrl and Shift in the Atlas strategies list: a
// click opens one, Ctrl toggles, Shift picks a run from the open one.
import { test, expect } from './harness'

test('Atlas strategies: a click opens one, Ctrl + click picks more, Shift + click picks a run', async ({ overlay }) => {
  await overlay.boot({
    overlayActive: true,
    widgets: [{
      wmType: 'woke-atlas-strategies',
      wmTitle: 'Atlas strategies',
      wmWants: 'show',
      wmFlags: ['invisible-on-blur'],
      anchor: { pos: 'tl', x: 2, y: 8 },
      dataUrl: '',
      selectedId: null,
      treeHidden: true,
      folders: [],
      strategies: ['A', 'B', 'C', 'D'].map((name, i) =>
        ({ id: i + 1, name, folder: '', league: '', tags: [], treeUrl: '', threads: [], scarabs: '', device: '', regex: '', notes: '' }))
    } as never]
  })
  const atlas = overlay.widget('woke-atlas-strategies')
  const row = (n: number) => atlas.locator(`[data-row="s:${n}"]`)
  const picked = atlas.locator('[data-row][class*="picked"]')
  await expect(row(1)).toBeVisible()

  await row(1).click()
  await expect(picked).toHaveCount(0)
  await row(3).click({ modifiers: ['Shift'] })
  await expect(picked).toHaveCount(3)
  // Shift again counts from the open one, not the last click.
  await row(2).click({ modifiers: ['Shift'] })
  await expect(picked).toHaveCount(2)
  await row(4).click({ modifiers: ['Control'] })
  await expect(picked).toHaveCount(3)
  await row(4).click({ modifiers: ['Control'] })
  await expect(picked).toHaveCount(2)
  // A plain click opens one and drops the picks.
  await row(4).click()
  await expect(picked).toHaveCount(0)
})
