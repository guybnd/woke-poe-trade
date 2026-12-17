// PoE 2 stash sync (experimental): turned on in Settings after its warning,
// then Net worth in PoE 2 reads your public tabs from a fake PoE 2 trade site
// (real, sanitised trade2 fetch replies) and values them. Each item row has
// the item tooltip; Sync now then waits out its 15-minute cooldown.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const fetchFile = (name: string) => JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-trade2', name), 'utf8')) as { result: Array<{ id: string }> }
type Listing = { id: string, item: { baseType: string } }
const LISTINGS = [...fetchFile('fetch-stash-unpriced.json').result, ...fetchFile('fetch-gold-rings.json').result] as Listing[]
// The trade site's top category of each fixture item, as its search filters by.
const categoryOf = (l: Listing) => /Ring$/.test(l.item.baseType) ? 'accessory' : /Gem/.test(l.item.baseType) ? 'gem' : /Waystone|Ultimatum/.test(l.item.baseType) ? 'map' : 'currency'
// Every top category but the three the fixture items are under.
const LEFT_OUT = ['weapon', 'armour', 'jewel', 'flask', 'card', 'sanctum.relic', 'currency']
// Rules roomy enough that the sync's third never waits (the real ones are tight).
const RATE = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '300:1:1', 'x-rate-limit-ip-state': '0:1:0' }

test('PoE 2: stash sync asks first, then Net worth values your public tabs', async ({ overlay, fakeApp }) => {
  test.setTimeout(60_000)
  const searches: Array<string | undefined> = []
  fakeApp.site.reply = (url, body) => {
    const u = new URL(url)
    if (u.pathname === '/my-account') return { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    if (u.pathname.startsWith('/api/trade2/search/poe2/')) {
      // With item types left out, one search per category kept.
      const category = (JSON.parse(body ?? '{}') as { query?: { filters?: { type_filters?: { filters?: { category?: { option?: string } } } } } })
        .query?.filters?.type_filters?.filters?.category?.option
      searches.push(category)
      const hits = LISTINGS.filter(l => !category || categoryOf(l) === category)
      return { status: 200, headers: RATE, body: JSON.stringify({ id: `q-${category ?? 'all'}`, total: hits.length, result: hits.map(l => l.id) }) }
    }
    if (u.pathname.startsWith('/api/trade2/fetch/')) {
      const ids = decodeURIComponent(u.pathname.split('/fetch/')[1]).split(',')
      return { status: 200, headers: RATE, body: JSON.stringify({ result: LISTINGS.filter(l => ids.includes(l.id)) }) }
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
  // Item types left out are never searched: only the three this stash has
  // stay in (each search waits 5 s, to go easy on the site).
  const chips = settings.locator('[data-poe2-stash-exclude]')
  // Rare and magic gear is left out by default: counted again here, so the
  // fixture's rare rings count.
  await expect(chips.locator('[data-exclude="nonunique"]')).toHaveAttribute('aria-pressed', 'true')
  await chips.locator('[data-exclude="nonunique"]').click()
  await expect(chips.locator('[data-exclude="nonunique"]')).toHaveAttribute('aria-pressed', 'false')
  for (const key of LEFT_OUT) {
    await chips.locator(`[data-exclude="${key}"]`).click()
    await expect(chips.locator(`[data-exclude="${key}"]`)).toHaveAttribute('aria-pressed', 'true')
  }
  await expect(chips.locator('[data-exclude="gem"]')).toHaveAttribute('aria-pressed', 'false')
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
  await expect(tabs.filter({ hasText: 'gem' })).toHaveCount(1, { timeout: 30_000 })
  await expect(panel.locator('[data-poe2-stash-total]')).toBeVisible()
  await expect(panel).toContainText('20 items in')
  await tabs.filter({ hasText: '4Q' }).click()
  await tabs.filter({ hasText: 'gem' }).click()
  const rows = panel.locator('[data-poe2-stash-row]')
  await expect(rows.filter({ hasText: 'Phoenix Turn' })).toHaveCount(1)
  await expect(rows.filter({ hasText: 'Uncut Skill Gem' }).first()).toBeVisible()
  // Unpriced items say so (a rare shows its name: the Sapphire Ring); every
  // row's name has the item tooltip.
  await expect(rows.filter({ hasText: 'Phoenix Turn' })).toContainText('no note')
  await expect(rows.first().locator('[data-item-tip]')).toHaveCount(1)
  await expect(overlay.page.locator('[data-poe2-stash-read]')).toContainText('from the trade site')
  // Sync now waits 15 minutes after a sync.
  await expect(syncNow).toBeDisabled()
  await expect(syncNow).toContainText(/Sync now in 1[45] min/)
  await overlay.snap('poe2 stash after a sync')
  // One search per category kept, none for those left out.
  expect(searches).toEqual(['accessory', 'gem', 'map'])
  await expect(panel).toContainText('not counted (left out in Settings)')
})
