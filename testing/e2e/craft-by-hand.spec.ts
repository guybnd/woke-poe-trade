// Changing the item by hand in Craft (Guy, 24 Dec): any rarity from anything,
// uncorrupt, sockets and runes, mods that raise the rarity, and PoE 1's
// corrupted implicits. Real items from each game.
import { test, expect, type Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }

async function open (overlay: Overlay, item: string, game: 'poe1' | 'poe2') {
  await overlay.boot(game === 'poe2' ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(item, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft-card]')).toBeVisible(SLOW)
  return win
}

for (const [game, rare, unique] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'items/unique-carcass-jack-6l.txt'],
  ['poe2', 'poe2/RareFlail.txt', 'poe2/UniqueItem.txt']
] as const) {
  test(`Craft by hand, ${game}: to Normal, then clicked mods make it Magic and Rare`, async ({ overlay }) => {
    test.setTimeout(90_000)
    const win = await open(overlay, rare, game)
    const logHead = async () => (await win.locator('[data-craft-log-fold]').boundingBox())!.height
    const head = await logHead()
    const on = (r: string) => expect(win.locator(`[data-craft-rarity="${r}"]`)).toHaveAttribute('aria-pressed', 'true')
    await win.locator('[data-craft-rarity="normal"]').click()
    await on('normal')
    await expect(win.locator('[data-craft-row="on"]')).toHaveCount(0)
    const add = async (side: string) => {
      const row = win.locator(`[data-craft-side="${side}"] [data-craft-key]:not(:has([data-craft-row="on"])):not(:has([data-craft-lock-kind]))`).first()
      await row.locator('[data-craft-row]').click()
      const tier = row.locator('[data-craft-tier-add]').first()
      if (await tier.count()) await tier.click()
    }
    await add('prefix')
    await on('magic')
    await add('suffix')
    await on('magic')
    await add('prefix')
    await on('rare')
    await expect(win.locator('[data-craft-row="on"]')).toHaveCount(3)
    // The log's heading keeps its one line, whatever the last step says.
    expect(await logHead()).toBeCloseTo(head, 0)
    await overlay.snap(`craft-by-hand-added-${game}`)
    await win.locator('[data-craft-undo]').click()
    await on('magic')
  })

  test(`Craft by hand, ${game}: corrupted by a Vaal Orb, uncorrupted in a click`, async ({ overlay }) => {
    const win = await open(overlay, rare, game)
    const un = win.locator('[data-craft-uncorrupt]')
    await expect(un).toBeDisabled()
    await win.locator('[data-craft-action="vaal"]').click()
    if (game === 'poe1') {
      // Each implicit with its own chance, likeliest first, adding up to 100%.
      const rows = win.locator('[data-craft-enchant]')
      await expect(rows.first()).toBeVisible(SLOW)
      expect(await rows.count()).toBeGreaterThan(10)
      const p = (await win.locator('[data-craft-enchant-chance]').allTextContents()).map(parseFloat)
      expect(Math.abs(p.reduce((n, x) => n + x, 0) - 100)).toBeLessThan(2)
      await overlay.snap('craft-by-hand-implicits')
    }
    await win.locator('[data-craft-use]').click()
    await expect(win.locator('[data-craft-corrupted]')).toBeVisible()
    await un.click()
    await expect(win.locator('[data-craft-corrupted]')).toHaveCount(0)
    await expect(un).toBeDisabled()
  })

  test(`Craft by hand, ${game}: a unique becomes its base at any rarity, and Undo brings it back`, async ({ overlay }) => {
    const win = await open(overlay, unique, game)
    await win.locator('[data-craft-rarity="normal"]').click()
    await expect(win.locator('[data-craft-side="prefix"] [data-craft-row="can"]').first()).toBeVisible(SLOW)
    await overlay.snap(`craft-by-hand-unique-${game}`)
    await win.locator('[data-craft-undo]').click()
    await expect(win.locator('[data-craft-unique-vaal]')).toBeVisible()
  })
}

test('Craft by hand, poe2: sockets added, a rune in and out, its line on the card', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareFlail.txt', 'poe2')
  const box = win.locator('[data-craft-socketed]')
  await expect(box).toBeVisible(SLOW)
  const count = box.locator('[data-craft-socket-count]')
  const was = Number((await count.textContent())!.split('/')[1])
  const out = box.locator('[data-craft-runes-out]')
  await box.locator('[data-craft-fold]').first().click()
  if (await out.count()) await out.click()
  await expect(count).toHaveText(`0/${was}`)
  if (was < 3) {
    await box.locator('[data-craft-socket-more]').click()
    await expect(count).toHaveText(`0/${was + 1}`)
  }
  const rune = box.locator('[data-craft-rune]').first()
  await rune.locator('[data-craft-socket]').click()
  await expect(box.locator('[data-craft-unsocket]')).toHaveCount(1)
  await overlay.snap('craft-by-hand-runes')
  await box.locator('[data-craft-unsocket]').click()
  await expect(box.locator('[data-craft-runes-held]')).toHaveCount(0)
})
