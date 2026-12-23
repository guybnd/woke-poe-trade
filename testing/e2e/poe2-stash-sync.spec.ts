// PoE 2 stash sync (experimental): turned on in Settings after its warning,
// then Net worth in PoE 2 reads your public tabs from a fake PoE 2 trade site
// (real, sanitised trade2 fetch replies) and values them. Each item row has
// the item tooltip; Sync now then waits out its 15-minute cooldown. The
// Stash view is PoE 1's window (pick A, 2026-12-17): with two earlier syncs
// in the history, the chart, Per hour, Since last sync, Where it is, the tab
// labels and the item table show.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { POE2_LEAGUE, poe2League, routePoe2 } from './poe2-world'
import { siteDir } from './site-snap'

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
  // Two earlier syncs in the history main keeps (poe2-stash-history.ts): the
  // last one held this same stash but 1 Uncut Skill Gem (Level 13) and 3
  // Inscribed Ultimatums. Counts by line key (poe2-ledger.ts lineKey):
  // currency-framed items stack by name, others are one line each.
  type Full = { id: string, item: { frameType: number, name: string, typeLine: string, stackSize?: number } }
  const counts: Record<string, number> = {}
  for (const l of LISTINGS as unknown as Full[]) {
    const key = l.item.frameType === 5 || l.item.frameType === 6 ? `${l.item.frameType}|${l.item.name}|${l.item.typeLine}` : `id|${l.id}`
    counts[key] = (counts[key] ?? 0) + (l.item.stackSize ?? 1)
  }
  counts['5||Uncut Skill Gem (Level 13)'] = 1
  counts['5||Inscribed Ultimatum'] = 3
  const now = Date.now()
  const histDir = path.join(fakeApp.opts.userData, 'woke-personal-poe2', 'poe2-stash')
  fs.mkdirSync(histDir, { recursive: true })
  fs.writeFileSync(path.join(histDir, `${POE2_LEAGUE}.history.json`), JSON.stringify({
    version: 1,
    league: POE2_LEAGUE,
    points: [
      { at: now - 2 * 3_600_000, chaos: 40, divine: 300, byKind: { Gems: 40 } },
      { at: now - 3_600_000, chaos: 55, divine: 300, byKind: { Gems: 55 }, counts }
    ]
  }))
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
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
  const panel = overlay.page.locator('[data-poe2-stash]')
  await expect(panel).toBeVisible()
  const syncNow = overlay.page.locator('[data-poe2-stash-sync]')
  await syncNow.click()

  // The tabs from the real replies, as PoE 1's tab labels: 4Q, gem, chance and the ring tabs.
  const tabs = panel.locator('[data-poe2-stash-tab]')
  await expect(tabs.filter({ hasText: 'gem' })).toHaveCount(1, { timeout: 30_000 })
  await expect(panel.locator('[data-poe2-stash-total]')).toBeVisible()
  // The ten Gold Rings have a price note but no poe.ninja price: counted, not valued.
  await expect(panel.locator('[data-poe2-priced]')).toHaveText('10 priced')
  // Only public tabs are read: a cue, its sentence on hover.
  const cues = panel.locator('[data-poe2-stash-note]')
  await expect(cues).toContainText('public tabs')
  await expect(cues.locator('[title*="Only public tabs are read"]')).toHaveCount(1)
  // PoE 1's item table, each row with its item tooltip. Nothing in this
  // stash has a poe.ninja price (rare rings, uncut gems): listed once Show
  // is clicked.
  const rows = panel.locator('[data-nw-row]')
  // The website's picture has live prices, so some rows are priced.
  if (siteDir) return await overlay.snap('poe2 stash after a sync')
  await expect(rows).toHaveCount(0)
  await expect(panel.locator('[data-poe2-unpriced]')).toContainText('18 no price')
  await panel.locator('[data-poe2-unpriced]').click()
  await expect(rows.filter({ hasText: 'Uncut Skill Gem' }).first()).toBeVisible()
  await expect(rows.filter({ hasText: 'Phoenix Turn' })).toHaveCount(1)
  await expect(rows.first().locator('[data-item-tip]')).toHaveCount(1)
  // A tab label filters the table.
  await tabs.filter({ hasText: 'gem' }).click()
  await expect(rows.filter({ hasText: 'Phoenix Turn' })).toHaveCount(0)
  await expect(rows.filter({ hasText: 'Uncut Skill Gem' }).first()).toBeVisible()
  await panel.getByRole('button', { name: 'All tabs' }).click()
  // The window's views are tabs with PoE 1's names and order (WOKEPOET-1095, pick A).
  await expect(overlay.page.locator('[data-poe2-view]').getByRole('tab')).toHaveText(['Holdings', 'Sales', 'Listed'])
  // No Share column: every row stays one line high (Share is a hairline under Total).
  await expect(panel.getByRole('columnheader', { name: /Share/ })).toHaveCount(0)
  const heights = await rows.evaluateAll(rs => rs.map(r => r.getBoundingClientRect().height))
  expect(Math.max(...heights) - Math.min(...heights)).toBeLessThan(2)
  // The footer cues are icons with their sentence in the hover.
  await expect(cues.locator('[data-foot-cue] i.fa-globe')).toHaveCount(1)

  // This sync joined the two in the history: the chart draws, and Since
  // last sync names what came and went.
  await expect(panel.locator('[data-poe2-chart] svg').first()).toBeVisible({ timeout: 15_000 })
  const since = panel.locator('[data-poe2-since]')
  await expect(since.locator('[data-poe2-change]').filter({ hasText: '+1 Uncut Skill Gem (Level 13)' })).toHaveCount(1)
  await expect(since.locator('[data-poe2-change]').filter({ hasText: '−2 Inscribed Ultimatum' })).toHaveCount(1)
  await expect(since.locator('[data-poe2-change] [data-item-tip]').first()).toBeVisible()
  // The sync before was saved without its prices (an older version): what came
  // and went is listed, but no gain or loss is made up from the two totals.
  await expect(since.locator('[data-poe2-since-total]')).toHaveCount(0)
  await expect(panel.locator('[data-poe2-today]')).toHaveCount(0)
  await expect(panel.locator('[data-poe2-rate-moves]')).toHaveCount(0)
  await expect(panel.locator('[data-poe2-per-hour]')).toContainText('Per hour')
  // Where it is counts priced items only: none here (its rows are in net-worth-poe2-ledger.test.ts).
  await expect(panel.locator('[data-poe2-where-none]')).toBeVisible()
  // The footer's age: just read, with poe.ninja's beside it; the sentence is in its hover.
  const age = overlay.page.locator('[data-poe2-stash-read]')
  await expect(age).toContainText('just now')
  await expect(age).toHaveAttribute('title', /Public tabs read/)
  await expect(age.locator('[data-read-dot]')).toHaveAttribute('data-tone', 'fresh')
  // Sync now waits 15 minutes after a sync.
  await expect(syncNow).toBeDisabled()
  await expect(syncNow).toContainText(/Sync now in 1[45] min/)
  // The table scrolls in its own box: the trade allowance under it stays in the window.
  await expect(overlay.page.locator('[data-goto-spot="trade-allowance"]')).toBeInViewport()
  await overlay.snap('poe2 stash after a sync')
  // One search per category kept, none for those left out.
  expect(searches).toEqual(['accessory', 'gem', 'map'])
  await expect(cues).toContainText('not counted (left out in Settings)')
  // The history file now holds this sync too, with its counts.
  const hist = JSON.parse(fs.readFileSync(path.join(histDir, `${POE2_LEAGUE}.history.json`), 'utf8')) as { points: Array<{ counts?: Record<string, number> }> }
  expect(hist.points).toHaveLength(3)
  expect(hist.points[2].counts?.['5||Uncut Skill Gem (Level 13)']).toBe(2)
})
