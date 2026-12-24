// A tool saved with its window's basics only (id, type, title, place) and none
// of what it fills in itself: the next start fills in the rest, and what the
// player had set stays.
import { test, expect } from './harness'

const anchor = { pos: 'tl', x: 21, y: 13 }
for (const game of ['poe1', 'poe2'] as const) {
  test(`Campaign saved without its contents (${game})`, async ({ overlay }) => {
    await overlay.boot({ game, widgets: [{ wmType: 'woke-campaign', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor, actNotes: { 1: 'mine' }, hotkeyCard: 'Alt + J' }] })
    await expect.poll(() => overlay.savedWidget('woke-campaign')?.zoneNotes).toEqual([])
    const w = overlay.savedWidget('woke-campaign')
    expect(w).toMatchObject({ anchor, actNotes: { 1: 'mine' }, hotkeyCard: 'Alt + J', showBuild: true, charName: '', state: { charName: '' } })
  })
  test(`League mechanics saved without its contents (${game})`, async ({ overlay }) => {
    await overlay.boot({ game, overlayActive: true, widgets: [{ wmType: 'woke-mechanics', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor, expanded: true, betrayalStars: ['Aisling|1'] }] })
    // An error in the page fails the test too.
    await expect(overlay.widget('woke-mechanics').getByText('League mechanics').first()).toBeVisible()
  })
}

// Every tool at once, open, with nothing but its window's basics: an error in
// the page fails the test.
const TOOLS = ['run-timer', 'boss-runs', 'essence-scan', 'runeshape-scan', 'trade-searches', 'atlas-strategies', 'market-tracker', 'scarab-flip', 'pob-builds', 'trade', 'lab', 'lab-gems', 'map-mods', 'challenges', 'regex-library', 'disenchant', 'soul-cores', 'wickerman', 'watchers-eye', 'scrying', 'net-worth']
const BASICS = ['wmId', 'wmType', 'wmTitle', 'wmZorder', 'wmFlags', 'anchor']
for (const game of ['poe1', 'poe2'] as const) {
  test(`every tool saved without its contents (${game})`, async ({ overlay }) => {
    test.slow()
    await overlay.boot({
      game,
      overlayActive: true,
      widgets: TOOLS.map(t => ({ wmType: `woke-${t}`, wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor })),
      patch: c => {
        // The tools a new player has already, too.
        c.widgets = c.widgets.map((w: Record<string, unknown>) => {
          if (!String(w.wmType).startsWith('woke-')) return w
          return { ...Object.fromEntries(BASICS.filter(k => k in w).map(k => [k, w[k]])), wmFlags: ['invisible-on-blur'], wmWants: 'show' }
        })
      }
    })
    await expect(overlay.page.locator('[data-wm-type^="woke-"]').nth(game === 'poe1' ? 15 : 8)).toBeAttached()
    await overlay.page.waitForTimeout(3000)
  })
}
