// Pins (WOKEPOET-207): a dock card stays on screen while you play, where you drag it, as see-through as you set it, with its
// own spot in hideouts and in maps.
import path from 'path'
import { test, expect, FIXTURES } from './harness'

const area = (id: string, seed: number) => `2026/11/12 12:00:00 3725546 1186a8a3 [DEBUG Client 25552] Generating level 83 area "${id}" with seed ${seed}`
const HIDEOUT = area('HideoutLuxurious', 1)
const MAP = area('MapWorldsStrand', 2)

const challenges = {
  wmType: 'woke-challenges',
  wmFlags: ['invisible-on-blur'],
  wmTitle: 'Challenges',
  anchor: { pos: 'tl', x: 10, y: 10 },
  dockIcon: true,
  hotkey: null,
  url: '',
  lastSynced: Date.now(),
  summary: { done: 23, total: 40, next: [{ n: 24, name: 'Stacked Scarabs' }, { n: 25, name: 'Corrupted Crystals' }] }
}

test('a dock card pins off the dock, drags, fades, and keeps a spot per place', async ({ overlay }) => {
  const { page } = overlay
  await overlay.boot({ widgets: [challenges] })
  await overlay.log([HIDEOUT])
  await overlay.hoverDockIcon('challenges')
  const icon = overlay.dockIcon('challenges')
  const pinBtn = icon.getByRole('button', { name: 'Pin this card' })
  await expect(pinBtn).toBeVisible()
  const b = (await pinBtn.boundingBox())!
  await overlay.moveMouse(Math.round(b.x + b.width / 2), Math.round(b.y + b.height / 2))
  await pinBtn.click()

  const pin = page.locator('[data-pin="dock:challenges"]')
  await expect(pin).toContainText('Stacked Scarabs')
  // The hover card makes way: the pin shows it now.
  await overlay.moveMouse(5, 5)
  await overlay.hoverDockIcon('challenges')
  await page.waitForTimeout(500)
  await expect(icon.locator('[data-dock-pin]')).toHaveCount(0)
  await overlay.moveMouse(5, 5)

  // Faded while the mouse is away, solid on it.
  await page.waitForTimeout(400)
  expect(Number(await pin.evaluate(el => getComputedStyle(el).opacity))).toBeCloseTo(0.85, 2)
  const head = pin.locator('[title^="Drag to move"]')
  const h = (await head.boundingBox())!
  await overlay.moveMouse(Math.round(h.x + 20), Math.round(h.y + h.height / 2))
  await expect.poll(() => pin.evaluate(el => getComputedStyle(el).opacity)).toBe('1')

  // The head's controls fade in with the mouse on the pin, in place: the
  // head keeps its size (polish round 2, pick A).
  const fade = pin.locator('[data-pin-fade]')
  await expect.poll(() => fade.evaluate(el => getComputedStyle(el).opacity)).toBe('1')
  const headBox = (await head.boundingBox())!
  // Scroll over the half-moon: less see-through steps of 5.
  await fade.hover()
  await page.mouse.wheel(0, 100)
  await expect(fade).toHaveAttribute('aria-label', 'See-through 80%')
  // While you set it, it shows that level, not solid.
  await expect.poll(() => pin.evaluate(el => getComputedStyle(el).opacity)).toBe('0.8')
  // A click turns the head into a slider: in its place, so the head keeps its
  // size and the pin's content doesn't move.
  await fade.click()
  await pin.locator('[data-pin-fade-range]').fill('40')
  await expect(fade).toHaveAttribute('aria-label', 'See-through 40%')
  await expect(pin.locator('[data-pin-slider]')).toContainText('40%')
  const slidingBox = (await head.boundingBox())!
  expect(Math.abs(slidingBox.height - headBox.height)).toBeLessThan(1)
  expect(Math.abs(slidingBox.width - headBox.width)).toBeLessThan(1)
  await expect.poll(() => pin.evaluate(el => getComputedStyle(el).opacity)).toBe('0.4')
  await fade.click()
  await pin.locator('[data-pin-fade-range]').waitFor({ state: 'detached' })
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await expect(fade).toHaveAttribute('aria-label', 'See-through 80%')
  await overlay.snap('pinned dock card')

  // Drag it in the hideout...
  await page.mouse.move(h.x + 20, h.y + h.height / 2)
  await page.mouse.down()
  await page.mouse.move(h.x + 320, h.y + 220, { steps: 6 })
  await page.mouse.up()
  const inHideout = (await pin.boundingBox())!
  expect(inHideout.x).toBeGreaterThan(h.x + 250)

  // ...and in a map it starts from the hideout spot, then keeps its own.
  await overlay.log([MAP])
  const m = (await pin.locator('[title^="Drag to move"]').boundingBox())!
  expect(Math.abs(m.x - inHideout.x)).toBeLessThan(4)
  await overlay.moveMouse(Math.round(m.x + 20), Math.round(m.y + m.height / 2))
  await page.mouse.move(m.x + 20, m.y + m.height / 2)
  await page.mouse.down()
  await page.mouse.move(m.x - 180, m.y + 40, { steps: 6 })
  await page.mouse.up()
  const inMap = (await pin.boundingBox())!
  await overlay.log([HIDEOUT])
  await expect.poll(async () => Math.round((await pin.boundingBox())!.x)).toBe(Math.round(inHideout.x))
  await overlay.log([MAP])
  await expect.poll(async () => Math.round((await pin.boundingBox())!.x)).toBe(Math.round(inMap.x))

  // Survives a reload.
  await page.reload()
  await expect(page.locator('[data-pin="dock:challenges"]')).toContainText('Stacked Scarabs')

  // Unpin: the dock card comes back on hover.
  const again = page.locator('[data-pin="dock:challenges"]')
  const close = again.locator('[data-pin-close]')
  const c = (await close.boundingBox())!
  await overlay.moveMouse(Math.round(c.x + c.width / 2), Math.round(c.y + c.height / 2))
  await close.click()
  await expect(again).toHaveCount(0)
})

const POB = {
  wmType: 'woke-pob-builds',
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tl', x: 5, y: 12 },
  pobExe: '',
  pinned: [],
  followChars: {},
  loadouts: {}
}
const BUILDS = {
  poe1: { ...POB, buildsDir: path.join(FIXTURES, 'pob'), activeBuild: 'Showcase.xml' },
  // Already PoE 2's settings (pob-builds/game-fields.ts).
  poe2: { ...POB, buildsDir: path.join(FIXTURES, 'pob-poe2'), activeBuild: 'Flameblast Gemling.xml', fieldsGame: 'poe2' }
}
const HOME = { poe1: HIDEOUT, poe2: area('HideoutFelled', 1) }

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: pins saved before only dock cards could be pinned are gone, and the dock card stays put`, async ({ overlay }) => {
    const { page } = overlay
    await page.setViewportSize({ width: 1920, height: 1080 })
    await page.addInitScript((relPath) => {
      const old = (id: string, kind: string, data: Record<string, string>) => ({ id, kind, title: 'Old', icon: 'fas fa-gem', opacity: 85, spots: { town: { x: 60, y: 10 } }, data })
      const both = (id: string, kind: string, data: Record<string, string>) => [old(id, kind, data), old(`${id}@poe2`, kind, { ...data, game: 'poe2' })]
      try {
        localStorage.setItem('woke.pins', JSON.stringify([
          ...both(`pob-tree:${relPath}`, 'pob-tree', { relPath }),
          ...both(`pob-slot:${relPath}:Body Armour`, 'pob-slot', { relPath, slot: 'Body Armour' }),
          ...both(`pob-next:${relPath}`, 'pob-next', { relPath }),
          old('atlas-tree:1:1', 'atlas-tree', { widget: '1', strategy: '1' }),
          ...both('item-price:Divine Orb', 'item-price', { name: 'Divine Orb' }),
          { id: 'dock:pob-builds', kind: 'dock', title: 'PoB builds', icon: 'fas fa-book', opacity: 60, spots: { town: { x: 30, y: 20 } }, data: { id: 'pob-builds' } }
        ]))
      } catch {}
    }, BUILDS[game].activeBuild)
    await overlay.boot({ game, widgets: [BUILDS[game]] })
    await overlay.log([HOME[game]])

    const pin = page.locator('[data-pin="dock:pob-builds"]')
    await expect(pin).toContainText(game === 'poe2' ? 'Your skills' : 'Your links')
    await expect(page.locator('[data-pin]')).toHaveCount(1)
    await overlay.moveMouse(5, 5)
    await expect.poll(() => pin.evaluate(el => Number(getComputedStyle(el).opacity))).toBeCloseTo(0.6, 2)
    const at = (await pin.boundingBox())!
    expect(Math.round(at.x)).toBe(1920 * 0.3)
    expect(Math.round(at.y)).toBe(1080 * 0.2)
    await overlay.snap(`old pins gone ${game}`)

    // The next change to a pin saves the list without them.
    const fade = pin.locator('[data-pin-fade]')
    const f = (await fade.boundingBox())!
    await overlay.moveMouse(Math.round(f.x + f.width / 2), Math.round(f.y + f.height / 2))
    await expect.poll(() => fade.evaluate(el => getComputedStyle(el).opacity)).toBe('1')
    await fade.hover()
    await page.mouse.wheel(0, 100)
    await expect(fade).toHaveAttribute('aria-label', 'See-through 55%')
    expect(await page.evaluate(() => (JSON.parse(localStorage.getItem('woke.pins')!) as Array<{ id: string }>).map(p => p.id))).toEqual(['dock:pob-builds'])
  })

  test(`${game}: the PoB icon's menu pins its card, and offers no pieces of the build`, async ({ overlay, fakeApp }) => {
    const { page } = overlay
    await page.setViewportSize({ width: 1920, height: 1080 })
    await overlay.boot({ game, widgets: [BUILDS[game]] })
    await overlay.log([HOME[game]])
    await overlay.hoverDockIcon('pob-builds')
    const icon = overlay.dockIcon('pob-builds')
    const box = (await icon.boundingBox())!
    await page.waitForTimeout(50)
    fakeApp.pressMouse(Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2), 2)
    fakeApp.releaseMouse(2)
    const menu = icon.locator('[data-dock-menu]')
    const pinCard = menu.locator('[data-menu-pin-card]')
    await expect(pinCard).toBeVisible()
    await expect(menu.getByRole('menuitem', { name: "Draw on the game's tree" })).toHaveCount(game === 'poe1' ? 1 : 0)
    for (const piece of [/^Passive tree$/, /^Next step$/, /^Main skill/, / · /]) await expect(menu.getByRole('menuitem', { name: piece })).toHaveCount(0)
    await overlay.snap(`PoB icon menu ${game}`)
    await pinCard.click()
    await expect(page.locator('[data-pin="dock:pob-builds"]')).toContainText(game === 'poe2' ? 'Your skills' : 'Your links')
  })
}
