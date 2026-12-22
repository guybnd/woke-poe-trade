// Asking for sockets or links the item hasn't got (Guy's picks A + A, 22 Dec).
// PoE 2: a Sockets box on all gear, 0 and off with no sockets; past what the
// base holds uncorrupted, Corrupted leaves Not. PoE 1: a Links box on gear with
// 2+ sockets, at its own links and off under 5.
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

test('PoE 2: a unique focus with no sockets asks for 2, and Corrupted moves to Any', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade2')
  await overlay.boot({ game: 'poe2', patch: poeLook })
  await overlay.copyItem('poe2/UniqueItem.txt')
  const win = overlay.page.locator('#price-window')
  const box = win.locator('[data-socket-box]')
  const label = box.locator('.w-poe-nlab')
  await expect(box.locator('input')).toHaveValue('0')
  await expect(label).toHaveAttribute('aria-pressed', 'false')
  const corrupted = win.locator('[data-corrupted-chip]')
  await expect(corrupted).toHaveAttribute('data-search', 'not-corrupted')
  await overlay.snap('poe2 sockets box off')

  // Two clicks on the arrow: 2 sockets, the box on, and Corrupted off Not.
  await box.getByRole('button', { name: 'More' }).click()
  await box.getByRole('button', { name: 'More' }).click()
  await expect(box.locator('input')).toHaveValue('2')
  await expect(label).toHaveAttribute('aria-pressed', 'true')
  await expect(corrupted).toHaveAttribute('data-search', 'any')
  await expect(win.locator('form > .w-poe-row', { hasText: 'Augmentable Sockets' })).toHaveCount(0)
  await overlay.snap('poe2 sockets box 2')
  await search(overlay.page)
  await expect.poll(() => searches().at(-1)?.query?.filters?.equipment_filters?.filters?.rune_sockets).toEqual({ min: 2 })
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a 4-link Hale Negator shows Links 4, off, and asks for 6', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade')
  await overlay.boot({ patch: poeLook })
  await overlay.copyItem('items/unique-hale-negator.txt')
  const win = overlay.page.locator('#price-window')
  const links = win.locator('[data-links-tile]')
  await expect(links.locator('input')).toHaveValue('4')
  await expect(links.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'false')
  await expect(win.locator('[data-socket-box]')).toHaveCount(0)
  await overlay.snap('poe1 links box off')

  await links.getByRole('button', { name: 'More' }).click()
  await links.getByRole('button', { name: 'More' }).click()
  await expect(links.locator('input')).toHaveValue('6')
  await expect(links.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('poe1 links box 6')
  await search(overlay.page)
  await expect.poll(() => searches().at(-1)?.query?.filters?.socket_filters?.filters?.links).toEqual({ min: 6 })
  expect(overlay.errors).toEqual([])
})
