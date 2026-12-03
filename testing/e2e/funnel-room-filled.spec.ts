// The band bar + listing funnel under the price check's verdict draw as soon as the
// verdict shows its price. They used to wait out the listings table's short wait
// (artificial-slowdown.ts), so the room held for them sat empty under the price
// for about half a second (Guy, Dec 3: "empty forehead").
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

type Frames = { priced: number, waitingPriced: number, emptyUnderPrice: number, noRoom: number, heights: number[] }

// Every frame: is a price on the verdict row, is the listings table still waiting,
// and is the room under the price empty while it does.
async function watchFrames (page: Page) {
  await page.evaluate(() => {
    const w = window as unknown as { __frames: Frames, __stop?: boolean }
    w.__frames = { priced: 0, waitingPriced: 0, emptyUnderPrice: 0, noRoom: 0, heights: [] }
    w.__stop = false
    const tick = () => {
      if (w.__stop) return
      // The verdict card: its first child is the row, the room sits right under it.
      const row = document.querySelector('.w-pc-verdict-slot > div > div:first-child') as HTMLElement | null
      const text = row?.textContent ?? ''
      if (row && !/Reading listings/.test(text) && /\d/.test(text)) {
        w.__frames.priced++
        const room = row.parentElement!.querySelector(':scope > .w-pc-funnel-room[data-goto-spot="funnel"]') as HTMLElement | null
        if (!room) w.__frames.noRoom++
        else {
          const h = Math.round(room.getBoundingClientRect().height)
          if (w.__frames.heights[w.__frames.heights.length - 1] !== h) w.__frames.heights.push(h)
          const waiting = document.querySelector('.w-pc-skel') != null
          const drawn = room.querySelector('[data-testid="price-funnel"], [data-testid="price-band"], [data-testid="price-few"]') != null
          if (waiting) w.__frames.waitingPriced++
          if (waiting && !drawn) w.__frames.emptyUnderPrice++
        }
      }
      requestAnimationFrame(tick)
    }
    requestAnimationFrame(tick)
  })
}
async function stopFrames (page: Page): Promise<Frames> {
  return page.evaluate(() => {
    const w = window as unknown as { __frames: Frames, __stop?: boolean }
    w.__stop = true
    return w.__frames
  })
}

test('PoE 1: the funnel under the price draws with the price, not after the table\'s wait', async ({ overlay }) => {
  await overlay.boot()
  const check = overlay.widget('price-check')
  const live = check.getByTestId('ninja-verdict-live')
  // A first check loads the funnel's code, as any earlier check in a session has.
  await overlay.copyItem('items/unique-will-of-uul-netol.txt')
  await expect(live.or(check.getByText(/^Matched:/)).first()).toBeVisible({ timeout: 20_000 })
  if (await live.isVisible()) await live.click()
  await expect(check.getByTestId('price-funnel-text')).toHaveText('Used all 10', { timeout: 20_000 })
  // The same item again: the listings come back and the table waits its short wait.
  await watchFrames(overlay.page)
  await overlay.copyItem('items/unique-will-of-uul-netol.txt')
  await expect(live.or(check.getByText(/^Matched:/)).first()).toBeVisible({ timeout: 20_000 })
  if (await live.isVisible()) await live.click()
  await expect(check.getByTestId('price-funnel-text')).toHaveText('Used all 10', { timeout: 20_000 })
  await expect(check.locator('.w-pc-skel')).toHaveCount(0)
  const f = await stopFrames(overlay.page)
  expect(f.waitingPriced, JSON.stringify(f)).toBeGreaterThan(0)
  expect(f.emptyUnderPrice, JSON.stringify(f)).toBe(0)
  expect(f.noRoom, JSON.stringify(f)).toBe(0)
  await overlay.snap('funnel room filled poe1')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: the funnel under the price draws with the price, not after the table\'s wait', async ({ overlay }) => {
  await routePoe2(overlay, { listings: Array.from({ length: 8 }, (_, i) => ({ amount: 2 + i * 0.25, currency: 'divine' })) })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const check = overlay.widget('price-check')
  await overlay.copyItem(poe2Item('UniqueKeystone'))
  await expect(check.getByTestId('price-funnel-text')).toContainText('Used', { timeout: 20_000 })
  await watchFrames(overlay.page)
  await overlay.copyItem(poe2Item('UniqueKeystone'))
  await expect(check.getByTestId('price-funnel-text')).toContainText('Used', { timeout: 20_000 })
  await expect(check.locator('.w-pc-skel')).toHaveCount(0)
  const f = await stopFrames(overlay.page)
  expect(f.waitingPriced, JSON.stringify(f)).toBeGreaterThan(0)
  expect(f.emptyUnderPrice, JSON.stringify(f)).toBe(0)
  expect(f.noRoom, JSON.stringify(f)).toBe(0)
  await overlay.snap('funnel room filled poe2')
  expect(overlay.errors).toEqual([])
})

// More than one page of listings (10 a page): the room is held full while they load,
// so the first page's partial count never shrinks it before the rest lands (mods bounce).
test('PoE 2: two pages of listings never shrink the room then grow it back', async ({ overlay }) => {
  const trade = await routePoe2(overlay, { listings: Array.from({ length: 25 }, (_, i) => ({ amount: 2 + i * 0.05, currency: 'divine' })) })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const check = overlay.widget('price-check')
  // A fresh search (a recheck reads its cache in one go): page 2 lands after page 1.
  await watchFrames(overlay.page)
  await overlay.copyItem(poe2Item('UniqueKeystone'))
  await expect(check.getByTestId('price-funnel-text')).toContainText('Used', { timeout: 20_000 })
  await expect(check.locator('.w-pc-skel')).toHaveCount(0)
  await overlay.page.waitForTimeout(1500)
  const f = await stopFrames(overlay.page)
  expect(trade.fetches.map(ids => ids.length), 'two pages fetched').toEqual([10, 10])
  expect(f.noRoom, JSON.stringify(f)).toBe(0)
  // Heights in the order they showed: once one goes down, none goes back up.
  const down = f.heights.findIndex((h, i) => i > 0 && h < f.heights[i - 1])
  if (down > 0) expect(Math.max(...f.heights.slice(down)), JSON.stringify(f)).toBeLessThanOrEqual(f.heights[down])
  expect(overlay.errors).toEqual([])
})
