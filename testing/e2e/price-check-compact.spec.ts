// Guy's compact price check picks (12 Dec, from his PoE 2 Rampart Raptor screenshot):
// - the facts (loot filter mark, dust, premiums) ride the switches' row: two lines under the name, not three;
// - "Mods N of M" counts the lines on show, the box says "All", hidden filters are "+N hidden" up top,
//   and there is no second Collapse under the list;
// - a one-damage-type weapon shows its DPS once (no "phys" line repeating it), APS/crit bars show their low/high;
// - the bar over the listings uses the window's label font, and each price says its coin (ex, c, div).
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
}

const CASES = [
  { game: 'poe1' as const, item: 'items/rare-sword-local-phys.txt' },
  { game: 'poe2' as const, item: 'poe2/RareFlail.txt' }
]

for (const c of CASES) {
  test(`${c.game}: compact layout on a phys-only weapon`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    if (c.game === 'poe2') await routePoe2(overlay)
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
    // under it when a mod rolls it (the PoE 2 flail's 26% attack speed; the PoE 1 sword has none).
    await expect(head.locator('[data-cell="dps"]')).toBeVisible()
    await expect(head.locator('[data-cell="phys"]')).toHaveCount(0)
    const aps = head.locator('[data-cell="aps"]')
    await expect(aps).toBeVisible()
    await expect(aps.locator('[data-range]')).toHaveCount(c.game === 'poe2' ? 1 : 0)

    // The count matches the mod lines on show; one collapse, no bar under the list.
    const rows = win.locator('form [data-stat-row]')
    const shown = await rows.count()
    await expect(win.getByText(new RegExp(`^(Mods )?\\d+ of ${shown}$`))).toBeVisible()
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
