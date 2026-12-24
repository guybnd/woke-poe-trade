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
    await expect(overlay.widget('woke-mechanics').getByText('League mechanics').first()).toBeVisible()
    // Back to the game: the settings are saved then.
    await overlay.pressHotkey(overlay.config!.overlayKey)
    await expect.poll(() => overlay.savedWidget('woke-mechanics')?.hidden).toEqual([])
    expect(overlay.savedWidget('woke-mechanics')).toMatchObject({ betrayalStars: ['Aisling|1'], autoSwitch: true })
  })
}
