// PoE 2 stash sync (experimental): turned on in Settings after its warning,
// then Net worth in PoE 2 reads your public tabs from a fake PoE 2 trade site
// (real, sanitised trade2 fetch replies) and values them. Each item row has
// the item tooltip; Sync now then waits out its 15-minute cooldown.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const fetchFile = (name: string) => JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-trade2', name), 'utf8')) as { result: Array<{ id: string }> }
const LISTINGS = [...fetchFile('fetch-stash-unpriced.json').result, ...fetchFile('fetch-gold-rings.json').result]

test('PoE 2: stash sync asks first, then Net worth values your public tabs', async ({ overlay, fakeApp }) => {
  test.setTimeout(60_000)
  const searches: string[] = []
  fakeApp.site.reply = (url) => {
    const u = new URL(url)
    if (u.pathname === '/my-account') return { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    if (u.pathname.startsWith('/api/trade2/search/poe2/')) {
      searches.push(url)
      return { status: 200, body: JSON.stringify({ id: 'q1', total: LISTINGS.length, result: LISTINGS.map(l => l.id) }) }
    }
    if (u.pathname.startsWith('/api/trade2/fetch/')) {
      const ids = decodeURIComponent(u.pathname.split('/fetch/')[1]).split(',')
      return { status: 200, body: JSON.stringify({ result: LISTINGS.filter(l => ids.includes(l.id)) }) }
    }
    return null
  }
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })

  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  // Only once the stash reader is on.
  await expect(settings.getByRole('switch', { name: 'PoE 2 stash sync' })).toHaveCount(0)
  await settings.getByRole('switch', { name: 'Net worth' }).click()
  await settings.getByRole('button', { name: 'Turn on' }).click()
  await expect(settings.getByText('Signed in as Tester#1234')).toBeVisible()

  const sync = settings.getByRole('switch', { name: 'PoE 2 stash sync' })
  await expect(sync).toHaveAttribute('aria-checked', 'false')
  await sync.click()
  const warning = settings.locator('[data-poe2-stash-confirm]')
  await expect(warning).toContainText('public')
  await expect(warning).toContainText('visible to buyers')
  await expect(warning).toContainText('same trade site allowance as price checks')
  await expect(warning).toContainText('experimental')
  await overlay.snap('poe2 stash sync warning')
  // Nothing turned on, and the site not asked, before the confirm.
  expect(searches).toHaveLength(0)
  await settings.locator('[data-poe2-stash-confirm-on]').click()
  await expect(sync).toHaveAttribute('aria-checked', 'true')
  await settings.getByTitle('Close').first().click()

  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.getByRole('button', { name: /Net worth/ }).first().click()
  const panel = overlay.page.locator('[data-poe2-stash]')
  await expect(panel).toBeVisible()
  await expect(panel).toContainText('Only public tabs are read')
  const syncNow = overlay.page.locator('[data-poe2-stash-sync]')
  await syncNow.click()

  // The tabs from the real replies: 4Q, gem, chance and the ring tabs.
  const tabs = panel.locator('[data-poe2-stash-tab]')
  await expect(tabs.filter({ hasText: 'gem' })).toHaveCount(1, { timeout: 20_000 })
  await expect(panel.locator('[data-poe2-stash-total]')).toBeVisible()
  await expect(panel).toContainText('20 items in')
  await tabs.filter({ hasText: '4Q' }).click()
  await tabs.filter({ hasText: 'gem' }).click()
  const rows = panel.locator('[data-poe2-stash-row]')
  await expect(rows.filter({ hasText: 'Sapphire Ring' })).toHaveCount(1)
  await expect(rows.filter({ hasText: 'Uncut Skill Gem' }).first()).toBeVisible()
  // Unpriced items say so; every row's name has the item tooltip.
  await expect(rows.filter({ hasText: 'Sapphire Ring' })).toContainText('no note')
  await expect(rows.first().locator('[data-item-tip]')).toHaveCount(1)
  await expect(overlay.page.locator('[data-poe2-stash-read]')).toContainText('from the trade site')
  // Sync now waits 15 minutes after a sync.
  await expect(syncNow).toBeDisabled()
  await expect(syncNow).toContainText(/Sync now in 1[45] min/)
  await overlay.snap('poe2 stash after a sync')
  expect(searches).toHaveLength(1)
})
