// A plain `title` hover shows in the app's own card (title-tip.ts), not the
// browser's grey tooltip, and the title is back on the element once it's done.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League } from './poe2-world'

const RELOAD = 'Load the league list again'
// --w-frame in the game look (theme.css): the bronze line every panel wears.
const FRAME = 'rgb(107, 86, 54)'

// The hover code loads a moment after the page (main.ts), and a hover before
// that shows nothing: waits until a titled box of its own gets its card.
async function tipsReady (page: Page) {
  await page.evaluate(() => {
    const el = document.createElement('div')
    el.id = 'tips-ready'
    el.title = 'Ready'
    Object.assign(el.style, { position: 'fixed', left: '300px', top: '200px', width: '40px', height: '20px', zIndex: '5000' })
    document.body.appendChild(el)
  })
  const card = page.getByRole('tooltip')
  await expect(async () => {
    await page.mouse.move(5, 5)
    await page.mouse.move(320, 210)
    await expect(card).toHaveText('Ready', { timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  await page.mouse.move(5, 5)
  await expect(card).toHaveCount(0)
  await page.evaluate(() => { document.querySelector('#tips-ready')!.remove() })
}

// The card wears the panels' frame in both games: bronze line, lit corner marks.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the title card wears the game look's bronze frame`, async ({ overlay }) => {
    await overlay.boot({ overlayActive: true, widgets: [], titleTips: true, ...(game === 'poe2' ? { game, patch: poe2League } : {}) })
    await tipsReady(overlay.page)
    await overlay.widget('menu').locator('.fa-cog').click()
    const page = overlay.page
    expect(await page.evaluate(() => document.documentElement.dataset.wokeArt)).toBe(game)
    await page.getByTitle(RELOAD).hover()
    const card = page.getByRole('tooltip')
    await expect(card).toHaveText(RELOAD)
    await expect(card).toHaveClass(/w-tip-card/)
    // The game art's frame, or (no art) the bronze line.
    expect(await card.evaluate((el, frame) => { const cs = getComputedStyle(el); return cs.borderImageSource !== 'none' || cs.borderTopColor === frame }, FRAME)).toBe(true)
    // Lit corner marks (game-look.css .w-corners).
    expect(await card.evaluate(el => getComputedStyle(el, '::after').content)).not.toBe('none')
    await overlay.snap(`title card framed ${game}`)
  })
}

test('a title hover shows the app card under the pointer and puts the title back', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  await overlay.widget('menu').locator('.fa-cog').click()
  const page = overlay.page
  const reload = page.getByTitle(RELOAD)
  await expect(reload).toBeVisible()
  const handle = await reload.elementHandle()

  await reload.hover()
  const card = page.getByRole('tooltip')
  await expect(card).toHaveText(RELOAD)
  // The browser's tooltip has nothing to draw while the card is up.
  expect(await handle!.getAttribute('title')).toBeNull()
  await overlay.snap('title card open')

  const box = (await card.boundingBox())!
  const btn = (await handle!.boundingBox())!
  const view = page.viewportSize()!
  expect(box.x).toBeGreaterThanOrEqual(0)
  expect(box.x + box.width).toBeLessThanOrEqual(view.width)
  expect(box.y + box.height).toBeLessThanOrEqual(view.height)
  // Sized to the text, not the 300 px help width.
  expect(box.width).toBeLessThan(300)
  expect(box.y).toBeGreaterThan(btn.y)

  await page.mouse.move(5, view.height - 5)
  // Something titled there may show its own card at once; this one is gone.
  await expect(card.filter({ hasText: RELOAD })).toHaveCount(0)
  expect(await handle!.getAttribute('title')).toBe(RELOAD)
})

test('pressing a titled button hides the card until the pointer leaves, and the title comes back', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  await overlay.widget('menu').locator('.fa-cog').click()
  const page = overlay.page
  const reload = page.getByTitle(RELOAD)
  const handle = (await reload.elementHandle())!
  await handle.hover()
  const card = page.getByRole('tooltip')
  await expect(card).toHaveText(RELOAD)
  const btn = (await handle.boundingBox())!
  await page.mouse.click(btn.x + btn.width / 2, btn.y + btn.height / 2)
  await expect(card).toHaveCount(0)
  // A nudge on the same button brings no card back, and no browser tooltip: the title stays off.
  await page.mouse.move(btn.x + btn.width / 2 + 1, btn.y + btn.height / 2)
  await page.waitForTimeout(700)
  await expect(card).toHaveCount(0)
  expect(await handle.getAttribute('title')).toBeNull()
  await page.mouse.move(5, page.viewportSize()!.height - 5)
  expect(await handle.getAttribute('title')).toBe(RELOAD)
})

test('the settings Close button stays put while hovered', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  await overlay.widget('menu').locator('.fa-cog').click()
  const page = overlay.page
  const close = page.locator('[data-w-settings] > header button:has(> .fa-times)')
  await close.hover()
  await expect(page.getByRole('tooltip')).toHaveText('Close')
  await expect(close).toBeVisible()
  await close.click()
  await expect(page.locator('[data-w-settings]')).toBeHidden()
})

// Its code comes in after the page is up: a hover before that shows nothing.
async function tipsReady (page: import('@playwright/test').Page) {
  await page.evaluate(() => {
    const el = document.createElement('div')
    el.id = 'tip-probe'
    el.title = 'ready'
    el.style.cssText = 'position:fixed;left:600px;top:600px;width:40px;height:40px;z-index:5000'
    document.body.appendChild(el)
  })
  await expect(async () => {
    await page.mouse.move(5, 5)
    await page.mouse.move(620, 620)
    await expect(page.getByRole('tooltip')).toHaveText('ready', { timeout: 1000 })
  }).toPass()
  await page.mouse.move(5, 5)
  await page.evaluate(() => { document.getElementById('tip-probe')!.remove() })
  await expect(page.getByRole('tooltip')).toHaveCount(0)
}

test('text cut short with "…" shows its whole text in the card, and text that fits shows none', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  const page = overlay.page
  await tipsReady(page)
  const LONG = 'Vendor recipes and Harvest rerolls worth doing right now'
  await page.evaluate((long) => {
    for (const [id, text, width] of [['cut', long, '90px'], ['fits', 'Short', '200px']]) {
      const el = document.createElement('div')
      el.id = id
      el.className = 'w-trunc'
      Object.assign(el.style, { position: 'fixed', left: '300px', top: id === 'cut' ? '300px' : '360px', width, zIndex: '5000' })
      el.textContent = text
      document.body.appendChild(el)
    }
  }, LONG)
  const card = page.getByRole('tooltip')
  await page.locator('#cut').hover()
  await expect(card).toHaveText(LONG)
  // Nothing is written onto the element.
  await page.mouse.move(5, 5)
  await expect(card).toHaveCount(0)
  expect(await page.locator('#cut').getAttribute('title')).toBeNull()
  await page.locator('#fits').hover()
  await page.waitForTimeout(700)
  await expect(card).toHaveCount(0)
})

test('a cut label inside a titled button shows the button\'s title, not the label', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  const page = overlay.page
  await tipsReady(page)
  await page.evaluate(() => {
    const btn = document.createElement('button')
    btn.id = 'titled'
    btn.title = 'Opens the whole list'
    Object.assign(btn.style, { position: 'fixed', left: '300px', top: '300px', width: '120px', padding: '10px', zIndex: '5000' })
    const label = document.createElement('span')
    label.className = 'w-trunc'
    label.style.display = 'block'
    label.textContent = 'A label far too long for this button'
    btn.appendChild(label)
    document.body.appendChild(btn)
  })
  const card = page.getByRole('tooltip')
  const box = (await page.locator('#titled').boundingBox())!
  await page.mouse.move(box.x + 3, box.y + 3)
  await page.mouse.move(box.x + 30, box.y + box.height / 2, { steps: 4 })
  await expect(card).toHaveText('Opens the whole list')
  await page.waitForTimeout(300)
  await expect(card).toHaveText('Opens the whole list')
  await page.mouse.move(5, 5)
  expect(await page.locator('#titled').getAttribute('title')).toBe('Opens the whole list')
})

// Settings follows the price check's Size, and so does a title card from it.
test('a title card in Settings is as big as Settings at a bigger Size', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true, patch: (c: { fontSize: number }) => { c.fontSize = 20 } })
  await tipsReady(overlay.page)
  await overlay.widget('menu').locator('.fa-cog').click()
  const page = overlay.page
  const reload = page.getByTitle(RELOAD)
  await expect(reload).toBeVisible()
  const zoomOf = (el: Element) => (el as Element & { currentCSSZoom: number }).currentCSSZoom
  const windowZoom = await reload.evaluate(zoomOf)
  await reload.hover()
  const card = page.getByRole('tooltip')
  await expect(card).toHaveText(RELOAD)
  expect(await card.evaluate(zoomOf)).toBeCloseTo(windowZoom * 1.25, 3)
  const box = (await card.boundingBox())!
  const view = page.viewportSize()!
  expect(box.x + box.width).toBeLessThanOrEqual(view.width)
  expect(box.y + box.height).toBeLessThanOrEqual(view.height)
})

// A chart shape's SVG <title> (patch marks, last league's line): the card shows it
// and follows what the page writes to it while hovered, as Vue patches it, an empty
// title too, which then stays empty after (review of PR 1426). data-native-title on
// a parent keeps the browser's own tooltip, for SVG too.
async function svgShape (page: import('@playwright/test').Page, id: string, native: boolean) {
  await page.evaluate(([id, native]) => {
    const box = document.createElement('div')
    if (native) box.setAttribute('data-native-title', '')
    box.style.cssText = 'position:fixed;left:900px;top:400px;z-index:5000'
    box.innerHTML = `<svg width="120" height="60"><rect id="${id}" width="120" height="60" fill="#444"><title>Patch 3.30.9</title></rect></svg>`
    document.body.append(box)
  }, [id, native] as const)
  return page.locator(`#${id}`)
}

test('an SVG title shows in the card, follows its text and comes back as the page left it', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  const page = overlay.page
  await tipsReady(page)
  const shape = await svgShape(page, 'svg-tip', false)
  // The page's own reference to the node, as Vue keeps one.
  await page.evaluate(() => { (window as any).__t = document.querySelector('#svg-tip title') })
  await shape.hover()
  const card = page.getByRole('tooltip')
  await expect(card).toHaveText('Patch 3.30.9')
  // Out of the shape while the card is up: the browser has nothing to draw.
  await expect(shape.locator('title')).toHaveCount(0)
  // New text while hovered: the card follows.
  await page.evaluate(() => { (window as any).__t.textContent = 'Patch 3.30.10' })
  await expect(card).toHaveText('Patch 3.30.10')
  // Emptied while hovered: no card, and empty it stays once the pointer leaves.
  await page.evaluate(() => { (window as any).__t.textContent = '' })
  await expect(card).toHaveCount(0)
  await page.mouse.move(5, 5)
  await expect(shape.locator('title')).toHaveCount(1)
  expect(await shape.locator('title').textContent()).toBe('')
  expect(overlay.errors).toEqual([])
})

test('data-native-title on a parent keeps an SVG title on the browser', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [], titleTips: true })
  await tipsReady(overlay.page)
  const page = overlay.page
  const shape = await svgShape(page, 'svg-native', true)
  await shape.hover()
  await page.waitForTimeout(800)
  await expect(page.getByRole('tooltip')).toHaveCount(0)
  await expect(shape.locator('title')).toHaveText('Patch 3.30.9')
})
