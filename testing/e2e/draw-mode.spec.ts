// Without the graphics card (the default since 23 Dec), a tab swap runs none
// of the motions that regroup the page's layers: each regroup redraws the
// whole screen, and a loot filter page swap drew 8 to 10 full frames (felt
// like 20 fps). With it, they all run (feel-pass.spec.ts).
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { filterFolder, lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

// Every layer motion seen from now until stop(): the page slide, the lit bar's
// glide, the faint rows fading in while the window fills.
async function watchMotions (overlay: Overlay) {
  await overlay.page.evaluate(() => {
    const w = window as unknown as { __motions: string[], __watch: boolean }
    w.__motions = []
    w.__watch = true
    const look = () => {
      for (const a of document.getAnimations()) {
        const fx = a.effect as KeyframeEffect | null
        const el = fx?.target as Element | null
        const name = (a as CSSAnimation).animationName ?? (a as CSSTransition).transitionProperty ?? ''
        const moves = String(fx?.getKeyframes()[0]?.transform ?? '').startsWith('translateX(')
        if (moves) w.__motions.push('slide')
        else if (el?.classList.contains('w-tab-lit')) w.__motions.push(`lit bar ${name}`)
        else if (name === 'w-hold-in') w.__motions.push('fill rows')
      }
      if (w.__watch) requestAnimationFrame(look)
    }
    requestAnimationFrame(look)
  })
  return async () => await overlay.page.evaluate(() => {
    const w = window as unknown as { __motions: string[], __watch: boolean }
    w.__watch = false
    return [...new Set(w.__motions)]
  })
}

for (const game of ['poe1', 'poe2'] as const) {
  for (const gpu of [false, true]) {
    test(`${game}: loot filter page swaps ${gpu ? 'slide and glide with' : 'show at once without'} the graphics card`, async ({ overlay, fakeApp }) => {
      fakeApp.gpuDrawing = gpu
      try {
        if (game === 'poe2') {
          await routePoe2(overlay)
          await overlay.boot({ game, patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
        } else {
          await overlay.boot({ widgets: [lootFilter(filterFolder())] })
        }
        await openEditor(overlay, fakeApp)
        const page = overlay.page
        await expect(page.locator('html[data-woke-draw="cpu"]')).toHaveCount(gpu ? 0 : 1)
        const loot = page.getByRole('tab', { name: /^Loot/ })
        await loot.click()
        await expect(loot).toHaveAttribute('aria-selected', 'true', { timeout: 20_000 })
        await expect(page.locator('[data-wm-type="woke-loot-filter"] [role="tablist"][data-w-marker]')).toHaveCount(1)
        await overlay.motionDone()
        const stop = await watchMotions(overlay)
        await page.getByRole('tab', { name: /^Style/ }).click()
        await expect(page.getByRole('tab', { name: /^Style/ })).toHaveAttribute('aria-selected', 'true')
        await page.waitForTimeout(400)
        const seen = await stop()
        if (gpu) expect(seen).toEqual(expect.arrayContaining(['slide', 'lit bar transform']))
        else expect(seen).toEqual([])
      } finally {
        fakeApp.gpuDrawing = true
      }
    })
  }
}
