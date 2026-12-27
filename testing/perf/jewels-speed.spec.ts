// How long today's Jewel searcher and Watcher's Eye finder take: when the window has what was asked for, and the
// longest it stood still. `jewels_window <folder> speed` (spike/native/crates/jewels/examples) times the native ones
// with the same steps.
import { test, expect } from '../e2e/harness'

// As the native one is drawn off screen: two points for each of the window's.
test.use({ deviceScaleFactor: 2 })

for (const game of ['poe1', 'poe2'] as const) {
  test(game, async ({ overlay }) => {
    test.setTimeout(120_000)
    const { page } = overlay
    await page.setViewportSize({ width: 1920, height: 1080 })
    const tool = (wmType: string, more = {}) => ({ wmType, wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, source: 'none', ...more })
    // The pair finder's own entry is there already: a class picked, so its list needs no build.
    const patch = (c: any) => { const w = c.widgets.find((w: any) => w.wmType === 'woke-forbidden'); if (w) w.source = 'class' } // eslint-disable-line @typescript-eslint/no-explicit-any
    await overlay.boot({ ...(game === 'poe2' ? { game } : { patch }), widgets: [tool('woke-megalo'), ...(game === 'poe1' ? [tool('woke-watchers-eye', { auras: ['Grace', 'Hatred'] })] : [])], overlayActive: true })
    await page.waitForTimeout(4000)
    // `press`: what is clicked, or a box and what is typed in it. `there`: what shows that it's done.
    const time = async (name: string, press: string, there: string, typed?: string) => {
      await page.waitForTimeout(400)
      const took = await page.evaluate(async ({ press, there, typed }) => {
        const seen = (what: string) => { const [at, words] = what.split('|'); return [...document.querySelectorAll<HTMLElement>(at)].findLast(e => e.getClientRects().length && e.textContent!.includes(words ?? '')) }
        const frame = () => new Promise<void>(resolve => requestAnimationFrame(() => resolve()))
        const el = seen(press)
        if (!el) return null
        const t = performance.now()
        if (typed != null) { (el as HTMLInputElement).focus(); (el as HTMLInputElement).value = typed; el.dispatchEvent(new Event('input', { bubbles: true })) } else el.click()
        while (!seen(there) && performance.now() - t < 20_000) await frame()
        await frame()
        return performance.now() - t
      }, { press, there, typed })
      expect(took, name).not.toBeNull()
      console.log(`${game} ${name.padEnd(24)} there ${took!.toFixed(1).padStart(7)}`)
    }
    const open = async (name: string, tool: string, there: string) => {
      const row = '[data-w-popup]:has([data-launcher-foot]) button'
      await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
      await expect(page.locator(row).filter({ hasText: tool }).last()).toBeVisible()
      await page.waitForTimeout(600)
      await time(name, `${row}|${tool}`, there)
      await page.waitForTimeout(700)
      if (await page.locator('[data-launcher-foot]').isVisible()) await page.mouse.click(1700, 1000)
    }
    await open('open, first time', 'Jewel searcher', '[data-qa="megalo-add-tags"]')
    await time('all the tags', '[data-qa="megalo-add-tags"]', '[data-qa="megalo-browser"]')
    await time('Rare jewels', '[role=tab]|Rare jewels', '[data-qa="rare-row"]')
    await time('its search', '[data-qa="rare-search-mods"] input, input[data-qa="rare-search-mods"]', '[data-qa="rare-search-note"]', 'attack speed')
    if (game === 'poe2') return void await time('Pale Sovereign', '[role=tab]|Pale Sovereign', '[data-qa="pale-tag-Attack"]')
    await time('Forbidden', '[role=tab]|Forbidden', '[data-qa="forbidden-row"], [data-qa="forbidden-pair"]')
    await time('Timeless', '[role=tab]|Timeless', '[data-qa="timeless-ring"] canvas')
    await time('a stat typed', '[data-qa="timeless-add"] input, input[data-qa="timeless-add"]', '[data-qa="timeless-option"]', 'double damage')
    await time('its seeds', '[data-qa="timeless-option"]', '[data-qa="timeless-seed"]')
    await open("Watcher's Eye", "Watcher's Eye", '[data-qa="we-mod"]')
  })
}
