// Net worth is there from the start in both games, and quiet: until you sign
// in, playing and opening it send nothing to pathofexile.com.
import { test, expect, signInStash } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

// Main keeps reader settings between tests.
test.use({ ownApp: true })

const HIDEOUT = {
  poe1: ['[DEBUG Client 1] Generating level 60 area "HideoutLuxurious" with seed 1', '[INFO Client 1] : You have entered Luxurious Hideout.'],
  poe2: ['[DEBUG Client 1] Generating level 65 area "HideoutFelled" with seed 1', '[INFO Client 1] : You have entered Felled Hideout.']
}

async function openNetWorth (overlay: Overlay) {
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.snap('All tools with Net worth')
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: 'Net worth', exact: true }).click()
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: Net worth asks to sign in, and nothing goes to the site before that`, async ({ overlay, fakeApp }) => {
    // As if a login were there: any call before Sign in would find it.
    fakeApp.site.reply = (url) => {
      const path = new URL(url).pathname
      if (path === '/my-account') return { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
      return { status: 200, body: JSON.stringify({ result: [], numTabs: 0, tabs: [], items: [] }) }
    }
    if (game === 'poe2') await routePoe2(overlay)
    // An Account name is set, which the reader falls back on once you've signed in.
    await overlay.boot({ game, overlayActive: true, patch: c => { if (game === 'poe2') poe2League(c); c.accountName = 'Tester#1234' } })
    await fakeApp.logWatcherReady

    await openNetWorth(overlay)
    const prompt = overlay.page.locator('[data-nw-sign-in]')
    await expect(prompt).toContainText('Sign in to pathofexile.com')
    await expect(prompt).toContainText('No bans are known')
    await overlay.snap(`${game} net worth signed out`)
    // Settings shows the sign-in too, without asking the site who you are.
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    await settings.getByText('All modules', { exact: true }).first().click()
    await expect(settings.getByRole('switch', { name: 'Net worth' })).toHaveAttribute('aria-checked', 'true')
    if (game === 'poe2') await expect(settings.getByRole('switch', { name: 'PoE 2 stash sync' })).toHaveAttribute('aria-checked', 'false')
    await expect(settings.getByRole('button', { name: 'Sign in', exact: true })).toBeVisible()
    await overlay.snap(`${game} net worth in settings signed out`)
    await settings.getByTitle('Close').first().click()
    // The window has told the reader its league by now, so only the missing
    // sign-in keeps a hideout quiet. The log is read every 450 ms.
    fakeApp.appendClientLog(HIDEOUT[game])
    await overlay.page.waitForTimeout(1500)
    expect(fakeApp.site.requests.filter(u => u.includes('pathofexile.com'))).toEqual([])
    // Nobody signed out: no "sign in again" above the prompt.
    await expect(overlay.page.getByText('Signed out of pathofexile.com')).toHaveCount(0)
    // PoE 1 opens on Holdings; Sales asks the same way, then reads your sales.
    if (game === 'poe1') await overlay.page.getByRole('tab', { name: 'Sales' }).click()
    await expect(prompt).toContainText('see your sales')

    await prompt.getByRole('button', { name: 'Sign in' }).click()
    await expect(prompt).toHaveCount(0)
    expect(fakeApp.site.requests.some(u => u.endsWith('/my-account'))).toBe(true)
    await expect.poll(() => fakeApp.site.requests.filter(u => u.includes('/history')).length).toBe(1)
  })

  test(`${game}: turned off, it stays off, and signs you out`, async ({ overlay, fakeApp }) => {
    fakeApp.site.reply = (url) => new URL(url).pathname === '/my-account'
      ? { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
      : null
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, overlayActive: true, patch: c => { if (game === 'poe2') poe2League(c) } })
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    await settings.getByText('All modules', { exact: true }).first().click()
    await signInStash(settings)
    const reader = settings.getByRole('switch', { name: 'Net worth' })
    await reader.click()
    await expect(reader).toHaveAttribute('aria-checked', 'false')
    // The page again; app-prefs.test.ts covers the next start of the app.
    await overlay.boot({ game, overlayActive: true, patch: c => { if (game === 'poe2') poe2League(c) } })
    await openNetWorth(overlay)
    await expect(overlay.page.locator('[data-nw-sign-in]')).toHaveCount(0)
    await expect(overlay.page.locator('[data-stash-reader]').getByRole('switch')).toHaveAttribute('aria-checked', 'false')
  })
}
