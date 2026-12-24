// Guy's feel picks: the price check shows in one piece, windows fade shut,
// tab pages slide in, folds glide, Ctrl+Space keeps one size while you type,
// tool windows hold their height while they fill, and a dragged window stays
// solid. Both games where the screen exists in both.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

// Every frame after the key: the price check window's height and how
// visible it is (its own opacity times its ancestors').
const FRAMES = () => {
  const w = window as unknown as { __frames?: { start: () => void, stop: () => Array<{ t: number, h: number, o: number }> } }
  let on = false
  let log: Array<{ t: number, h: number, o: number }> = []
  let t0 = 0
  function tick () {
    if (!on) return
    const win = document.querySelector('#price-window, [data-testid="instant-ninja-card"]')
    if (win) {
      let o = 1
      for (let el: Element | null = win; el; el = el.parentElement) {
        const cs = getComputedStyle(el)
        if (cs.display === 'none' || cs.visibility === 'hidden') { o = 0; break }
        o *= parseFloat(cs.opacity)
      }
      const h = Math.round(win.getBoundingClientRect().height)
      const last = log[log.length - 1]
      if (!last || last.h !== h || Math.abs(last.o - o) > 0.01) log.push({ t: Math.round(performance.now() - t0), h, o: Math.round(o * 100) / 100 })
    }
    requestAnimationFrame(tick)
  }
  w.__frames = {
    start () { log = []; on = true; t0 = performance.now(); requestAnimationFrame(tick) },
    stop () { on = false; return log }
  }
}

async function framesOf (overlay: Overlay, act: () => Promise<unknown>, ms = 1500) {
  await overlay.page.evaluate(() => (window as unknown as { __frames: { start: () => void } }).__frames.start())
  await act()
  await overlay.page.waitForTimeout(ms)
  return await overlay.page.evaluate(() => (window as unknown as { __frames: { stop: () => Array<{ t: number, h: number, o: number }> } }).__frames.stop())
}

// The window is never seen as a bare title bar: its first visible frame
// already has its body, and while it shows its height changes at most once
// more (a late row), never in a run of jumps.
function expectOnePiece (frames: Array<{ t: number, h: number, o: number }>) {
  const seen = frames.filter(f => f.o > 0.05)
  expect(seen.length, JSON.stringify(frames)).toBeGreaterThan(0)
  expect(seen[0].h, `first visible frame: ${JSON.stringify(frames)}`).toBeGreaterThan(80)
  // It only fades up: never shown whole, hidden again, then faded in.
  for (let i = 1; i < seen.length; i++) expect(seen[i].o, `opacity went down: ${JSON.stringify(frames)}`).toBeGreaterThanOrEqual(seen[i - 1].o - 0.01)
  const heights = new Set(seen.map(f => f.h))
  expect(heights.size, `heights while visible: ${JSON.stringify(frames)}`).toBeLessThanOrEqual(2)
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the price check shows in one piece and fades shut`, async ({ overlay }) => {
    // A fresh profile, settled after start, as a player meets it: there the
    // title bar used to show a tenth of a second before the body.
    overlay.appDefaults = true
    await overlay.page.addInitScript(FRAMES)
    if (game === 'poe2') await routePoe2(overlay)
    for (let tries = 1; ; tries++) {
      await overlay.boot({
        game,
        patch: (config) => {
          if (game === 'poe2') poe2League(config)
          // The check that closes on a mouse move has no key by default.
          Object.assign(config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check'), { hotkey: 'D', hotkeyHold: 'Ctrl', hotkeyLocked: null })
        }
      })
      await overlay.priceCheckReady()
      const frames = await framesOf(overlay, () => overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-body-armour-es.txt'))
      // eslint-disable-next-line no-console
      if (process.env.FEEL_LOG) console.log(game, JSON.stringify(frames))
      // A window not ready 420 ms after the key shows as it is by then, on
      // purpose (one-piece.ts). A busy runner gets there: start afresh. Only
      // for a bare first frame; every other fault fails at once.
      const ready = frames.find(f => f.h > 80)?.t ?? Infinity
      const first = frames.find(f => f.o > 0.05)
      if (first && first.h <= 80 && ready > 420 && tries < 4) continue
      expectOnePiece(frames)
      break
    }
    await expect(overlay.page.locator('#price-window')).toBeVisible()

    // Mouse away: it fades shut instead of popping.
    const fading = overlay.page.waitForFunction(() => !!document.querySelector('[data-wm-type="price-check"].w-close-leave-active'), null, { polling: 'raf', timeout: 5000 })
    await overlay.moveMouse(1900, 1060)
    await fading
    await expect(overlay.page.locator('#price-window')).toBeHidden()
  })
}

test('tool tabs: the page slides in from the tab\'s side, the lit bar glides, and each tab keeps its height', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  const maps = panel.getByRole('tab', { name: /^Maps/ })
  await expect(maps).toHaveAttribute('aria-selected', 'true')
  const marker = panel.locator('.w-tab-lit')
  await expect(panel.locator('[role="tablist"][data-w-marker]')).toHaveCount(1)
  const before = await marker.evaluate(el => getComputedStyle(el).transform)

  // Settled on Maps: its height is kept.
  await expect.poll(() => overlay.page.evaluate(() => Object.keys(JSON.parse(localStorage.getItem('woke.panel-heights') ?? '{}')).some(k => /\|maps(\/|$)/.test(k)))).toBe(true)

  // With no graphics card these motions are left out on purpose (ui/draw-mode.ts).
  const still = await overlay.page.evaluate(() => document.documentElement.dataset.wokeDraw === 'cpu')
  const slid = overlay.page.waitForFunction(() => document.getAnimations().some(a => {
    const fx = a.effect as KeyframeEffect | null
    const frames = fx?.getKeyframes() ?? []
    return String(frames[0]?.transform ?? '').startsWith('translateX(28px')
  }), null, { polling: 'raf', timeout: still ? 1500 : 5000 }).then(() => true, () => false)
  await panel.getByRole('tab', { name: /^Heist/ }).click()
  expect(await slid).toBe(!still)
  await expect(panel.getByText('Guards deal #% increased Damage')).toBeVisible()
  await expect.poll(() => marker.evaluate(el => getComputedStyle(el).transform)).not.toBe(before)

  // Back to Maps: the window opens the tab at the height Maps had.
  const kept = await overlay.page.evaluate(() => Object.entries(JSON.parse(localStorage.getItem('woke.panel-heights') ?? '{}') as Record<string, number>).find(([k]) => /\|maps(\/|$)/.test(k))?.[1])
  // Every min-height the window is given, as it's set: the hold lasts only
  // until the tab has filled (a few hundred ms), which a slow runner can take
  // to read back after the click.
  const surface = panel.locator('[data-w-panel]').first()
  await surface.evaluate((el) => {
    const w = window as unknown as { __holds: string[] }
    w.__holds = []
    new MutationObserver(() => {
      const v = (el as HTMLElement).style.minHeight
      if (w.__holds[w.__holds.length - 1] !== v) w.__holds.push(v)
    }).observe(el, { attributes: true, attributeFilter: ['style'] })
  })
  await maps.click()
  const holds = () => overlay.page.evaluate(() => (window as unknown as { __holds: string[] }).__holds)
  await expect.poll(holds).toContain(`${kept}px`)
  // And lets go once the tab has filled.
  await expect.poll(() => surface.evaluate(el => (el as HTMLElement).style.minHeight), { timeout: 4000 }).toBe('')
})

test('a fold glides open', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  // Map mods' Presets: opening it shows every preset, on more lines.
  const head = panel.getByRole('button', { name: /^Presets/ })
  await expect(head).toBeVisible()
  const glided = overlay.page.waitForFunction(() => document.getAnimations().some(a => {
    const frames = (a.effect as KeyframeEffect | null)?.getKeyframes() ?? []
    return frames.length === 2 && frames[0].height != null
  }), null, { polling: 'raf', timeout: 5000 })
  await head.click()
  await glided
})

test('a dragged window stays solid and lifts', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  const bar = panel.locator('[data-widget-drag]').first()
  const box = (await bar.boundingBox())!
  await overlay.page.mouse.move(box.x + 40, box.y + box.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(box.x + 90, box.y + box.height / 2 + 30, { steps: 5 })
  const lifted = panel.locator('[data-w-lifted]')
  await expect(lifted).toHaveCount(1)
  expect(await lifted.evaluate(el => getComputedStyle(el).opacity)).toBe('1')
  await overlay.page.mouse.up()
  await expect(lifted).toHaveCount(0)
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: Ctrl+Space keeps one size while you type`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 1920, height: 1080 })
    await overlay.boot({ game, widgets: [] })
    const panel = overlay.widget('woke-search')
    const box = panel.getByRole('textbox', { name: 'Search', exact: true })
    await expect(async () => {
      if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
      await expect(box).toBeFocused({ timeout: 1000 })
    }).toPass({ timeout: 15_000 })
    const surface = panel.locator('[data-w-panel]').first()
    const h0 = (await surface.boundingBox())!.height
    await box.pressSequentially(game === 'poe2' ? 'mageblood' : 'headhunter', { delay: 40 })
    await expect(panel.locator('[data-search-head]').first()).toBeVisible()
    const h1 = (await surface.boundingBox())!.height
    expect(Math.abs(h1 - h0)).toBeLessThan(1)
    // Close to its full height: 72% of the screen.
    expect(h0).toBeGreaterThan(1080 * 0.6)
  })
}

// The backdrop behind open windows: it used to snap on and off. Now it fades in
// with the window and out with it, while the game gets its focus back at once.
// Checked by the transition the page starts (a snap starts none); sampling frames
// can't tell, since a busy frame hides the in-between ones.
const BACKDROP = () => {
  const w = window as unknown as { __bd?: { start: () => void, stop: () => Array<{ ms: number, to: string }> } }
  let log: Array<{ ms: number, to: string }> = []
  document.addEventListener('transitionrun', (e) => {
    const el = e.target as HTMLElement
    if (!el.classList?.contains('w-backdrop') || e.propertyName !== 'opacity') return
    const cs = getComputedStyle(el)
    log.push({ ms: Math.round(parseFloat(cs.transitionDuration) * 1000), to: el.hasAttribute('data-on') ? 'on' : 'off' })
  }, true)
  w.__bd = { start () { log = [] }, stop () { return log } }
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the backdrop fades in with the price check and out when the game takes focus back`, async ({ overlay, fakeApp }) => {
    test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the price check and its backdrop')
    await overlay.page.addInitScript(BACKDROP)
    if (game === 'poe2') {
      await routePoe2(overlay)
      await overlay.boot({ game: 'poe2', patch: poe2League })
    } else {
      await overlay.boot()
    }
    const page = overlay.page
    const bd = page.locator('.w-backdrop')
    // The page starts as if the overlay were open; playing, it isn't.
    fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } })
    await expect(bd).not.toHaveAttribute('data-on', '')
    await overlay.motionDone()
    const run = () => page.evaluate(() => (window as unknown as { __bd: { start: () => void } }).__bd.start())
    const stop = () => page.evaluate(() => (window as unknown as { __bd: { stop: () => Array<{ ms: number, to: string }> } }).__bd.stop())

    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt')
    await expect(page.locator('#price-window')).toBeVisible()
    await run()
    // The mouse goes into the window: the overlay takes the clicks, and its backdrop shows.
    fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: false, overlay: true, usingHotkey: false } })
    await expect(bd).toHaveAttribute('data-on', '')
    await overlay.motionDone()
    expect(await bd.evaluate(el => getComputedStyle(el).opacity)).toBe('1')
    const opening = await stop()
    expect(opening, 'faded in, not snapped').toEqual([{ ms: 140, to: 'on' }])
    // The default look is a vignette: dark edges, clear middle.
    expect(await bd.evaluate(el => getComputedStyle(el).backgroundImage)).toContain('radial-gradient')
    // ...and the click layer under it keeps a faint tint, so a click on the clear middle
    // still reaches the overlay (a fully clear pixel would pass it to the game).
    const clickLayer = page.locator('#overlay-window > div').first()
    expect(await clickLayer.evaluate(el => getComputedStyle(el).backgroundColor)).toBe('rgba(0, 0, 0, 0.004)')

    // A click on the game: focus goes back to it (main says so at once), and the backdrop fades out.
    await run()
    fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } })
    await expect(bd).not.toHaveAttribute('data-on', '')
    await expect(page.locator('#price-window')).toBeHidden()
    await overlay.motionDone()
    expect(await bd.evaluate(el => getComputedStyle(el).opacity)).toBe('0')
    expect(await stop(), 'faded out, not snapped').toEqual([{ ms: 120, to: 'off' }])
    // Back in the game, the click layer is clear again: clicks go to the game.
    expect(await clickLayer.evaluate(el => getComputedStyle(el).backgroundColor)).toBe('rgba(0, 0, 0, 0)')
  })
}
