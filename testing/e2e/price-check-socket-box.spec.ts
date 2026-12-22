// Asking for sockets or links the item hasn't got (Guy's picks A + A, 22 Dec).
// PoE 2: a Sockets box on all gear (an Artificer's Orb for its label), 0 and off
// with no sockets; Corrupted is left alone. PoE 1: a Links box on body armour and
// two-handers with 2+ sockets, at its own links and off under 5.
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

test('PoE 2: a unique focus with no sockets asks for 2, Corrupted untouched', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade2')
  await overlay.boot({ game: 'poe2', patch: poeLook })
  await overlay.copyItem('poe2/UniqueItem.txt')
  const win = overlay.page.locator('#price-window')
  const box = win.locator('[data-socket-box]')
  const label = box.locator('.w-poe-nlab')
  await expect(box.locator('input')).toHaveValue('0')
  await expect(label).toHaveAttribute('aria-pressed', 'false')
  await expect(label).toHaveAttribute('aria-label', 'Sockets')
  await expect(label).not.toContainText('Sockets')
  const corrupted = win.locator('[data-corrupted-chip]')
  await expect(corrupted).toHaveAttribute('data-search', 'not-corrupted')
  await overlay.snap('poe2 sockets box off')

  // Two clicks on the arrow: 2 sockets, the box on; Corrupted stays Not.
  await box.getByRole('button', { name: 'More' }).click()
  await box.getByRole('button', { name: 'More' }).click()
  await expect(box.locator('input')).toHaveValue('2')
  await expect(label).toHaveAttribute('aria-pressed', 'true')
  await expect(corrupted).toHaveAttribute('data-search', 'not-corrupted')
  await expect(win.locator('form > .w-poe-row', { hasText: 'Augmentable Sockets' })).toHaveCount(0)
  await overlay.snap('poe2 sockets box 2')
  await search(overlay.page)
  await expect.poll(() => searches().at(-1)?.query?.filters?.equipment_filters?.filters?.rune_sockets).toEqual({ min: 2 })
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a 3-link Carcass Jack shows Links 3, off, and asks for 6; a 4-link helmet has none', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade')
  await overlay.boot({ patch: poeLook })
  await overlay.copyItem('items/unique-carcass-jack-foulborn.txt')
  const win = overlay.page.locator('#price-window')
  const links = win.locator('[data-links-tile]')
  await expect(links.locator('input')).toHaveValue('3')
  await expect(links.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'false')
  await expect(win.locator('[data-socket-box]')).toHaveCount(0)
  await overlay.snap('poe1 links box off')

  for (let i = 0; i < 3; i++) await links.getByRole('button', { name: 'More' }).click()
  await expect(links.locator('input')).toHaveValue('6')
  await expect(links.locator('.w-poe-nlab')).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('poe1 links box 6')
  await search(overlay.page)
  await expect.poll(() => searches().at(-1)?.query?.filters?.socket_filters?.filters?.links).toEqual({ min: 6 })

  // A helmet can't be 5-linked: no Links box on a 4-link Hale Negator.
  await overlay.copyItem('items/unique-hale-negator.txt')
  await expect(win.getByText('Hale Negator').first()).toBeVisible()
  await expect(links).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
