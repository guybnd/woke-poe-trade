// Guy's compact price check picks (12 Dec, from his PoE 2 Rampart Raptor screenshot):
// - the facts (loot filter mark, dust, premiums) ride the switches' row: two lines under the name, not three;
// - "Mods N of M" counts the lines on show, the box says "All", hidden filters are "+N hidden" up top,
//   and there is no second Collapse under the list;
// - a one-damage-type weapon shows its DPS once (no "phys" line repeating it), APS/crit name their low/high on hover;
// - the bar over the listings uses the window's label font, and each price says its coin (ex, c, div).
import { test, expect } from './harness'
import type { Page } from '@playwright/test'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
}

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

// PoE 1 trade: three swords at 1 chaos, 2 chaos and 1 divine.
async function fakePoe1Trade (page: Page) {
  const prices = [[1, 'chaos'], [2, 'chaos'], [1, 'divine']] as const
  await page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: prices.length, result: prices.map((_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map(id => {
        const [amount, currency] = prices[Number(id.slice(1))]
        return {
          id,
          item: { ilvl: 84, frameType: 2, name: 'Listed', typeLine: 'Reaver Sword', explicitMods: [] },
          listing: { indexed: new Date().toISOString(), fee: 1, price: { amount, currency }, account: { name: `seller${id}`, lastCharacterName: `char${id}` } }
        }
      })
    })
  }))
}

const CASES = [
  { game: 'poe1' as const, item: 'items/rare-sword-local-phys.txt' },
  { game: 'poe2' as const, item: 'poe2/RareFlail.txt' }
]

for (const c of CASES) {
  test(`${c.game}: compact layout on a phys-only weapon`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    if (c.game === 'poe2') await routePoe2(overlay)
    else await fakePoe1Trade(overlay.page)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(c.item)
    const win = overlay.page.locator('#price-window')
    const head = win.locator('[data-stat-header]')
    await expect(head).toBeVisible({ timeout: 15_000 })

    // Two lines under the name: the facts sit inside line 2.
    const name = win.locator('.filter-name')
    await expect(name.locator('> .filter-name-facts')).toHaveCount(0)
    await expect(name.locator('.filter-name-line2 > .filter-name-facts')).toHaveCount(1)

    // One damage type: DPS once, no phys legend line. APS keeps its bar, with its low and high
    // on hover when a mod rolls it (the PoE 2 flail's 26% attack speed, the PoE 1 sword's 26%).
    await expect(head.locator('[data-cell="dps"]')).toBeVisible()
    await expect(head.locator('[data-cell="phys"]')).toHaveCount(0)
    const aps = head.locator('[data-cell="aps"]')
    await expect(aps).toBeVisible()
    await expect(aps).toHaveAttribute('title', /from [\d.]+ to [\d.]+|is at its max/)

    // The count is the mod lines on show and the tiles that search; one collapse, no bar under the list.
    const rows = win.locator('form [data-stat-row]')
    const shown = await rows.count()
    const tiles = await win.locator('[data-pc-top] [aria-pressed="true"]').count()
    await expect(win.getByText(new RegExp(`^(Mods )?\\d+ of ${shown + tiles}$`))).toBeVisible()
    await expect(win.locator('[data-all-box]')).toContainText('All')
    await expect(win.getByRole('button', { name: /^Collapse/ })).toHaveCount(0)
    const hidden = win.locator('[data-hidden-toggle]')
    if (await hidden.count()) {
      const n = Number((await hidden.innerText()).match(/\d+/)![0])
      await hidden.click()
      await expect(hidden).toHaveText(`Hide ${n}`)
      await expect(rows).toHaveCount(shown + n)
      await hidden.click()
      await expect(rows).toHaveCount(shown)
    }

    // A rare waits for Search. The mouse leaves the window first, so resting on Search
    // doesn't run the hover search before the click lands.
    const search = win.getByRole('button', { name: 'Search', exact: true })
    if (await search.count()) {
      await overlay.page.mouse.move(2, 2)
      await search.first().click()
    }

    // The listings bar is in the label font, like the rest of the window.
    const bar = win.locator('.w-pc-toolbar')
    await expect(bar).toBeVisible({ timeout: 15_000 })
    const [barFont, labelFont] = await Promise.all([
      bar.evaluate(el => getComputedStyle(el).fontFamily),
      win.evaluate(el => getComputedStyle(el).getPropertyValue('--w-label').trim())
    ])
    if (labelFont) expect(barFont.replace(/["']/g, '')).toContain(labelFont.replace(/["']/g, '').split(',')[0].trim())
    // Each priced row names its coin in a short word (pick B).
    const word = win.locator('[data-coin-word]').first()
    await expect(word).toBeVisible({ timeout: 15_000 })
    await expect(word).toHaveText(/^(ex|c|div)$/)
    await overlay.snap(`${c.game} compact price check`)
    expect(overlay.errors).toEqual([])
  })
}
