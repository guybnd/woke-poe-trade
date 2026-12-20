// Item lookup (polish round 2, pick A), both games: each tab has its site glyph
// and its hotkey as a key cap (only set keys), the key hints sit in the footer,
// and a page that fails to load shows a card with Try again. The test browser's
// <webview> fires no load events, so the failure is sent to it by hand.
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const SHAVS = 'Item Class: Body Armours\nRarity: Unique\nShavronne\'s Wrappings\nOccultist\'s Vestment\n--------\nItem Level: 80\n'

const keysOnly = (c: { widgets: Array<{ wmType: string, [k: string]: unknown }> }) => {
  const check = c.widgets.find(w => w.wmType === 'item-check')!
  check.wikiKey = 'Alt + W'
  check.poedbKey = null
}

async function checkLookup (overlay: Overlay, label: string) {
  const page = overlay.page
  const view = page.locator('webview:visible')
  await expect(view).toHaveAttribute('src', /wiki/, { timeout: 15_000 })
  const tabs = page.locator('[data-lookup-tabs]')
  const wiki = tabs.getByRole('tab', { name: /Wiki/ })
  const poedb = tabs.getByRole('tab', { name: /poedb/ })
  // Site glyphs on every tab; the key cap only where a key is set.
  await expect(wiki.locator('i.fa-book')).toHaveCount(1)
  await expect(poedb.locator('i.fa-database')).toHaveCount(1)
  await expect(wiki.locator('kbd')).toHaveText(['Alt', 'W'])
  await expect(poedb.locator('kbd')).toHaveCount(0)
  // The key hints are in the footer, not the title bar.
  await expect(page.getByText('Back to game')).toBeVisible()

  // A failed page: the card with Try again, then the grey bars as it loads again.
  await view.evaluate((el) => {
    el.dispatchEvent(new Event('did-start-loading'))
    el.dispatchEvent(Object.assign(new Event('did-fail-load'), { errorCode: -105, isMainFrame: true }))
  })
  const failed = page.locator('[data-lookup-failed]')
  await expect(failed).toContainText('didn\'t load')
  await expect(failed.getByRole('button', { name: /Open in your browser/ })).toBeVisible()
  await overlay.snap(`${label} item lookup failed`)
  await view.evaluate((el) => {
    (el as unknown as { reload?: () => void }).reload = () => el.dispatchEvent(new Event('did-start-loading'))
  })
  await page.locator('[data-lookup-retry]').click()
  await expect(failed).toHaveCount(0)
  await expect(page.locator('[data-lookup-placeholder]')).toBeVisible()
  await expect(page.locator('[data-lookup-loading]')).toHaveCount(1)
  await view.evaluate((el) => { el.dispatchEvent(new Event('dom-ready')) })
  await expect(page.locator('[data-lookup-placeholder]')).toHaveCount(0)
  await expect(page.locator('[data-lookup-loading]')).toHaveCount(1)
  await view.evaluate((el) => { el.dispatchEvent(new Event('did-stop-loading')) })
  await expect(page.locator('[data-lookup-loading]')).toHaveCount(0)
}

test('Item lookup in PoE 1: tab glyphs and key caps, footer keys, failure card with Try again', async ({ overlay }) => {
  await overlay.boot({ patch: keysOnly })
  await overlay.copyItem(SHAVS, 'Alt + W')
  await checkLookup(overlay, 'poe1')
})

test('Item lookup in PoE 2: tab glyphs and key caps, footer keys, failure card with Try again', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: c => { poe2League(c); keysOnly(c) } })
  await overlay.copyItem(poe2Item('UniqueMageblood'), 'Alt + W')
  await checkLookup(overlay, 'poe2')
})
