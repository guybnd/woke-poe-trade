// Magic gear remembers whether it starts on its base type or its category
// (WOKEPOET-1006): the name's ⇄ click saves it per group, a pin shows it, and
// right-clicking the name sets Never / Per group / Always and each group.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade (page: Page) {
  await page.route('**/api/trade*/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

for (const game of ['poe1', 'poe2'] as const) {
  const ring = game === 'poe1' ? 'items/magic-ring.txt' : 'poe2/MagicRingLifeCast.txt'
  const base = game === 'poe1' ? 'Two-Stone Ring' : 'Topaz Ring'

  test(`${game}: a magic ring remembers its base, and the menu sets every group`, async ({ overlay }) => {
    if (game === 'poe2') {
      await routePoe2(overlay)
      await overlay.boot({ game, patch: poe2League })
    } else {
      await fakeTrade(overlay.page)
      await overlay.boot({ game })
    }
    await overlay.copyItem(ring)
    const panel = overlay.widget('price-check')
    const name = panel.locator('[data-scope-cycle]')
    const pin = panel.locator('[data-magic-base-pin]')

    // Nothing saved: the category, no pin.
    await expect(name).toHaveText(/Ring/, { timeout: 20_000 })
    await expect(name).not.toHaveText(new RegExp(base))
    await expect(pin).toHaveCount(0)
    await expect(name).toHaveAttribute('title', /remember it for magic items like this/)

    // ⇄ switches to the base and remembers it: the pin shows.
    await name.click()
    await expect(name).toHaveText(new RegExp(base))
    await expect(pin).toBeVisible()
    await overlay.snap(`${game} magic ring pinned on its base`)

    // A new price check of a magic ring starts on its base.
    await overlay.copyItem(ring)
    await expect(name).toHaveText(new RegExp(base))
    await expect(pin).toBeVisible()

    // Right-click: the groups, rings ticked.
    await name.click({ button: 'right' })
    const menu = overlay.page
    await expect(menu.getByRole('menuitemcheckbox', { name: 'Per group' })).toHaveAttribute('aria-checked', 'true')
    await expect(menu.getByRole('menuitemcheckbox', { name: 'Rings (this item)' })).toHaveAttribute('aria-checked', 'true')
    await expect(menu.getByRole('menuitemcheckbox', { name: 'Boots' })).toHaveAttribute('aria-checked', 'false')
    // The heading says what the menu is about, and each group has its game art.
    await expect(menu.getByRole('separator').filter({ hasText: 'Magic items: use base type?' })).toBeVisible()
    await expect(menu.getByRole('menuitemcheckbox', { name: 'Rings (this item)' }).locator('img.w-game-icon')).toHaveCount(1)
    await expect(menu.getByRole('menuitemcheckbox', { name: 'Per group' }).locator('i.fa-list-check')).toHaveCount(1)
    await overlay.snap(`${game} magic base menu`)

    // Never: this check goes back to the category, no pin.
    await menu.getByRole('menuitemcheckbox', { name: 'Never: any item of the category' }).click()
    await expect(name).not.toHaveText(new RegExp(base))
    await expect(pin).toHaveCount(0)

    // Under Never, ⇄ switches this check only.
    await name.click()
    await expect(name).toHaveText(new RegExp(base))
    await overlay.copyItem(ring)
    await expect(name).not.toHaveText(new RegExp(base))

    // Always: the groups grey out, the ring starts on its base.
    await name.click({ button: 'right' })
    await expect(menu.getByRole('menuitemcheckbox', { name: 'Rings (this item)' })).toBeDisabled()
    await menu.getByRole('menuitemcheckbox', { name: 'Always: this exact base type' }).click()
    await expect(name).toHaveText(new RegExp(base))
    await expect(pin).toHaveAttribute('title', /Magic items always use their base type/)
  })
}

test('poe1: a rare item has no pin and no base menu', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const name = panel.locator('[data-scope-cycle]')
  await expect(name).toBeVisible()
  await expect(name).not.toHaveAttribute('title', /magic/)
  await name.click({ button: 'right' })
  await expect(overlay.page.getByRole('menuitemcheckbox', { name: 'Per group' })).toHaveCount(0)
  await expect(panel.locator('[data-magic-base-pin]')).toHaveCount(0)
})
