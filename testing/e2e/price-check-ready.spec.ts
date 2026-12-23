// The price check is ready before the first key press (Guy, 23 Dec): drawn
// within 150 ms of it, the first time too. The time itself is measured in
// perf/price-check-open.spec.ts; this holds what makes the first one quick:
// hidden sample items drawn after launch, so it has no code left to load. That
// nothing holds the drawn window back is renderer/test/woke/one-piece.test.ts.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const ROOT = '[data-wm-type="price-check"]'
const ASKS = /\/api\/trade2?\/(search|fetch|exchange)\/|poeprices|\/character-window\//

// The length of the window's fade-in, as it starts.
const FADE = (root: string) => {
  const w = window as unknown as { __fade: number }
  w.__fade = 0
  const animate = Element.prototype.animate
  Element.prototype.animate = function (...args: Parameters<typeof animate>) {
    if (this.matches(root)) w.__fade = (args[1] as KeyframeAnimationOptions).duration as number
    return animate.apply(this, args)
  }
}

for (const game of ['poe1', 'poe2'] as const) {
  const fixtures = game === 'poe2'
    ? [poe2Item('RareRingResLife'), poe2Item('UniqueMageblood')]
    : ['items/rare-ring.txt', 'items/unique-watchers-eye.txt']

  // The samples have drawn, and the window is put away again.
  async function ready (overlay: Overlay) {
    if (game === 'poe2') {
      await routePoe2(overlay)
      await overlay.boot({ game: 'poe2', patch: poe2League })
    } else {
      await overlay.boot()
    }
    await overlay.page.waitForFunction((root) => {
      const el = document.querySelector(root)
      return !!el?.querySelector('[data-pc-mod]') && getComputedStyle(el).display === 'none'
    }, ROOT, { timeout: 20_000 })
  }

  test(`${game}: readied after launch, unseen, and without asking a website about the samples`, async ({ overlay }) => {
    const page = overlay.page
    const asked: string[] = []
    page.on('request', r => { if (ASKS.test(r.url())) asked.push(r.url()) })
    await page.addInitScript((root) => {
      const w = window as unknown as { __seen: number }
      w.__seen = 0
      const tick = () => {
        const win = document.querySelector(`${root} #price-window`)
        if (win && win.getBoundingClientRect().height > 0) {
          const cs = getComputedStyle(win)
          if (cs.visibility !== 'hidden' || cs.pointerEvents !== 'none') w.__seen++
        }
        requestAnimationFrame(tick)
      }
      requestAnimationFrame(tick)
    }, ROOT)
    await ready(overlay)
    await page.waitForTimeout(500)
    expect(asked).toEqual([])
    expect(await page.evaluate(() => (window as unknown as { __seen: number }).__seen), 'frames it could be seen or clicked').toBe(0)
    await expect(page.locator('#price-window')).toBeHidden()
  })

  for (const fixture of fixtures) {
    test(`${game}: the first check has no code left to load and fades in: ${fixture.slice(0, 40).replace(/\s+/g, ' ')}`, async ({ overlay }) => {
      const page = overlay.page
      await ready(overlay)
      const loaded: string[] = []
      page.on('request', r => { if (/\/assets\/.*\.js$/.test(r.url())) loaded.push(r.url().split('/').pop()!) })
      await page.evaluate(FADE, ROOT)
      await overlay.copyItem(fixture)
      const win = page.locator('#price-window')
      await expect(win).toBeVisible()
      await overlay.motionDone()
      expect(await page.locator(ROOT).evaluate(el => getComputedStyle(el).opacity)).toBe('1')
      expect(loaded, 'code loaded by the first check').toEqual([])
      const fade = await page.evaluate(() => (window as unknown as { __fade: number }).__fade)
      expect(fade, 'fades in').toBeGreaterThanOrEqual(50)
      expect(fade).toBeLessThanOrEqual(120)
      // It's the player's item now, not a sample.
      await expect(win).not.toContainText(/Twilight Regalia|Soldier Cuirass/)
    })
  }
}
