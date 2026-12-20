// Craft's lists (Guy, 20 Dec, picks B / C / A): a Time-Lost jewel's radius mods
// lead with a Notable / Small tag; every list drops the columns that say nothing
// (T1 on every row, no odds), while gear with real tiers keeps them. Both games.
import { test, expect, type Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

test('Craft rows, poe2: a Time-Lost Sapphire shows Notable / Small tags and only the mod text', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareTimeLostSapphire.txt', 'poe2')
  await expect(win.locator('[data-craft-card]')).toContainText('Loath Shine', SLOW)
  const pre = win.locator('[data-craft-side="prefix"]')
  await expect(pre.locator('[data-craft-list]')).toHaveAttribute('data-craft-cols', 'minmax(0, 1fr) auto', SLOW)
  await expect(pre.locator('[data-craft-tier-text]')).toHaveCount(0)
  // The item's own Small mod: tag, then just what it grants; the full line on hover.
  const own = pre.locator('[data-craft-row="on"] [data-craft-radius="Small"]').first()
  await expect(own).toHaveText(/^Small\s*2% increased Damage while Shapeshifted$/)
  await expect(own).toHaveAttribute('title', 'Small Passive Skills in Radius also grant 2% increased Damage while Shapeshifted')
  expect(await pre.locator('[data-craft-radius="Notable"]').count()).toBeGreaterThan(5)
  await expect(pre).not.toContainText('Passive Skills in Radius also grant')
  // The item card keeps the game's own wording.
  await expect(win.locator('[data-craft-card]')).toContainText('Small Passive Skills in Radius also grant')
  // Delirium: grouped by side, the radius tag there too.
  const emo = win.locator('[data-craft-emotions]')
  await expect(emo.locator('[data-craft-emotion-side]').first()).toBeVisible(SLOW)
  await expect(emo.locator('[data-craft-emotion="Ancient Liquid Paranoia"] [data-craft-radius="Notable"]')).toHaveText(/^Notable\s*\(1-2\)% increased Cast Speed$/)
  // The grade sits under the name, so the mod text gets the room (Guy, 20 Dec: rows wrapped).
  const para = emo.locator('[data-craft-emotion="Ancient Liquid Paranoia"]')
  const name = (await para.locator('[class*="name"]').boundingBox())!
  const grade = (await para.locator('[data-craft-emotion-grade]').boundingBox())!
  expect(grade.y).toBeGreaterThanOrEqual(name.y + name.height - 2)
  expect(Math.abs(grade.x - name.x)).toBeLessThan(2)
  await overlay.snap('craft-rows-timelost-poe2')
})

test('Craft rows, poe2: a ring keeps its tier column (T1-T8) and odds', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const suf = win.locator('[data-craft-side="suffix"]')
  await expect(suf.locator('[data-craft-tier-text]').first()).toHaveText(/^T\d/, SLOW)
  await expect(suf.locator('[data-craft-list]')).toHaveAttribute('data-craft-cols', /^1em max\(.+\) minmax\(0, 1fr\) minmax\(2\.6rem, auto\)$/)
  // No gap left after the widest tier label (Guy, 20 Dec): the mod starts a row gap after it.
  // Measured on the widest label: the smallest gap of all the rows.
  const gap = await suf.evaluate(el => Math.min(...[...el.querySelectorAll('[data-craft-row]')].flatMap(r => {
    const t = r.querySelector('[data-craft-tier-text]'); const x = r.querySelector('[class*="rowText"]')
    return t && x ? [x.getBoundingClientRect().left - t.getBoundingClientRect().right] : []
  })))
  expect(gap).toBeGreaterThanOrEqual(0)
  expect(gap).toBeLessThan(16)
  await overlay.snap('craft-rows-ring-poe2')
})

test('Craft rows, poe1: a Cobalt Jewel drops the T1 column and keeps its odds', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-jewel-cobalt.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Grim Spark', SLOW)
  const pre = win.locator('[data-craft-side="prefix"]')
  await expect(pre.locator('[data-craft-list]')).toHaveAttribute('data-craft-cols', 'minmax(0, 1fr) minmax(2.6rem, auto)', SLOW)
  await expect(pre.locator('[data-craft-tier-text]')).toHaveCount(0)
  await expect(pre.locator('[data-craft-unknown]')).toHaveCount(0)
  await expect(win.locator('[data-craft-emotions]')).toHaveCount(0)
  await overlay.snap('craft-rows-cobalt-poe1')
})

// The bar between the left side and the lists (Guy, 20 Dec): drag it, the left
// side follows and keeps that width; double-click goes back to the default.
for (const game of ['poe1', 'poe2'] as const) {
  test(`Craft split, ${game}: dragging the bar widens the left side, double-click resets it`, async ({ overlay }) => {
    const win = await open(overlay, game === 'poe2' ? 'poe2/RareTimeLostSapphire.txt' : 'items/rare-jewel-cobalt.txt', game === 'poe2' ? 'poe2' : undefined)
    const left = win.locator('[data-craft-left]')
    const bar = win.locator('[data-craft-split]')
    await expect(bar).toBeVisible(SLOW)
    const before = (await left.boundingBox())!.width
    const b = (await bar.boundingBox())!
    expect(b.height).toBeGreaterThan(200)
    const m = overlay.page.mouse
    await m.move(b.x + b.width / 2, b.y + 100)
    await m.down()
    await m.move(b.x + b.width / 2 + 60, b.y + 100, { steps: 4 })
    await m.move(b.x + b.width / 2 + 120, b.y + 100, { steps: 4 })
    await m.up()
    await expect.poll(async () => (await left.boundingBox())!.width).toBeGreaterThan(before + 100)
    // Narrower than the default is fine too, down to a floor.
    const wide = (await left.boundingBox())!.width
    const b2 = (await bar.boundingBox())!
    await m.move(b2.x + b2.width / 2, b2.y + 100)
    await m.down()
    await m.move(b2.x - 2000, b2.y + 100, { steps: 6 })
    await m.up()
    await expect.poll(async () => (await left.boundingBox())!.width).toBeLessThan(wide - 100)
    expect((await left.boundingBox())!.width).toBeGreaterThan(150)
    await bar.dblclick()
    await expect.poll(async () => Math.round((await left.boundingBox())!.width)).toBe(Math.round(before))
  })
}

// Number keys right after the Craft key, with no click yet (Guy, 20 Dec): the
// rail's orb, never a search typed with that digit. Past the last orb too.
for (const game of ['poe1', 'poe2'] as const) {
  test(`Craft keys, ${game}: 1 after the Craft key picks up the first orb, no search opens`, async ({ overlay }) => {
    const win = await open(overlay, game === 'poe2' ? 'poe2/RareRingResLife.txt' : 'items/rare-jewel-cobalt.txt', game === 'poe2' ? 'poe2' : undefined)
    const first = win.locator('[data-craft-key-mark="1"]')
    await expect(first).toHaveText('1', SLOW)
    const orb = win.locator('[data-craft-action]:has([data-craft-key-mark="1"])')
    await overlay.page.keyboard.press('1')
    await expect(orb).toHaveClass(/_on_/)
    await overlay.page.keyboard.press('9')
    await overlay.page.waitForTimeout(300)
    await expect(overlay.widget('woke-search').locator('input')).not.toBeVisible()
  })
}

// Each essence under the side it adds to (Guy, 21 Dec): on a sceptre, Perfect
// Essence of Command is a suffix while its lower ranks are prefixes.
test('Craft essences, poe2: Perfect Essence of Command sits under Suffixes on a sceptre', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/MagicOmenSceptre.txt', 'poe2')
  const grid = win.locator('[data-craft-essence-grid]')
  if (!await grid.locator('[data-craft-essence-heads]').count()) await win.locator('[data-craft-essences]').click()
  await expect(grid.locator('[data-craft-essence-for="suffix"] [data-craft-essence="Perfect Essence of Command"]')).toBeVisible(SLOW)
  await expect(grid.locator('[data-craft-essence-for="prefix"] [data-craft-essence="Greater Essence of Command"]')).toBeVisible()
  await expect(grid.locator('[data-craft-essence-for="prefix"] [data-craft-essence="Perfect Essence of Command"]')).toHaveCount(0)
})
