// One level chip on gear (Guy, 22-23 Dec): its label switches it on and off, and a
// small ⇄ swaps item level (at least) and level requirement (at most). No second chip.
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
  const { fixture, ilvl, req, other, name } = game === 'poe1'
    ? { fixture: 'items/rare-sword-ele-chaos.txt', ilvl: '84', req: '68', other: 'items/rare-ring.txt', name: 'One-Handed Sword' }
    : { fixture: 'poe2/WandRareItem.txt', ilvl: '82', req: '90', other: 'poe2/RareFocus.txt', name: 'Wand' }

  test(`${game}: a rare's one level chip: its label only switches on and off, ⇄ swaps iLvl and Req ≤`, async ({ overlay }) => {
    const searches = await fakeTrade(overlay.page, game === 'poe2' ? 'trade2' : 'trade')
    await overlay.boot({ game, patch: poeLook })
    await overlay.copyItem(fixture)
    const win = overlay.page.locator('#price-window')
    const chip = win.locator('[data-level-chip]')
    const label = chip.locator('.w-poe-nlab')
    const swap = chip.locator('.w-num-swap')
    const ilvlAt = () => searches().at(-1)?.query?.filters?.[game === 'poe2' ? 'type_filters' : 'misc_filters']?.filters?.ilvl
    const reqAt = () => searches().at(-1)?.query?.filters?.req_filters?.filters?.lvl
    await expect(chip).toHaveCount(1)
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(chip.locator('input')).toHaveValue(ilvl)
    await expect(label).toHaveAttribute('aria-pressed', 'false')
    // Each side says which way it filters: item level at least, requirement at most.
    await expect(label).toContainText('≥')
    // The game font draws ≥ and ≤ as blanks: they need another.
    expect(await label.locator('.w-num-sign').evaluate(el => getComputedStyle(el).fontFamily)).not.toMatch(/fontin/i)
    await expect(chip).toHaveAttribute('title', /Item level: items of this level or higher/)

    // First click: item level on, as before.
    await label.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(label).toHaveAttribute('aria-pressed', 'true')
    await search(overlay.page)
    await expect.poll(ilvlAt).toMatchObject({ min: Number(ilvl) })
    expect(reqAt()).toBeUndefined()

    // Again: off, still item level. It never turns into the requirement by itself.
    await label.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(label).toHaveAttribute('aria-pressed', 'false')

    // Changing the number switches it on, and the label then switches that off.
    await chip.locator('input').hover()
    await overlay.page.mouse.wheel(0, 100)
    await expect(label).toHaveAttribute('aria-pressed', 'true')
    await label.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(label).toHaveAttribute('aria-pressed', 'false')

    // ⇄ while off: the requirement, still off. The label switches it on.
    await swap.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'req')
    await expect(chip.locator('input')).toHaveValue(req)
    await expect(label).toContainText('Req')
    await expect(label).toHaveAttribute('aria-pressed', 'false')
    await label.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'req')
    await expect(label).toHaveAttribute('aria-pressed', 'true')
    await overlay.snap(`${game} level chip on Req`)
    const before = searches().length
    await search(overlay.page)
    await expect.poll(() => searches().length).toBeGreaterThan(before)
    expect(reqAt()).toEqual({ max: Number(req) })
    expect(ilvlAt()).toBeUndefined()

    // ⇄ while on: item level, on, and only it.
    await swap.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    await expect(label).toHaveAttribute('aria-pressed', 'true')
    await overlay.snap(`${game} level chip on iLvl`)
    const before2 = searches().length
    await search(overlay.page)
    await expect.poll(() => searches().length).toBeGreaterThan(before2)
    expect(ilvlAt()).toMatchObject({ min: Number(ilvl) - 1 })
    expect(reqAt()).toBeUndefined()

    // Emptying the number and going straight to ⇄ still counts as on.
    await chip.locator('input').click()
    await chip.locator('input').fill('')
    await swap.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'req')
    await expect(label).toHaveAttribute('aria-pressed', 'true')

    // Off from the requirement stays on the requirement.
    await label.click()
    await expect(chip).toHaveAttribute('data-level-kind', 'req')
    await expect(label).toHaveAttribute('aria-pressed', 'false')

    // The next item starts on item level again.
    await overlay.copyItem(other)
    await expect(win.locator('.filter-name-title')).not.toContainText(name)
    await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
    if (game === 'poe1') {
      // Base item turns item level on; the label then switches that off, not to the requirement left behind.
      await swap.click()
      await win.getByRole('button', { name: 'Base', exact: true }).click()
      await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
      await expect(label).toHaveAttribute('aria-pressed', 'true')
      await label.click()
      await expect(chip).toHaveAttribute('data-level-kind', 'ilvl')
      await expect(label).toHaveAttribute('aria-pressed', 'false')
    }
    expect(overlay.errors).toEqual([])
  })
}
