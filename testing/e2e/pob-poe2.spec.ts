// PoB builds in PoE 2: PoE 2's Path of Building folder, its builds read and
// shown, its own passive tree, and the build in use in Ctrl+Space.
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { RESCUE_HOTKEY } from '../../ipc/KeyToCode'

test.describe.configure({ mode: 'parallel' })

const BUILDS = path.join(FIXTURES, 'pob-poe2')
const BUILD = 'Flameblast Gemling'

async function boot (overlay: Overlay, activeBuild: string | null = null, overlayActive = true, extra: Array<Record<string, unknown>> = [], buildsDir = BUILDS) {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({
    game: 'poe2',
    widgets: [{
      wmType: 'woke-pob-builds',
      wmWants: 'show',
      wmFlags: ['invisible-on-blur'],
      anchor: { pos: 'tl', x: 5, y: 12 },
      buildsDir,
      pobExe: '',
      pinned: [],
      activeBuild,
      followChars: {},
      // Already PoE 2's settings (pob-builds/game-fields.ts).
      fieldsGame: 'poe2'
    }, ...extra],
    overlayActive
  })
  return overlay.widget('woke-pob-builds')
}

async function openBuild (overlay: Overlay, extra: Array<Record<string, unknown>> = []) {
  const list = await boot(overlay, null, true, extra)
  await expect(list).toContainText(BUILD)
  await expect(list).toContainText('Hollow Form Monk')
  await list.getByText(BUILD).first().click()
  const detail = overlay.page.locator('[data-w-panel]').filter({ hasText: 'Open in PoB' })
  await expect(detail).toBeVisible()
  return detail
}

test("lists PoE 2's builds; the panel has PoE 2's parts only", async ({ overlay }) => {
  const detail = await openBuild(overlay)
  // PoE 2's loot filter takes build rules; trade searches are PoE 2's own.
  await expect(detail.getByRole('tab', { name: 'Leveling' })).toBeVisible()
  await expect(detail.getByRole('tab', { name: 'Filter' })).toBeVisible()
  await expect(detail.getByRole('tab', { name: 'Trades' })).toBeVisible()
  await expect(detail).toContainText('Skills')
  await expect(detail).not.toContainText('Gems by campaign order')
  // Skills view first: each skill with its supports under it, PoE 2 gem icons on both.
  await expect(detail).not.toContainText('Gems by uncut gem')
  await expect(detail.locator('[class*="skills"]').filter({ hasText: 'Flameblast' }).locator('img.w-game-icon').first()).toBeVisible()
  await expect(detail.locator('[class*="supports"]').filter({ hasText: 'Controlled Destruction' }).locator('img.w-game-icon').first()).toBeVisible()
  // No item named: no empty row above the skill line.
  const flameblastGroup = detail.locator('[class*="linkGroup"]').filter({ hasText: 'Flameblast' }).first()
  await expect(flameblastGroup.locator('> div').first()).toContainText('Flameblast')
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 leveling skills')
  // PoE 2 has no gem vendors: the switch's other view lists the build's gems by the uncut gem that cuts them.
  await detail.locator('.w-seg button').filter({ hasText: 'Uncut gems' }).click()
  await expect(detail).toContainText('Gems by uncut gem')
  await expect(detail.locator('[class*="gemRow"]').filter({ hasText: 'Flameblast' }).locator('img.w-game-icon').first()).toBeVisible()
  await expect(detail).toContainText('Uncut Skill Gem')
  await expect(detail).toContainText('Uncut Support Gem')
  await expect(detail).toContainText('No uncut gem makes these')
  // A gem's full tooltip from the 1.0 game files: cost, cast time, damage.
  const flameblast = detail.locator('[data-goto-spot="uncut-gems"]').locator('xpath=..').getByText('Flameblast', { exact: true }).first()
  await flameblast.scrollIntoViewIfNeeded()
  await flameblast.hover()
  const gemTip = overlay.page.getByRole('tooltip')
  await expect(gemTip).toContainText('Cast Time: 0.25 sec')
  await expect(gemTip).toContainText('Critical Hit Chance: 8%')
  await expect(gemTip).toContainText(/Deals \d+ to \d+ Fire Damage/)
  // The uncut gem that cuts it, as a badge in the header's corner: its art and tier XIII.
  const source = gemTip.locator('header [data-tip="gem-source"]')
  await expect(source).toHaveText('XIII')
  await expect(source).toHaveAttribute('title', 'Cut from an Uncut Skill Gem of level 13 or higher')
  await expect(source.locator('img.w-game-icon')).toBeVisible()
  // Readable in words too: the hover tooltip ignores the mouse, so the badge's title never shows.
  await expect(gemTip).toContainText('Cut from an Uncut Skill Gem of level 13 or higher')
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 gem tooltip')
  await overlay.page.mouse.move(5, 5)
  // Saved on PoB's 0.5 tree, drawn on 1.0's.
  await expect(detail.getByText(/Made on PoB's 0\.5 tree: \d+ passives? (isn't|aren't) on the 1\.0 tree/)).toBeVisible()
  await overlay.page.waitForTimeout(800)
  await overlay.snap('poe2 build detail')
  await detail.getByRole('tab', { name: 'Gear' }).click()
  await expect(detail).toContainText('Mageblood')
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 build gear')
})

test("the Filter tab sets PoE 2's build rules: no gem or link rows", async ({ overlay }) => {
  // The loot filter as every PoE 2 player has it: its first start fills in the rest.
  const detail = await openBuild(overlay, [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'] }])
  await detail.getByRole('tab', { name: 'Filter' }).click()
  const rows = detail.locator('[data-build2-rule]')
  await expect(rows).toHaveCount(3)
  await expect(detail).toContainText('My uniques')
  await expect(detail).not.toContainText('Show my gems while levelling')
  await expect(detail).not.toContainText('Linked items in my colours')
  const bases = detail.locator('[data-build2-rule="bases"]')
  // Each rule ends in a switch, as in Settings.
  const sw = bases.getByRole('switch')
  await expect(sw).toHaveAttribute('aria-checked', 'false')
  await sw.click()
  await expect(sw).toHaveAttribute('aria-checked', 'true')
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 build filter tab')
})

test("the tree button draws PoE 2's tree with the build's points", async ({ overlay }) => {
  const detail = await openBuild(overlay)
  await detail.getByRole('button', { name: 'Passive tree' }).click()
  const tree = overlay.page.locator('[data-w-panel]').filter({ hasText: 'Passive tree' }).filter({ has: overlay.page.locator('canvas') })
  await expect(tree).toBeVisible()
  await expect(tree).toContainText('points')
  // Weapon set passives are counted apart, by set, each set named.
  await expect(tree.getByText(/\d+ on set I, \d+ on set II/)).toBeVisible()
  await expect(tree).toContainText("Made on PoB's 0.5 tree")
  // Weapon set I is held first; its passives count in Totals, set II's fade.
  const setChips = tree.locator('[data-weapon-sets]')
  await expect(setChips).toContainText('Weapon set I')
  await expect(setChips).toContainText('Weapon set II')
  await expect(setChips.getByRole('button', { name: 'Weapon set I', exact: true })).toHaveAttribute('aria-pressed', 'true')
  await overlay.page.waitForTimeout(800)
  await overlay.snap('poe2 tree')
  // The game's node art (icons, frames, the medallion) from the game files.
  const canvas = tree.locator('canvas[data-art]')
  await expect(canvas).toHaveAttribute('data-art', 'ready')
  const box = (await canvas.boundingBox())!
  // Hovering and a short pan move the drawn picture: the tree isn't drawn again
  // (a redraw per mouse move froze the overlay). The ascendancy's picture in the
  // middle has arrived (it draws the tree again).
  await expect(canvas).toHaveAttribute('data-middle', 'ready')
  await overlay.page.waitForTimeout(400)
  const draws = Number(await canvas.getAttribute('data-draws'))
  expect(draws).toBeGreaterThan(0)
  for (let i = 0; i < 30; i++) await overlay.page.mouse.move(box.x + 40 + i * (box.width - 80) / 30, box.y + box.height / 2 + (i % 5) * 12)
  await overlay.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(box.x + box.width / 2 + 60, box.y + box.height / 2 + 40, { steps: 8 })
  await overlay.page.mouse.up()
  await overlay.page.waitForTimeout(300)
  expect(Number(await canvas.getAttribute('data-draws'))).toBe(draws)
  // A full draw stays short, without the graphics card.
  expect(Number(await canvas.getAttribute('data-draw-ms'))).toBeLessThan(400)
  // The rescue hotkey gives the clicks back to the game with the tree open.
  expect(overlay.app.overlayTakesClicks()).toBe(true)
  await overlay.pressHotkey(RESCUE_HOTKEY)
  expect(overlay.app.overlayTakesClicks()).toBe(false)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await overlay.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
  for (let i = 0; i < 7; i++) { await overlay.page.mouse.wheel(0, -100); await overlay.page.waitForTimeout(60) }
  await overlay.page.waitForTimeout(400)
  await overlay.snap('poe2 tree zoomed in')
  await canvas.dblclick()
  await tree.getByRole('button', { name: 'Totals' }).click()
  await expect(tree).toContainText('Intelligence')
  await expect(tree).toContainText('Weapon set passives: set I only.')
  const totalsOf = async () => (await tree.innerText()).replace(/set I+ only/, '')
  const setOne = await totalsOf()
  await setChips.getByRole('button', { name: 'Weapon set II', exact: true }).click()
  await expect(tree).toContainText('Weapon set passives: set II only.')
  // Set II's passives give other stats than set I's.
  expect(await totalsOf()).not.toBe(setOne)
  await overlay.page.waitForTimeout(300)
  await overlay.snap('poe2 tree totals')
})

// The website's picture: a finished build saved on 1.0's own tree, so every path joins up.
test('a build saved on the 1.0 tree is drawn whole, with no old tree note', async ({ overlay }) => {
  const list = await boot(overlay, null, true, [], path.join(FIXTURES, 'pob-poe2-site'))
  await list.getByText('Dagger Infiltrator').first().click()
  const detail = overlay.page.locator('[data-w-panel]').filter({ hasText: 'Open in PoB' })
  await detail.getByRole('button', { name: 'Passive tree' }).click()
  const tree = overlay.page.locator('[data-w-panel]').filter({ hasText: 'Passive tree' }).filter({ has: overlay.page.locator('canvas') })
  await expect(tree).toContainText(/\d+ points · 8 ascendancy/)
  await expect(tree).not.toContainText("Made on PoB's")
  const canvas = tree.locator('canvas[data-art]')
  await expect(canvas).toHaveAttribute('data-art', 'ready')
  await expect(canvas).toHaveAttribute('data-middle', 'ready')
  await overlay.page.waitForTimeout(800)
  await overlay.snap('poe2 tree of a 1.0 build')
})

test('Ctrl+Space finds a skill of the build in use', async ({ overlay }) => {
  await boot(overlay, `${BUILD}.xml`, false)
  await overlay.pressHotkey('Ctrl + Space')
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toBeVisible()
  await expect(async () => {
    await box.fill('flameblast')
    await expect(palette.getByText(`In ${BUILD}`).first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 search skill')
  await box.fill('build')
  await expect(palette.getByText(BUILD).first()).toBeVisible()
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 search build')
})

test("the Character tab compares the build with your character's PoB import", async ({ overlay }) => {
  const detail = await openBuild(overlay)
  await detail.getByRole('tab', { name: 'Character' }).click()
  // Gemling import.xml: PoB's import of the character, six points short,
  // other legs and one support missing.
  await expect(detail).toContainText('PoB import')
  await expect(detail.getByText(/[1-6] to take/).first()).toBeVisible()
  await expect(detail).toContainText('Gale Stride')
  await expect(detail.getByText('Decree of Flight').first()).toBeVisible()
  await expect(detail.locator('[title="Missing on your character"]').filter({ hasText: 'Controlled Destruction' })).toBeVisible()
  // Resists and attributes from PoB's numbers: the import is short on Cold
  // and Intelligence; Next to buy lists the other legs.
  const def = detail.getByTestId('poe2-char-defences')
  await expect(def).toContainText('68%')
  await expect(detail.getByText('need 150 Intelligence, you have 140')).toBeVisible()
  await expect(detail.getByTestId('poe2-char-buy').filter({ hasText: 'Decree of Flight' })).toBeVisible()
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 character tab')
})

test("Ctrl+Space shows the build against your character's import", async ({ overlay }) => {
  await boot(overlay, `${BUILD}.xml`, false)
  await overlay.pressHotkey('Ctrl + Space')
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toBeVisible()
  await expect(async () => {
    await box.fill('character')
    await expect(palette.getByText(/[1-6] to take, 0 to refund/).first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await overlay.page.waitForTimeout(500)
  await overlay.snap('poe2 search character')
})

test("PoE 2's stat strip: Life, ES and each resist in its colour; Mine and the gem list tick boxes", async ({ overlay }) => {
  const detail = await openBuild(overlay)
  await expect(detail.locator('[data-stat="Life"] [data-ele="life"]')).toHaveText('2,220')
  await expect(detail.locator('[data-stat="ES"] [data-ele="es"]')).toBeVisible()
  const res = detail.locator('[data-stat="Resists"]')
  await expect(res.locator('[data-ele="fire"]')).toHaveText('75')
  await expect(res.locator('[data-ele="cold"]')).toBeVisible()
  await expect(res.locator('[data-ele="lightning"]')).toBeVisible()
  // Labels, not lower-case hints.
  await expect(detail.locator('[data-stat]').filter({ hasText: 'Resists' })).toHaveCount(1)
  // Not the build in use: a preview, and no sentence on the tab.
  await expect(detail.locator('[data-build-preview]')).toBeVisible()
  await expect(detail).not.toContainText('Other windows use your active build')
  await overlay.snap('poe2 stat strip')
})
