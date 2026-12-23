// Craft follows PoE 1's bench mods that lock a side or block a mod type: the
// held currency's bar says what it does on such an item, in a few words.
// PoE 2 has none of these mods, so its bar never says it.
import { fixtureText, test, expect, type Overlay } from './harness'
import { siteDir } from './site-snap'

const SLOW = { timeout: 20_000 }
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64')

async function open (overlay: Overlay, text: string, game?: 'poe2') {
  if (!siteDir) await overlay.page.route('**/web.poecdn.com/**', route => route.fulfill({ body: PNG, contentType: 'image/png' }))
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(text, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft-card] [data-craft-mod]').first()).toBeVisible(SLOW)
  return win
}

test('Bench locks, poe1: a Chaos Orb says it keeps the suffixes, and does', async ({ overlay }) => {
  const ring = `${fixtureText('items/rare-ring.txt').trimEnd()}\n{ Master Crafted Prefix Modifier "Suffixed" (Rank: 1) }\nSuffix Modifiers cannot be changed (crafted)\n`
  const win = await open(overlay, ring)
  await win.locator('[data-craft-action="chaos"]').click()
  await expect(win.locator('[data-craft-says]')).toHaveText('keeps suffixes')
  await overlay.snap('craft-bench-locks-poe1')
  await win.locator('[data-craft-use]').click()
  // The mods it has now: a mod just taken off fades out on the card for a moment.
  const mods = win.locator('[data-craft-card] [data-craft-mod]')
  await expect(mods.filter({ hasText: 'to all Elemental Resistances' })).toHaveCount(1)
  await expect(mods.filter({ hasText: 'to Lightning Resistance' })).toHaveCount(1)
  await expect(mods.filter({ hasText: 'Suffix Modifiers cannot be changed' })).toHaveCount(0)
  await expect(win.locator('[data-craft-last]')).toContainText('kept the suffixes')
})

test('Bench locks, poe2: no currency says it', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  await win.locator('[data-craft-action="chaos"]').click()
  await expect(win.locator('[data-craft-picked]')).toBeVisible()
  await expect(win.locator('[data-craft-says]')).toHaveCount(0)
})
