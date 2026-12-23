// The price check is ready before the first key press (Guy, 23 Dec): drawn
// within 150 ms of it, the first time too. The time itself is measured in
// perf/price-check-open.spec.ts; this holds what makes it quick: hidden sample
// items drawn after launch, so the first check has no code left to load, and a
// window that fades in as soon as it's drawn.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const ROOT = '[data-wm-type="price-check"]'
const ASKS = /\/api\/trade2?\/(search|fetch|exchange)\/|poeprices|\/character-window\//

// Each frame after a check: is the window drawn (body, pictures), and how visible.
const FRAMES = (root: string) => {
  const w = window as unknown as { __pc?: () => { waited: string[], fade: number } }
  const waited: string[] = []
  let fade = 0
  let seen = false
  const animate = Element.prototype.animate
  Element.prototype.animate = function (...args: Parameters<typeof animate>) {
    if (this.matches(root)) fade = (args[1] as KeyframeAnimationOptions).duration as number
    return animate.apply(this, args)
  }
  const tick = () => {
    const el = document.querySelector<HTMLElement>(root)!
    const body = el.querySelector('#price-window')
    const drawn = !!body && body.getBoundingClientRect().height > 80 && [...el.querySelectorAll('img')].every(i => i.complete || i.getBoundingClientRect().top > innerHeight)
    if (parseFloat(getComputedStyle(el).opacity) > 0 && drawn) seen = true
    if (drawn && !seen) waited.push(`${Math.round(performance.now())} ${el.style.cssText.slice(-14)} ${fade} ${body!.getBoundingClientRect().height} ${body!.textContent!.length}`)
    if (!seen) requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
  w.__pc = () => ({ waited, fade })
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
    test(`${game}: the first check has no code left to load and fades in once drawn: ${fixture.slice(0, 40).replace(/\s+/g, ' ')}`, async ({ overlay }) => {
      const page = overlay.page
      await ready(overlay)
      const loaded: string[] = []
      page.on('request', r => { if (/\/assets\/.*\.js$/.test(r.url())) loaded.push(r.url().split('/').pop()!) })
      await page.evaluate(FRAMES, ROOT)
      await overlay.copyItem(fixture)
      const win = page.locator('#price-window')
      await expect(win).toBeVisible()
      await overlay.motionDone()
      expect(await page.locator(ROOT).evaluate(el => getComputedStyle(el).opacity)).toBe('1')
      const { waited, fade } = await page.evaluate(() => (window as unknown as { __pc: () => { waited: string[], fade: number } }).__pc())
      expect({ loaded, heldBack: waited.length > 2 ? waited : [] }, 'code the first check loaded, and frames it was drawn but held back').toEqual({ loaded: [], heldBack: [] })
      expect(fade, 'fades in').toBeGreaterThanOrEqual(50)
      expect(fade).toBeLessThanOrEqual(120)
      // It's the player's item now, not a sample.
      await expect(win).not.toContainText(/Twilight Regalia|Soldier Cuirass/)
    })
  }
}
