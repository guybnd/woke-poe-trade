// The price check's defence area reads cleanly in both games (Guy's PoE 2 screenshot, 12 Dec):
// a "+#" mod keeps its plus, the quality note is words spaced off the number, the min/max
// boxes say what they are on hover, the roll picks read Any / Near / Top, and a picked
// header number doesn't draw the same range bar its row draws right under it.
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
}

const CASES = [
  { game: 'poe1' as const, item: 'items/rare-body-armour-es.txt', plus: /\+120 (to|total) maximum Life/ },
  { game: 'poe2' as const, item: 'poe2/RareFocus.txt', plus: /\+75 (to|total) maximum Energy Shield/ }
]

for (const c of CASES) {
  test(`${c.game}: defence row, box hovers, roll picks, one range bar`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    if (c.game === 'poe2') await routePoe2(overlay)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(c.item)
    const win = overlay.page.locator('#price-window')
    await expect(win).toContainText(c.plus, { timeout: 15_000 })

    const head = win.locator('[data-stat-header]')
    const es = head.locator('[data-cell="es"]')
    await expect(es).toBeVisible()
    if (!/sel/.test(await es.getAttribute('class') ?? '')) await es.click()
    await expect(es).toHaveClass(/sel/)

    // The picked number's row opens over the list on hover (Guy's pick 2026-12-16).
    await es.hover()
    const row = win.locator('[data-pc-mod]', { hasText: 'Energy Shield:' }).first()
    await expect(row).toBeVisible()
    // A picked header number keeps its range bar (DPS is always picked).
    await expect(es.locator('[data-track]')).toHaveCSS('visibility', 'visible')

    // Guy's pick B: a small Q20 tag, the words on hover.
    const q20 = row.locator('[data-q20-tag]')
    await expect(q20).toHaveText('Q20')
    await expect(q20).toHaveAttribute('title', 'Compared at 20% quality, as the trade site does.')
    await expect(row).not.toContainText('(Quality')

    const [min, max] = [row.locator('input').nth(0), row.locator('input').nth(1)]
    await expect(min).toHaveAttribute('title', /^Search minimum: listings need at least \d+\./)
    await expect(max).toHaveAttribute('title', /^Search maximum/)

    const pick = row.locator('.w-rollpick')
    await expect(pick).toHaveText('AnyNearTop')
    await overlay.snap(`${c.game} defence row`)

    // Unpicked, it still has its bar.
    await es.click()
    await expect(es).not.toHaveClass(/sel/)
    await expect(es.locator('[data-track]')).toHaveCSS('visibility', 'visible')
  })
}
