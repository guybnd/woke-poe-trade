// One level chip on gear (Guy, 22 Dec): the label turns it on or off, as
// before; right-click switches it between item level (at least) and level
// requirement (at most). No second chip in the header.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const poeLook = (config: any) => {
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe'
}

async function fakeTrade (page: Page, api: 'trade' | 'trade2'): Promise<() => any[]> {
  const searches: any[] = []
  page.on('request', (req) => {
    if (req.url().includes(`/api/${api}/search/`)) searches.push(req.postDataJSON())
  })
  if (api === 'trade2') {
    await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  }
  await page.route(`**/api/${api}/search/**`, (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  return () => searches
}

async function search (page: Page) {
  await page.locator('#price-window').getByRole('button', { name: 'Search', exact: true }).click()
}

for (const game of ['poe1', 'poe2'] as const) {
  const { fixture, ilvl, req } = game === 'poe1'
    ? { fixture: 'items/rare-sword-ele-chaos.txt', ilvl: '84', req: '68' }
    : { fixture: 'poe2/WandRareItem.txt', ilvl: '82', req: '90' }

  test(`${game}: a rare's one level chip shows iLvl, right-click swaps to Req ≤ and back`, async ({ overlay }) => {
    const searches = await fakeTrade(overlay.page, game === 'poe2' ? 'trade2' : 'trade')
    await overlay.boot({ game, patch: poeLook })
    await overlay.copyItem(fixture)
    const win = overlay.page.locator('#price-window')
    const chip = win.locator('[data-level-chip]')
    await expect(chip).toHaveCount(1)
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(chip.locator('input')).toHaveValue(ilvl)
    await expect(chip.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'false')
    await expect(chip).toHaveAttribute('title', /Right-click: filter by level requirement/)

    // Right-click: the same chip, now the level requirement, still off.
    await chip.click({ button: 'right' })
    await expect(chip).toHaveAttribute('data-level-kind', 'req')
    await expect(chip.locator('input')).toHaveValue(req)
    await expect(chip.locator('.w-poe-nlab')).toContainText('Req')
    await expect(chip.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'false')

    // Its label turns it on; the search asks for that level or lower.
    await chip.locator('.w-poe-nlab').click()
    await expect(chip.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'true')
    await overlay.snap(`${game} level chip on Req`)
    await search(overlay.page)
    await expect.poll(() => searches().at(-1)?.query?.filters?.req_filters?.filters?.lvl).toEqual({ max: Number(req) })
    expect(searches().at(-1)?.query?.filters?.[game === 'poe2' ? 'type_filters' : 'misc_filters']?.filters?.ilvl).toBeUndefined()

    // Right-click again: item level, still on; the level cap goes.
    await chip.click({ button: 'right' })
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(chip.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'true')
    await search(overlay.page)
    await expect.poll(() => searches().at(-1)?.query?.filters?.req_filters).toBeUndefined()
    expect(overlay.errors).toEqual([])
  })
}
