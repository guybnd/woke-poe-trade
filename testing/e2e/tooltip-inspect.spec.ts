// The tooltip's Alt "Inspect", as the game's (Guy, 17 Dec: "make the various
// tooltips look exactly like in game, with the tabs, alt to pin, keywords"):
// Alt pins the tooltip, its underlined keywords then open their own tooltip,
// a skill's stat sets are tabs, and Esc lets it go. PoE 2 with Earthshatter
// (Guy's screenshot), PoE 1 with a unique that gives Onslaught.
import { test, expect, pressButton } from './harness'
import type { Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  // The palette mounts lazily: a key pressed before it's there opens nothing.
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  if (game === 'poe1') await overlay.searchPrices()
  return { panel, box }
}

// Ctrl+Space draws the picked gem's tooltip beside the list, in the panel, so
// its keywords open on hover there with no Alt.
test("PoE 2: a gem's tooltip has the game's tabs and keywords", async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  await box.fill('earthshatter')
  const card = panel.locator('[data-tip-tabs]').first().locator('xpath=..')
  const tabs = panel.locator('[data-tip-tabs] [role="tab"]')
  await expect(tabs).toHaveText(['Slam', 'Explosion'], { timeout: 15_000 })
  await expect(card).toContainText('Earthen Pillar duration')
  await expect(card).toContainText('Requires: One Hand Mace, Two Hand Mace')
  await expect(card).toContainText('Attack Damage:')
  await overlay.snap('poe2 earthshatter card, Slam tab')

  // Without Alt a keyword opens nothing, as in the game.
  const slam = card.locator('[data-keyword]', { hasText: /^Slam$/ }).first()
  await slam.hover()
  await overlay.page.waitForTimeout(150)
  await expect(overlay.page.locator('[data-keyword-tip]')).toHaveCount(0)
  // Held Alt: a keyword opens its own tooltip, with the game's definition.
  await overlay.page.keyboard.down('Alt')
  await overlay.page.mouse.move(4, 4)
  await slam.hover()
  const kw = overlay.page.locator('[data-keyword-tip]')
  await expect(kw).toHaveCount(1)
  await expect(kw).toBeVisible()
  await expect(kw.locator('header')).toContainText('Slam')
  await overlay.snap('poe2 earthshatter card, Slam keyword open')
  // Let go: it closes.
  await overlay.page.keyboard.up('Alt')
  await expect(kw).toHaveCount(0)

  // The Explosion tab shows its own lines.
  await tabs.filter({ hasText: 'Explosion' }).click()
  await expect(card).toContainText('Explosion radius is 2 metres')
  await expect(card).not.toContainText('Earthen Pillar duration')
  await overlay.snap('poe2 earthshatter card, Explosion tab')
  expect(overlay.errors).toEqual([])
})

// A row that isn't the picked one opens the hover tooltip. Held Alt inspects it,
// as in the game (Guy, 17 Dec): letting go closes all but the Alt+clicked keywords.
test('PoE 2: held Alt inspects a hover tooltip; Alt+click keeps a keyword past the release', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  const tip = overlay.page.locator('[role="tooltip"]:not([data-keyword-tip])')
  const word = tip.locator('[data-keyword]').first()
  await expect(async () => {
    await box.fill('earth')
    await panel.locator('button:not([data-selected])').filter({ hasText: /^Earth/ }).first().hover({ timeout: 1000 })
    await expect(word).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip.locator('[data-tip="pin-hint"]')).toContainText('Inspect')
  // Earthshatter's picture, top right behind the text, as the game's skill tooltip.
  const art = tip.locator('[data-tip-art]')
  await expect(art).toBeVisible()
  await expect.poll(() => art.evaluate(el => (el as HTMLImageElement).naturalWidth)).toBeGreaterThan(0)
  expect(await tip.evaluate(el => getComputedStyle(el).pointerEvents)).toBe('none')

  // Alt held: pinned. It takes the mouse and stays when the pointer leaves the row.
  await overlay.page.keyboard.down('Alt')
  await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
  expect(await tip.evaluate(el => getComputedStyle(el).pointerEvents)).toBe('auto')
  await expect(tip.locator('[data-tip="pin-hint"]')).toContainText('Let go')
  await word.hover()
  const kws = overlay.page.locator('[data-keyword-tip]')
  await expect(kws).toBeVisible()
  await overlay.snap('poe2 hover tooltip, pinned, keyword open')
  // Guy (17 Dec): it opens above its word, never under the pointer, so it can't
  // chain into the next one by itself.
  const wordBox = (await word.boundingBox())!
  const kwBox = (await kws.first().boundingBox())!
  expect(kwBox.y + kwBox.height).toBeLessThanOrEqual(wordBox.y + 1)
  // Not kept: its own words open nothing, and it has no close button.
  const inner = kws.first().locator('[data-keyword]').first()
  if (await inner.count()) {
    await inner.hover()
    await overlay.page.waitForTimeout(100)
    await expect(kws).toHaveCount(1)
  }
  await expect(kws.first().locator('[data-tip-close]')).toHaveCount(0)
  await expect(kws.first()).toContainText('click: keep open')
  // Not kept, it closes the moment the pointer leaves, as the game's do (Guy, 17 Dec).
  await overlay.page.mouse.move(4, 4)
  await expect(kws).toHaveCount(0, { timeout: 150 })
  // Alt+click keeps it: it stays with the pointer gone, and gets an X.
  await word.hover()
  await word.click({ modifiers: ['Alt'] })
  await expect(kws.first()).toHaveAttribute('data-kw-held', 'true')
  await overlay.page.mouse.move(4, 4)
  await overlay.page.waitForTimeout(400)
  await expect(kws).toHaveCount(1)
  // The pinned tooltip has its own X.
  await expect(tip.locator(':scope > [data-tip-close]')).toBeVisible()

  // Alt let go: the inspected tooltip goes (the pointer is off its row), the
  // kept keyword stays where it was until its X; the palette stays open.
  const keptAt = (await kws.first().boundingBox())!
  await overlay.page.keyboard.up('Alt')
  await expect(tip).toHaveCount(0)
  await expect(kws).toHaveCount(1)
  const after = (await kws.first().boundingBox())!
  expect(Math.abs(after.x - keptAt.x) + Math.abs(after.y - keptAt.y)).toBeLessThan(2)
  await overlay.snap('poe2 kept keyword after Alt let go')
  await kws.first().locator('[data-tip-close]').click()
  await expect(kws).toHaveCount(0)
  await expect(box).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a unique\'s Onslaught opens the game\'s Onslaught tooltip once pinned', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  const tip = overlay.page.locator('[role="tooltip"]:not([data-keyword-tip])')
  await expect(async () => {
    await box.fill("kongor's undying rage")
    await panel.getByRole('button', { name: /^Kongor's Undying Rage/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Onslaught', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  const word = tip.locator('[data-keyword]', { hasText: /^Onslaught$/ }).first()
  await expect(word).toBeVisible()
  // Not pinned: the keyword opens nothing (the tooltip takes no mouse).
  await expect(overlay.page.locator('[data-keyword-tip]')).toHaveCount(0)

  await overlay.page.keyboard.down('Alt')
  await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
  await word.hover()
  const kw = overlay.page.locator('[data-keyword-tip]')
  await expect(kw).toBeVisible()
  await expect(kw).toContainText('increased Attack, Cast, and Movement Speed')
  await overlay.snap('poe1 unique tooltip, pinned, Onslaught open')

  // Letting go of Alt lets it go: the pointer is off its row, so it goes too,
  // and the unkept keyword with it.
  await overlay.page.keyboard.up('Alt')
  await expect(overlay.page.locator('[data-tip-pinned]')).toHaveCount(0)
  await expect(kw).toHaveCount(0)
  await expect(tip).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

// PoE 2's look, item by item, against Guy's in-game screenshots (17 Dec):
// each tooltip by itself, to lay over the game's. A gem is the game's skill
// tooltip (icon and name on the left, "Level:" first, no bar); the others the
// game's own header art per rarity.
const LOOKS: Array<{ query: string, name: string, frame: string, has?: string }> = [
  { query: 'sunder', name: 'Sunder', frame: 'gem-' },
  { query: 'briskwrap', name: 'Briskwrap', frame: 'unique', has: 'Body Armour' },
  { query: 'crown mace', name: 'Crown Mace', frame: 'normal', has: 'One Hand Mace' },
  { query: "glassblower's bauble", name: "Glassblower's Bauble", frame: 'currency' }
]
test('PoE 2: gem, unique, base and currency tooltips in the game\'s look', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  for (const look of LOOKS) {
    await box.fill(look.query)
    // The picked row draws its tooltip in place; another row's opens on hover.
    const inline = panel.locator(`[data-tip-game="poe2"][data-tip-frame^="${look.frame}"]`).filter({ hasText: look.name }).first()
    const hover = overlay.page.locator(`[role="tooltip"][data-tip-game="poe2"][data-tip-frame^="${look.frame}"]`).filter({ hasText: look.name }).first()
    let tip = inline
    await expect(async () => {
      if (await inline.isVisible()) { tip = inline; return }
      await panel.getByText(look.name, { exact: true }).first().hover({ timeout: 1000 })
      await expect(hover).toBeVisible({ timeout: 2000 })
      tip = hover
    }).toPass({ timeout: 20_000 })
    await test.info().attach(`poe2 look ${look.name}`, { body: await tip.screenshot(), contentType: 'image/png' })
    // The item class the game names first.
    if (look.has) await expect(tip).toContainText(look.has)
    if (look.frame.startsWith('gem-')) {
      // The uncut-gem badge sits in the header's corner, clear of the icon (Guy, 17 Dec).
      const badge = tip.locator('header [data-tip="gem-source"]')
      if (await badge.count()) {
        const b = (await badge.boundingBox())!
        const icon = (await tip.locator('header img').first().boundingBox())!
        expect(b.x).toBeGreaterThan(icon.x + icon.width)
      }
      // The skill tooltip: "Level:" in its lines, and no level bar.
      await expect(tip).toContainText('Level:')
      expect(await tip.evaluate(el => getComputedStyle(el.querySelector('header')!).textAlign)).toBe('left')
    } else {
      expect(await tip.evaluate(el => getComputedStyle(el.querySelector('header')!).backgroundImage)).toContain('/images/item-frame/poe2/')
    }
  }
  expect(overlay.errors).toEqual([])
})

// Guy's Sunder shot: a listed gem's support sockets are rings in the header's
// top right. A gem listing's row had no tooltip before this.
test('PoE 2: a listed skill gem shows the game\'s gem tooltip with a ring per support socket', async ({ overlay }) => {
  const gem = { frameType: 4, typeLine: 'Spark', baseType: 'Spark', sockets: Array.from({ length: 5 }, () => ({ group: 0, type: 'gem' })) }
  await routePoe2(overlay, { listings: [{ amount: 2, currency: 'exalted', fee: 1, item: gem }] })
  await overlay.boot({ game: 'poe2', patch: (c: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
    poe2League(c)
    c.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaInstant = false
  } })
  const panel = overlay.widget('price-check')
  await expect(async () => {
    await overlay.copyItem(poe2Item('SkillGemSockets'))
    await expect(panel).toContainText('Spark', { timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  const rows = panel.locator('.w-pc-table tbody tr[data-item-tip]')
  await expect(async () => {
    const search = panel.getByRole('button', { name: 'Search', exact: true })
    if (await search.isVisible()) await pressButton(search)
    await expect(rows).toHaveCount(1, { timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  await rows.first().locator('td').first().hover()
  const tip = overlay.page.locator('[data-tip-frame^="gem-"]').filter({ hasText: 'Spark' })
  await expect(tip).toBeVisible({ timeout: 10_000 })
  await expect(tip.locator('[data-gem-sockets] > i')).toHaveCount(5)
  await overlay.page.waitForTimeout(300)
  await test.info().attach('poe2 look listed gem sockets', { body: await tip.screenshot(), contentType: 'image/png' })
})
