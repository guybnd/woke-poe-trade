// What the loot filter specs (loot-filter-*.spec.ts) share: the widget on our
// own filter, writing to a temp filter folder, and the editor's hotkey.
import { expect, tempDir } from './harness'
import type { FakeApp, Overlay } from './harness'

export const filterFolder = (): string => tempDir('woke-filters-')

// Our own filter at a Strictness (0 Soft to 6 Uber plus), saved as
// "NeverSink (woke).filter": the name it keeps for people who started from
// that file.
export const lootFilter = (folder: string, level = 1) => ({
  wmType: 'woke-loot-filter',
  wmFlags: ['invisible-on-blur'],
  sampleHotkey: 'Alt + F',
  editorHotkey: 'Alt + Shift + F',
  folder,
  ownBase: true,
  sourceName: 'NeverSink (woke).filter',
  neversink: { on: false, version: null, prevVersion: null, style: '', level, latest: null, latestChanges: '', checkedAt: null }
})

// The editor's hotkey registers once the widget has mounted; on a busy CI
// machine that can take a few seconds.
export async function openEditor (overlay: Overlay, fakeApp: FakeApp) {
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
}

// A notice to find on the dock card, whatever the prices say: a change whose
// rule the filter doesn't have.
export const ORPHAN_EDIT = [{ kind: 'visibility', type: 'woke->rest', tier: 'no-such-rule', visibility: 'Hide', id: 1 }]

// The History tab's list (a short tab with no changes yet).
export const buildGap = (page: Overlay['page']) => page.locator('[data-filter-history-tab]').evaluate(list => {
  const body = list.parentElement!
  return Math.round(body.getBoundingClientRect().bottom - list.getBoundingClientRect().bottom)
})

// Kaom's Heart shows on the filter's Uniques rule; this hides that rule.
export const UNIQUES_HIDDEN = [{ kind: 'visibility', type: 'woke->rest', tier: 'uniques', visibility: 'Hide', id: 1 }]

// Alt+F on an item, then Go to rule: its row on the Loot tab, opened.
export async function openLootRow (overlay: Overlay, fakeApp: FakeApp, item: string) {
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(item, 'Alt + F')
  await overlay.page.locator('[data-altf-goto]').click()
  const row = overlay.page.locator('[data-currency-editor] [data-currency-card]')
  await expect(row).toBeVisible({ timeout: 20_000 })
  return row
}
