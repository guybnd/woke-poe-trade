// Where PoE 2 stash sync is turned on: Net worth's own Settings page has its
// switch (with the left-out list, rare and magic gear left out by default),
// and Net worth's PoE 2 Sales view says it exists while it's off, with a
// button that opens that page. PoE 1's Net worth page has no such row.
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'
import type { Overlay } from './harness'

// Its own fake app: turning the reader and the sync on stays behind otherwise.
test.use({ ownApp: true })

const signedIn = (url: string) => new URL(url).pathname === '/my-account'
  ? { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
  : null

async function turnOnReader (overlay: Overlay) {
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  // Off at the start of each test (the harness turns it off after each).
  const reader = settings.getByRole('switch', { name: 'Net worth' })
  if (await reader.getAttribute('aria-checked') !== 'true') {
    await reader.click()
    await settings.getByRole('button', { name: 'Turn on' }).click()
  }
  await expect(settings.getByText('Signed in as Tester#1234')).toBeVisible()
  return settings
}

test('PoE 2: Net worth hints at stash sync, and its Settings page turns it on', async ({ overlay, fakeApp }) => {
  test.setTimeout(60_000)
  fakeApp.site.reply = (url) => signedIn(url)
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })
  const settings = await turnOnReader(overlay)
  await settings.getByTitle('Close').first().click()

  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
  const hint = overlay.page.locator('[data-poe2-sync-hint]')
  await expect(hint).toContainText('public stash tabs')
  await overlay.snap('poe2 net worth sync hint')
  await hint.locator('[data-poe2-sync-hint-open]').click()

  // Settings › Net worth, with the switch.
  await expect(settings.locator('[data-page-head]')).toContainText('Net worth')
  const row = settings.locator('[data-net-worth-poe2-sync]')
  const sync = row.getByRole('switch', { name: 'PoE 2 stash sync' })
  await expect(sync).toHaveAttribute('aria-checked', 'false')
  await sync.click()
  await row.locator('[data-poe2-stash-confirm-on]').click()
  await expect(sync).toHaveAttribute('aria-checked', 'true')
  // Rare and magic gear: left out until the player counts it.
  const chip = row.locator('[data-poe2-stash-exclude] [data-exclude="nonunique"]')
  await expect(chip).toHaveText('Rare and magic gear')
  await expect(chip).toHaveAttribute('aria-pressed', 'true')
  await expect(row.locator('[data-exclude="weapon"]')).toHaveAttribute('aria-pressed', 'false')
  await overlay.snap('poe2 net worth settings stash sync')
  await settings.getByTitle('Close').first().click()

  // On now: the hint is gone and Net worth has its Stash view.
  await expect(overlay.page.locator('[data-poe2-view]')).toBeVisible()
  await expect(hint).toHaveCount(0)
})

test('PoE 1: Net worth\'s Settings page has no PoE 2 stash sync row', async ({ overlay, fakeApp }) => {
  fakeApp.site.reply = (url) => signedIn(url)
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  test.setTimeout(60_000)
  await overlay.boot({ overlayActive: true })
  const settings = await turnOnReader(overlay)
  // Net worth's page shows its editor once there is a window: open it first.
  await settings.getByTitle('Close').first().click()
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
  // PoE 1's window: no PoE 2 hint.
  await expect(overlay.page.locator('[data-poe2-sync-hint]')).toHaveCount(0)
  await overlay.widget('menu').locator('.fa-cog').click()
  await settings.locator('nav').getByText('Net worth', { exact: true }).click()
  await expect(settings.locator('[data-page-head]')).toContainText('Net worth')
  await expect(settings.getByText('Hotkey: open your Faustus listings (Listed tab)')).toBeVisible()
  await expect(settings.locator('[data-net-worth-poe2-sync]')).toHaveCount(0)
  await expect(settings.getByRole('switch', { name: 'PoE 2 stash sync' })).toHaveCount(0)
})
