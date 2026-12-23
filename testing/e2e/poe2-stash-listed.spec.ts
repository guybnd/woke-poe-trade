// PoE 2 parity pick "listed": stash sync's public-tab items with a price note
// are your listings. Net worth › Listed shows them as PoE 1 shows Faustus's
// (days listed, ask against poe.ninja, Still cheapest?), and the price check
// of one of them reads "Listed in your public tab" with set-price suggestions
// in exalts. Real, sanitised trade2 fetch replies: ten Gold Rings priced in
// their tabs (~b/o 1 regal...) and ten unpriced items.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES, pressButton } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const fetchFile = (name: string) => JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-trade2', name), 'utf8')) as { result: Array<{ id: string }> }
type Listing = { id: string, item: { baseType: string } }
const LISTINGS = [...fetchFile('fetch-stash-unpriced.json').result, ...fetchFile('fetch-gold-rings.json').result] as Listing[]
// The trade site's top category of each item; the sync searches each kept one
// (5 s apart), so every other category is left out (as poe2-stash-sync.spec.ts does).
const categoryOf = (l: Listing) => /Ring$/.test(l.item.baseType) ? 'accessory' : /Gem/.test(l.item.baseType) ? 'gem' : /Waystone|Ultimatum/.test(l.item.baseType) ? 'map' : 'currency'
const LEFT_OUT = ['weapon', 'armour', 'jewel', 'flask', 'card', 'sanctum.relic', 'currency']
const RATE = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '300:1:1', 'x-rate-limit-ip-state': '0:1:0' }
const SLOW = { timeout: 30_000 }

// The listed Eagle Coil as PoE 2 copies it (its mods from the same fetch reply).
const EAGLE_COIL = `Item Class: Rings
Rarity: Rare
Eagle Coil
Gold Ring
--------
Requires: Level 54
--------
Item Level: 75
--------
{ Implicit Modifier }
8(6-15)% increased Rarity of Items found
--------
{ Prefix Modifier "Honed" (Tier: 6) — Damage, Physical, Attack }
Adds 4(4-6) to 11(8-11) Physical Damage to Attacks
{ Prefix Modifier "Stout" (Tier: 4) — Life }
+62(60-69) to maximum Life
{ Suffix Modifier "of the Jaguar" (Tier: 2) — Attribute }
+28(28-30) to Dexterity
{ Suffix Modifier "of the Rainbow" (Tier: 1) — Elemental, Resistance }
+16(15-16)% to all Elemental Resistances
`

// Stash sync's state (on, left-out categories, its cooldown) stays in main
// after this test: poe2-stash-sync.spec.ts must start without it.
test.use({ ownApp: true })

test('PoE 2: Listed shows your priced public-tab items, and the price check knows one is yours', async ({ overlay, fakeApp }) => {
  test.setTimeout(90_000)
  fakeApp.site.reply = (url, body) => {
    const u = new URL(url)
    if (u.pathname === '/my-account') return { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    if (u.pathname.startsWith('/api/trade2/search/poe2/')) {
      const category = (JSON.parse(body ?? '{}') as { query?: { filters?: { type_filters?: { filters?: { category?: { option?: string } } } } } })
        .query?.filters?.type_filters?.filters?.category?.option
      const hits = LISTINGS.filter(l => !category || categoryOf(l) === category)
      return { status: 200, headers: RATE, body: JSON.stringify({ id: `q-${category ?? 'all'}`, total: hits.length, result: hits.map(l => l.id) }) }
    }
    if (u.pathname.startsWith('/api/trade2/fetch/')) {
      const ids = decodeURIComponent(u.pathname.split('/fetch/')[1]).split(',')
      return { status: 200, headers: RATE, body: JSON.stringify({ result: LISTINGS.filter(l => ids.includes(l.id)) }) }
    }
    return null
  }
  const trade = await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })

  // Net worth with stash sync on (its warning confirmed).
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  await settings.getByRole('switch', { name: 'Net worth' }).click()
  await settings.getByRole('button', { name: 'Turn on' }).click()
  await expect(settings.getByText('Signed in as Tester#1234')).toBeVisible()
  await settings.getByRole('switch', { name: 'PoE 2 stash sync' }).click()
  await settings.locator('[data-poe2-stash-confirm-on]').click()
  const chips = settings.locator('[data-poe2-stash-exclude]')
  // Rare and magic gear is left out by default: counted again, so the rare rings count.
  await chips.locator('[data-exclude="nonunique"]').click()
  await expect(chips.locator('[data-exclude="nonunique"]')).toHaveAttribute('aria-pressed', 'false')
  for (const key of LEFT_OUT) {
    await chips.locator(`[data-exclude="${key}"]`).click()
    await expect(chips.locator(`[data-exclude="${key}"]`)).toHaveAttribute('aria-pressed', 'true')
  }
  await settings.getByTitle('Close').first().click()

  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
  await expect(overlay.page.locator('[data-poe2-stash]')).toBeVisible()
  await overlay.page.locator('[data-poe2-stash-sync]').click()
  await expect(overlay.page.locator('[data-poe2-stash-tab]').filter({ hasText: 'gem' })).toHaveCount(1, SLOW)

  // Listed: the ten priced rings, none of the unpriced items.
  await overlay.page.locator('[data-poe2-view]').getByText('Listed', { exact: true }).click()
  const listed = overlay.page.locator('[data-listed]')
  await expect(listed.locator('[data-listed-poe2-source]')).toContainText('synced hourly, so listed days are rough')
  const rows = listed.locator('[data-listed-row]')
  await expect(rows).toHaveCount(10, SLOW)
  await expect(listed).not.toContainText('Uncut Skill Gem')
  await expect(listed).toContainText('10 listings')
  // Days since the trade site listed it; long-listed ones are stale.
  const hate = rows.filter({ hasText: 'Hate Hold' })
  await expect(hate.locator('td').last()).toHaveText(/^\d+d/)
  await expect(listed.locator('[data-listed-stale]')).toBeVisible()
  // The ask in PoE 2's unit, never a raw tag; each row has the item tooltip.
  await expect(rows.filter({ hasText: 'Eagle Coil' })).toContainText('1 regal')
  await expect(rows.filter({ hasText: 'Honour Grasp' })).toContainText('1 transmute')
  await expect(rows.first().locator('[data-item-tip]')).toHaveCount(1)
  // Still cheapest?: a rare with its mods gets the price check button.
  await expect(rows.filter({ hasText: 'Eagle Coil' }).locator('[data-listed-reprice]')).toBeVisible()
  await overlay.snap('poe2 listed view')

  // The price check of the listed ring: the bar says it's in your public tab.
  // Back in the game (the overlay hides), where Ctrl+D works.
  fakeApp.focusGame(true)
  await overlay.copyItem(EAGLE_COIL)
  const panel = overlay.widget('price-check')
  const bar = overlay.page.locator('[data-listed-bar]')
  await expect(bar).toBeVisible(SLOW)
  await expect(bar.locator('[data-listed-bar-where]')).toHaveText('Listed in your public tab')
  await expect(bar.locator('[data-listed-bar-item]')).toHaveText('Eagle Coil')
  await expect(bar.locator('[data-listed-bar-tab]')).toHaveText('in ~sell 3 · col 12, row 9')
  await expect(bar.locator('[data-listed-bar-ask]')).toHaveText('1 regal')
  const searchButton = panel.getByRole('button', { name: 'Search', exact: true })
  if (await searchButton.isVisible()) await pressButton(searchButton)
  await expect.poll(() => trade.fetches.length, SLOW).toBeGreaterThan(0)
  // The cheapest real ask is 4 exalted (the 3 ex one is bait). Your 1 regal
  // already asks less than both, now that PoE 2's own orbs have a rate (bug
  // hunt 11 Dec): no "Set 4 ex (match)" or "Set 3 ex (under)" button to lower
  // it to. (Before, a regal had no rate and both showed.)
  await expect(panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')).toHaveCount(5, SLOW)
  await expect(bar.locator('[data-listed-bar-match]')).toHaveCount(0)
  await expect(bar.locator('[data-listed-bar-under]')).toHaveCount(0)
  await expect(bar.getByLabel("Your price's currency")).toHaveValue('divine')
  await expect(panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')).toHaveCount(5, SLOW)
  await overlay.snap('poe2 price check listed bar')
})
