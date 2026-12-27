// First-run help in the overlay (renderer/src/web/woke/tab-bar/welcome.ts):
// the welcome card on the first open after setup, then the rail's buttons
// named beside them for a few opens.
import { test, expect } from './harness'
import { newsInGame } from '../../renderer/src/web/woke/tab-bar/news'
import { ALL_NEWS } from './news-all'
import { MODULES } from './woke-modules'

// The fake game boots PoE 1: PoE 2's lines show in PoE 2 only.
const NEWS = ALL_NEWS.filter(n => newsInGame(n, 'poe1'))

test('first open after setup: the welcome card, then the rail names its buttons', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the toolbar and its welcome card (crates/dock)')
  await overlay.boot({ patch: c => { c.woke.welcome = { due: true, labelOpens: 2 } } })
  const page = overlay.page
  // Nothing while playing.
  await expect(page.locator('[data-welcome-card]')).toHaveCount(0)

  await overlay.pressHotkey(overlay.config.overlayKey)
  const card = page.locator('[data-welcome-card]')
  await expect(card).toBeVisible()
  await expect(card.getByText('Price the item under your cursor')).toBeVisible()
  await expect(card.locator('kbd', { hasText: 'Space' }).first()).toBeVisible()
  await overlay.snap('welcome card beside the rail')
  // Hovering the buttons it points at keeps it up.
  await page.locator('[aria-label="All tools"]').hover()
  await page.waitForTimeout(400)
  await expect(card).toBeVisible()

  await card.getByRole('button', { name: 'Got it' }).click()
  await expect(card).toHaveCount(0)
  await expect.poll(() => fakeApp.readConfig()?.woke?.welcome?.due).toBe(false)
  // The names wait for the next open.
  const labels = page.locator('[data-rail-label]')
  await expect(labels).toHaveCount(0)

  // Two opens with the names, then none.
  for (let i = 0; i < 2; i++) {
    fakeApp.focusGame(true)
    await overlay.pressHotkey(overlay.config.overlayKey)
    await expect(labels).toHaveText(['All tools', 'Settings', /Search/])
    if (i === 0) await overlay.snap('rail buttons named')
  }
  fakeApp.focusGame(true)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(page.locator('[aria-label="All tools"]')).toBeVisible()
  await expect(labels).toHaveCount(0)
  await expect(card).toHaveCount(0)
})

test('opening a tool puts the welcome card away', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the toolbar and its welcome card (crates/dock)')
  await overlay.boot({ overlayActive: true, patch: c => { c.woke.welcome = { due: true, labelOpens: 0 } } })
  const page = overlay.page
  const card = page.locator('[data-welcome-card]')
  await expect(card).toBeVisible()
  await page.getByRole('button', { name: 'All tools' }).click()
  await page.locator('[data-w-popup]').getByRole('button', { name: 'Net worth', exact: true }).click()
  await expect(page.locator('[data-nw-sign-in]')).toBeVisible()
  await expect(card).toHaveCount(0)
  await expect.poll(() => fakeApp.readConfig()?.woke?.welcome?.due).toBe(false)
})

test('the welcome card\'s Try it opens search on a real query', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the toolbar and its welcome card (crates/dock)')
  await overlay.boot({ overlayActive: true, patch: c => { c.woke.welcome = { due: true, labelOpens: 0 } } })
  const page = overlay.page
  const card = page.locator('[data-welcome-card]')
  await card.locator('[data-welcome-try]').click()
  await expect(card).toHaveCount(0)
  await expect(overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('mageblood')
  await expect.poll(() => fakeApp.readConfig()?.woke?.welcome?.due).toBe(false)
})

// PoE 2: the first thing every new player sees on Dec 11. Same card and
// rail names; only lines and tools that work in PoE 2.
const inPoe2 = (type: string) => MODULES.find(m => m.widgetTypes.includes(type))?.games?.includes('poe2') ?? false

test('PoE 2: the welcome card names only what runs in PoE 2, then the rail names its buttons', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the toolbar and its welcome card (crates/dock)')
  await overlay.boot({ game: 'poe2', patch: c => { c.woke.welcome = { due: true, labelOpens: 1 } } })
  const page = overlay.page
  await overlay.pressHotkey(overlay.config.overlayKey)
  const card = page.locator('[data-welcome-card]')
  await expect(card).toBeVisible()
  await expect(card.getByText('Price the item under your cursor')).toBeVisible()
  await expect(card.getByText(/Search any price, tool or setting/)).toBeVisible()
  await expect(card.locator('kbd', { hasText: 'Space' }).first()).toBeVisible()
  await expect(card.getByText(/All tools\. Pin the ones you use/)).toBeVisible()
  await expect(card.getByText(/Settings: hotkeys, league/)).toBeVisible()
  // The fresh rail's starter tools all run in PoE 2.
  const starters = await page.locator('[data-starter-pin]').evaluateAll(es => es.map(e => e.getAttribute('data-starter-pin')!))
  expect(starters.length).toBe(5)
  expect(starters.filter(t => !inPoe2(t))).toEqual([])
  await overlay.snap('PoE 2 welcome card beside the rail')

  await card.getByRole('button', { name: 'Got it' }).click()
  await expect(card).toHaveCount(0)
  fakeApp.focusGame(true)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(page.locator('[data-rail-label]')).toHaveText(['All tools', 'Settings', /Search/])
  await overlay.snap('PoE 2 rail buttons named')
})

test('PoE 2: Try it opens search on Mageblood, from PoE 2\'s own data', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the toolbar and its welcome card (crates/dock)')
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: c => { c.woke.welcome = { due: true, labelOpens: 0 } } })
  const page = overlay.page
  await page.locator('[data-welcome-card] [data-welcome-try]').click()
  const search = overlay.widget('woke-search')
  await expect(search.getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('mageblood')
  // PoE 2's Mageblood is a "Unique belt" (PoE 1's row says "Unique Accessory").
  await expect(search.getByText('Unique belt').first()).toBeVisible()
  await expect(search.getByText('Unique Accessory')).toHaveCount(0)
  await expect.poll(() => fakeApp.readConfig()?.woke?.welcome?.due).toBe(false)
})

test('players who updated get no welcome card', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true })
  await expect(overlay.page.locator('[aria-label="All tools"]')).toBeVisible()
  await expect(overlay.page.locator('[data-welcome-card]')).toHaveCount(0)
  await expect(overlay.page.locator('[data-rail-label]')).toHaveCount(0)
})

// ---- What's new (tab-bar/news.ts) ----

test('All tools counts what is new; pointing at a tool clears its seal; Net worth is there from the start', async ({ overlay, fakeApp }) => {
  await overlay.boot({ overlayActive: true, whatsNew: true })
  const page = overlay.page
  const count = page.locator('[data-news-count]')
  // Search is one window and the price check a popup: neither has a row in All
  // tools, so their lines show only in the dock. A line that opens a Settings
  // page for a tool with a row (Sessions) still seals that row.
  const tools = new Set(NEWS.filter(n => n.wmType !== 'woke-search' && n.wmType !== 'price-check').map(n => n.wmType)).size
  // Read from NEWS, so adding a line breaks nothing: the launcher shows a tool's first unseen line.
  const tool = NEWS.find(n => !['woke-search', 'price-check', 'settings', 'woke-net-worth'].includes(n.wmType))!
  const toolNews = NEWS.filter(n => n.wmType === tool.wmType)
  await expect(count).toHaveText(String(tools))
  await page.getByRole('button', { name: 'All tools' }).click()
  const row = (name: string) => page.locator('div').filter({ has: page.getByRole('button', { name, exact: true }) }).last()
  await expect(row('Net worth').locator('[data-news-seal]')).toBeVisible()
  await expect(row(tool.name).locator('[data-news-seal]')).toBeVisible()
  await overlay.snap('All tools with new seals')
  await page.getByRole('button', { name: tool.name, exact: true }).hover()
  await expect(page.getByText(toolNews[0].note.replace(/^New: /, ''), { exact: false })).toBeVisible()
  // Only the line shown counts as read; another line of its keeps the seal.
  await expect(row(tool.name).locator('[data-news-seal]')).toHaveCount(toolNews.length > 1 ? 1 : 0)
  await expect(count).toHaveText(String(toolNews.length > 1 ? tools : tools - 1))
  // Net worth opens like any tool, asking to sign in; nothing went to the site.
  await page.getByRole('button', { name: 'Net worth', exact: true }).click()
  await expect(page.locator('[data-nw-sign-in]')).toContainText('No bans are known')
  expect(fakeApp.site.requests.filter(u => u.includes('pathofexile.com'))).toEqual([])
  // Saved once you're back in the game.
  await page.evaluate(() => window.dispatchEvent(new Event('blur')))
  await expect.poll(() => fakeApp.readConfig()?.woke?.seenNews ?? []).toContain(toolNews[0].id)
})

test('a fresh install has nothing new', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true })
  await expect(overlay.page.getByRole('button', { name: 'All tools' })).toBeVisible()
  await expect(overlay.page.locator('[data-news-count]')).toHaveCount(0)
})

// ---- Starter pins (tab-bar/tools.ts pickStarterPins) ----

test('a fresh install starts with tools on the rail, loaded only once clicked', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the toolbar and its welcome card (crates/dock)')
  await overlay.boot({ overlayActive: true, patch: c => { c.woke.welcome = { due: true, labelOpens: 0 } } })
  const page = overlay.page
  const starters = page.locator('[data-starter-pin]')
  await expect(starters).toHaveCount(5)
  await expect(page.locator('[data-starter-pin="woke-market-tracker"]')).toBeVisible()
  // Nothing placed yet.
  expect(overlay.config.widgets.some((w: { wmType: string }) => w.wmType === 'woke-market-tracker')).toBe(false)
  await overlay.snap('starter pins on a fresh rail')

  await page.locator('[data-starter-pin="woke-market-tracker"]').click()
  await expect(page.getByRole('button', { name: 'Market', exact: true })).toHaveClass(/open/)
  await expect(starters).toHaveCount(4)
  await expect.poll(() => {
    const c = fakeApp.readConfig()
    const market = c?.widgets.find((w: { wmType: string }) => w.wmType === 'woke-market-tracker')
    const menu = c?.widgets.find((w: { wmType: string }) => w.wmType === 'menu')
    return !!market && menu.pinned.includes(market.wmId) && !menu.starterPins.includes('woke-market-tracker')
  }).toBe(true)
})

test('a starter tool a fresh config already places is pinned at once', async ({ overlay }) => {
  // Leveling picks: Regex library is in the five, and a fresh config places it.
  await overlay.boot({ overlayActive: true, off: ['market', 'map-mods', 'atlas', 'trade', 'scarab-flip', 'trade-searches'], patch: c => { c.woke.welcome = { due: true, labelOpens: 0 } } })
  const page = overlay.page
  await expect(page.locator('[data-starter-pin]')).toHaveCount(4)
  await expect(page.locator('[data-starter-pin="woke-regex-library"]')).toHaveCount(0)
  await expect(page.getByRole('button', { name: 'Regex library', exact: true })).toBeVisible()
})

test('players who updated keep their rail as it was', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true })
  await expect(overlay.page.getByRole('button', { name: 'All tools' })).toBeVisible()
  await expect(overlay.page.locator('[data-starter-pin]')).toHaveCount(0)
})
