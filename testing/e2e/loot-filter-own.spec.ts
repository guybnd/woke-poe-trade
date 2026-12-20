// The loot filter editor on a NeverSink filter in a temp filter folder.
// The Currency weights categories, Always on, our own filter and the tutorial.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

// Guy 2026-12-19: "why i cant press on small on gold to enable it". From Very
// strict up Strictness squeezes gold's Small out; its switch turns it on again.
test('Gold: Small squeezed out by Very strict turns on from the ruler', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/4-VERY-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true, tuning: 'woke' } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="gold"]').click()
  const goldRuler = page.locator('[data-gold-ruler]')
  const small = goldRuler.getByRole('switch', { name: 'Gold: Show Small' })
  await expect(goldRuler.locator('[data-currency-step-squeezed="1"]')).toHaveCount(1)
  await expect(small).toHaveAttribute('aria-checked', 'false')
  await small.click()
  await expect(goldRuler.locator('[data-currency-step-squeezed="1"]')).toHaveCount(0)
  await expect(small).toHaveAttribute('aria-checked', 'true')
  await overlay.snap('loot tab, gold small on at very strict')
  // Off again: back to Strictness.
  await small.click()
  await expect(small).toHaveAttribute('aria-checked', 'false')
  await expect(goldRuler.locator('[data-currency-step-squeezed="1"]')).toHaveCount(1)
})

test('Currency weights: categories fold open, an item opens its editor, and the ground pile opens an item', async ({ overlay, fakeApp }) => {
  // A long walk through the whole Loot tab; it ran near the 45 s limit on CI.
  test.slow()
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  // The Loot tab: a rail of classes, Currency first.
  await expect(page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-currency-cat="gold"]')).toHaveCount(0)
  // Gold: its own page, open, with the pile size ruler on top.
  await page.locator('[data-loot-class="gold"]').click()
  await expect(page.locator('[data-currency-item="Gold"]')).toBeVisible()
  await expect(page.locator('[data-currency-cat="orbs"]')).toHaveCount(0)
  await overlay.snap('loot tab, gold')
  // Every step can be turned off, Gold's too (Guy 2026-11-30: "why cant i
  // turn this off"): the popover's switch, first by the step's name.
  const goldRuler = page.locator('[data-gold-ruler]')
  await goldRuler.getByRole('button', { name: 'Gold: Small look and sound', exact: true }).click()
  const goldPop = page.locator('[data-currency-step-editor]')
  await goldPop.getByRole('switch', { name: 'Gold: Show Small' }).click()
  await expect(goldRuler.getByRole('switch', { name: 'Gold: Show Small' })).toHaveAttribute('aria-checked', 'false')
  await expect(goldPop.getByRole('switch', { name: 'Gold: Show Small' })).toHaveAttribute('aria-checked', 'false')
  await expect(goldRuler.getByRole('button', { name: 'Gold: Small look and sound', exact: true }).locator('..')).toHaveCSS('text-decoration-line', 'line-through')
  await overlay.snap('loot tab, gold small off')
  // Alt-tab to the game: the popover goes with the overlay.
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } })
  await expect(goldPop).toHaveCount(0)
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: false, overlay: true, usingHotkey: false } })
  await goldRuler.getByRole('switch', { name: 'Gold: Show Small' }).click()
  await expect(goldRuler.getByRole('switch', { name: 'Gold: Show Small' })).toHaveAttribute('aria-checked', 'true')
  // Fragments: priced on the same ladder, folded by boss.
  await page.locator('[data-loot-class="fragments"]').click()
  await expect(page.locator('[data-currency-cat="invites"]')).toBeVisible()
  await expect(page.locator('[data-currency-cat="shaper"]')).toBeVisible()
  await expect(page.locator('[data-currency-cat="orbs"]')).toHaveCount(0)
  await overlay.snap('loot tab, fragments')
  // Divination cards: folded by what the set turns into; a star marks one you collect.
  await page.locator('[data-loot-class="cards"]').click()
  const uniq = page.locator('[data-currency-cat="carduniq"]')
  await expect(uniq).toBeVisible()
  await uniq.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  const star = uniq.locator('[data-loot-collect]').first()
  await star.click()
  await expect(star).toHaveAttribute('aria-pressed', 'true')
  await expect(uniq).toContainText('1 custom')
  await overlay.snap('loot tab, cards')
  await star.click()
  await expect(uniq).not.toContainText('custom')
  // Uniques: bases priced by their best unique; boss-only bases are Always.
  await page.locator('[data-loot-class="uniques"]').click()
  const plain = page.locator('[data-currency-cat="uniqplain"]')
  await expect(plain).toBeVisible()
  await expect(page.locator('[data-currency-cat="uniqboss"] [data-loot-section-mode]').getByRole('button', { name: /: Always show/ })).toBeVisible()
  await plain.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(plain.locator('[data-currency-item]').first()).toBeVisible()
  // PoE 2's crafted-only sections (WOKEPOET-1005) never show in PoE 1.
  await expect(page.locator('[data-currency-cat="uniqcraft2"]')).toHaveCount(0)
  await overlay.snap('loot tab, uniques')
  // Gems: a row per poe.ninja band (level, quality, corrupted); Exceptional is Always.
  await page.locator('[data-loot-class="gems"]').click()
  const exc = page.locator('[data-currency-cat="gemexc"]')
  await expect(exc.locator('[data-loot-section-mode]').getByRole('button', { name: /: Always show/ })).toBeVisible()
  await exc.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(exc.locator('[data-currency-item="Enlighten Support 4/20c"]')).toBeVisible()
  await overlay.snap('loot tab, gems')
  // Maps: one slider for normal maps; blighted maps are priced below it.
  await page.locator('[data-loot-class="maps"]').click()
  const from = page.getByRole('slider', { name: 'Show maps from tier' })
  await from.fill('14')
  await expect(page.locator('[data-loot-maps]')).toContainText('under tier 14 hide')
  await overlay.snap('loot tab, maps')
  await from.fill('1')
  // Jewels: Abyss and Jewels folds, the unique jewels (set in Uniques), and
  // the cluster price rules, as on the Rules tab's Cluster page.
  await page.locator('[data-loot-class="jewels"]').click()
  const abyss = page.locator('[data-currency-cat="jewabyss"]')
  await expect(abyss).toBeVisible()
  await abyss.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(abyss.locator('[data-currency-item="Rare abyss jewel, item level 86+"]')).toBeVisible()
  // Jewels start Always: each row at its set look, no price. By price on the
  // header puts every row on the price ladder (Guy 2026-11-28).
  const row86 = abyss.locator('[data-currency-item="Rare abyss jewel, item level 86+"]')
  const head = abyss.locator('[data-loot-section-mode] button').first()
  await expect(head).toContainText('Always')
  await expect(row86).toContainText('Normal')
  await expect(row86.locator('[data-loot-row-state]')).toHaveAttribute('data-loot-row-state', 'price')
  await overlay.snap('loot tab, abyss jewel rows')
  await head.click()
  await page.locator('[data-state-chip-menu]').getByRole('menuitemradio', { name: /By price/ }).click()
  await expect(head).toContainText('By price')
  await expect(row86).toContainText('est.')
  // The menu closes on a pick now (no bias in it, Guy's H4): open it to pick Always again.
  await head.click()
  await page.locator('[data-state-chip-menu]').getByRole('menuitemradio', { name: /Always show/ }).click()
  await expect(row86).not.toContainText('est.')
  await expect(page.locator('[data-maps-pile] [data-map-drop]').first()).toBeVisible()
  await overlay.snap('loot tab, jewels')
  // Cluster jewels: one section, a fold per size, band rows and money enchant
  // rows on the Loot ruler (WOKEPOET-726). The price rules card is gone.
  await expect(page.locator('[data-loot-jewels]')).not.toContainText('Follow poe.ninja')
  const clus = page.locator('[data-currency-cat="jewclus"]')
  await clus.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  const large = clus.locator('[data-currency-sub="Large Cluster Jewel"]')
  await expect(large).toBeVisible()
  await large.locator('[role="button"][aria-expanded]').click()
  await expect(clus.locator('[data-currency-item="Large Cluster Jewel, 12 passives, item level 84+"]')).toContainText('12 passives, item level 84+')
  await expect(clus.locator('[data-currency-item="Large Cluster Jewel, 12 passives, item level 84+"]')).not.toContainText('Large Cluster Jewel,')
  await expect(clus.locator('[data-currency-item="Large Cluster Jewel, 12 passives, item level 84+"] [data-loot-row-state]')).toHaveAttribute('data-loot-row-state', 'price')
  await clus.scrollIntoViewIfNeeded()
  await test.info().attach('loot tab, cluster jewels', { body: await clus.screenshot(), contentType: 'image/png' })
  const ujewel = page.locator('[data-unique-jewel]').first()
  if (await ujewel.count()) {
    const name = await ujewel.getAttribute('data-unique-jewel')
    await ujewel.click()
    await expect(page.locator('[data-loot-class="uniques"]')).toHaveAttribute('aria-pressed', 'true')
    await expect(page.locator(`[data-currency-item="${name}"]`)).toBeVisible()
  }
  // League items: a fold per mechanic, rows by item level; a mechanic you
  // don't run goes Off in one click.
  await page.locator('[data-loot-class="league"]').click()
  const logs = page.locator('[data-currency-cat="lgexped"]')
  await expect(logs).toBeVisible()
  // Wombgifts have their own section (Guy 2026-11-28), so Alt+F gives them the Loot card.
  await expect(page.locator('[data-currency-cat="lgwomb"]')).toContainText('Wombgifts')
  await logs.locator('[data-loot-section-mode]').getByRole('button').click()
  await page.getByRole('menuitemradio', { name: /^Always hide/ }).click()
  await logs.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(logs.locator('[data-currency-item="Logbook, item level 83+"]')).toContainText('Hidden')
  await expect(page.locator('[data-maps-pile] [data-map-drop]').first()).toBeVisible()
  await overlay.snap('loot tab, league')
  await logs.locator('[data-loot-section-mode]').getByRole('button').click()
  await page.getByRole('menuitemradio', { name: /^By price/ }).click()
  // Recipes: each vendor recipe Off or the step it shows at in maps, by
  // default the step its reward's price reaches (By price).
  await page.locator('[data-loot-class="recipes"]').click()
  const six = page.locator('[data-loot-recipe="six"]')
  // One step button per recipe; a click opens the list (Guy's audit R1).
  const step = six.locator('[data-recipe-step-chip]')
  await expect(step).toHaveAttribute('data-recipe-step', 'auto')
  await step.click()
  await page.getByRole('menuitemcheckbox', { name: 'Normal', exact: true }).click()
  await expect(step).toHaveAttribute('data-recipe-step', '2')
  await overlay.snap('loot tab, recipes')
  await step.click()
  await page.getByRole('menuitemcheckbox', { name: /^By price/ }).click()
  await expect(step).toHaveAttribute('data-recipe-step', 'auto')
  // Levelling: where the Loot looks apply (everywhere by default) and the
  // currency that shows while levelling, each with its item tooltip.
  await page.locator('[data-loot-class="levelling"]').click()
  const gate = page.locator('[data-levelling-gate]')
  await expect(gate.getByRole('button', { name: 'Everywhere', pressed: true })).toBeVisible()
  const wisdom = page.locator('[data-levelling-item="Scroll of Wisdom"]')
  await expect(wisdom).toContainText('Normal')
  await expect(wisdom.getByRole('checkbox')).toBeChecked()
  // The rules below maps as an act timeline, the build section under it.
  await expect(page.locator('[data-levelling-timeline] [data-levelling-rule="Quest-like items"]')).toBeVisible()
  await gate.getByRole('button', { name: 'Maps only' }).click()
  await expect(page.locator('[data-levelling-on]')).toBeDisabled()
  await overlay.snap('loot tab, levelling')
  await gate.getByRole('button', { name: 'Everywhere' }).click()
  // The build template: Bow keeps bows and evasion; a chip turns one on.
  await page.locator('[data-levelling-build-type]').click()
  await page.getByRole('menuitemcheckbox', { name: 'Bow', exact: true }).click()
  // The build type draws the tag icon set: PoE 1's Bow passive art.
  await expect(page.locator('[data-levelling-build-type] img')).toHaveAttribute('src', '/images/tag-icons/poe1/bow.webp')
  const defences = page.locator('[data-levelling-defences]')
  await expect(defences.getByRole('button', { name: 'Evasion', pressed: true })).toBeVisible()
  await expect(defences.getByRole('button', { name: 'Armour', pressed: false })).toBeVisible()
  await defences.getByRole('button', { name: 'Armour' }).click()
  await expect(defences.getByRole('button', { name: 'Armour', pressed: true })).toBeVisible()
  await expect(page.locator('[data-levelling-weapons]').getByRole('button', { name: 'Bows', pressed: true })).toBeVisible()
  // Weapons by hands, each chip with its base's art (PoE 1 classes).
  await expect(page.locator('[data-weapon-group="ranged"]').getByRole('button', { name: 'Bows' })).toBeVisible()
  await expect(page.locator('[data-weapon-group="one"]').getByRole('button', { name: 'Thrusting One Hand Swords' })).toContainText('Thrusting')
  await expect(page.locator('[data-weapon-group="two"] img.w-game-icon').first()).toBeVisible()
  await expect(defences.locator('img.w-game-icon')).toHaveCount(3)
  await overlay.snap('loot tab, levelling build')
  await page.locator('[data-levelling-build-type]').click()
  await page.getByRole('menuitemcheckbox', { name: 'Auto (PoB)' }).click()
  await page.locator('[data-loot-class="currency"]').click()
  // All loot is one line until opened (Guy 2026-11-28): its step prices show folded.
  const allOpenBtn = page.locator('[data-loot-all-open]')
  if (await allOpenBtn.getAttribute('aria-expanded') === 'false') {
    await expect(allOpenBtn).toHaveAttribute('title', /Decent/)
    await allOpenBtn.click()
  }
  await expect(page.getByRole('group', { name: 'Where each step starts', exact: true })).toBeVisible()
  await expect(page.locator('[data-currency-pile]')).toBeVisible()
  await expect(page.locator('[data-currency-cat="orbs"]')).toBeVisible()
  // Strictness by level name (Guy's H1): one level up, the min price a slot
  // goes to Strict's 0.42c; the louder steps stay at their prices (Guy's F1).
  await page.getByRole('slider', { name: 'Strictness' }).fill('3')
  await expect(page.locator('[data-currency-strict-level]')).toHaveText('Strict')
  await expect(page.locator('[data-currency-strict-level]')).toHaveAttribute('title', /^Loot shows from 0\.42c a slot(; Gear line [+-]?\d+)?$/)
  // The steps sit on one price ruler; a handle's value is the price after Strictness.
  await expect(page.getByRole('spinbutton', { name: 'Normal from this many chaos', exact: true })).toHaveValue('1')
  await expect(page.locator('[data-currency-cat="orbs"] [data-loot-section-mode]').getByRole('button')).toHaveAccessibleName('Orbs: By price estimate')
  await page.waitForTimeout(500)
  await overlay.snap('currency weights tab')

  // A step's name opens its popover (Guy's pick A, 2026-11-30): it floats
  // under the step, nothing below moves; ✕, Esc or a click outside close it.
  const bigBtn = page.getByRole('button', { name: 'Big look and sound', exact: true })
  const below = page.locator('[data-currency-cat="orbs"]')
  const y0 = (await below.boundingBox())!.y
  await bigBtn.click()
  const stepPop = page.locator('[data-currency-step-editor]')
  await expect(stepPop).toBeVisible()
  await expect(bigBtn).toHaveAttribute('aria-expanded', 'true')
  expect((await below.boundingBox())!.y).toBe(y0)
  // The From box is the ruler handle's price.
  await expect(stepPop.locator('[data-step-from]')).toHaveValue(await page.getByRole('spinbutton', { name: 'Big from this many chaos', exact: true }).inputValue())
  await overlay.snap('currency step popover')
  // A change (Big's size) marks it Custom; ✕ closes, the change stays.
  await stepPop.locator('[data-step-size]').fill('40')
  await expect(stepPop.locator('[data-step-custom]')).toBeVisible()
  await stepPop.locator('[data-step-close]').click()
  await expect(stepPop).toHaveCount(0)
  await bigBtn.click()
  await expect(stepPop.locator('[data-step-custom]')).toBeVisible()
  // Map icon opens its own small menu; its switch turns the part off.
  await stepPop.locator('[data-step-icon]').click()
  await expect(stepPop.locator('[data-step-icon-menu]')).toBeVisible()
  await stepPop.locator('[data-step-icon-on]').click()
  await expect(stepPop.locator('[data-step-icon-on]')).toHaveAttribute('aria-checked', 'false')
  // Back to built-in clears both; Esc closes the menu, then the popover.
  await stepPop.locator('[data-step-back]').click()
  await expect(stepPop.locator('[data-step-custom]')).toHaveCount(0)
  await expect(stepPop.locator('[data-step-icon-on]')).toHaveAttribute('aria-checked', 'true')
  await page.keyboard.press('Escape')
  await expect(stepPop.locator('[data-step-icon-menu]')).toHaveCount(0)
  await page.keyboard.press('Escape')
  await expect(stepPop).toHaveCount(0)
  await expect(page.locator('[data-currency-all-steps]')).toBeVisible()
  // The popover's On switch is the ruler eye: kept in sync.
  await bigBtn.click()
  await stepPop.locator('[data-step-pop-on]').click()
  await expect(page.locator('[data-currency-step-dot="4"]')).toHaveAttribute('aria-checked', 'false')
  await page.locator('[data-currency-step-dot="4"]').click()
  await expect(stepPop.locator('[data-step-pop-on]')).toHaveAttribute('aria-checked', 'true')
  // A click outside closes it.
  await page.getByPlaceholder('Find any item, or paste one').click()
  await expect(stepPop).toHaveCount(0)
  // A category's colour and icon sit behind its palette icon (Guy's H4); a set one stays lit.
  const oilsHead = page.locator('[data-currency-cat="oils"] [aria-expanded]').first()
  await page.locator('[data-currency-cat="oils"] [data-currency-cat-look-open]').click()
  await expect(oilsHead).toHaveAttribute('aria-expanded', 'true')
  await page.getByRole('combobox', { name: 'Oils map icon shape' }).selectOption('Star')
  await expect(page.getByRole('button', { name: 'Reset Oils colours', exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Reset Oils colours', exact: true }).click()
  await oilsHead.click({ position: { x: 12, y: 10 } })

  // A category folds open; an item opens its editor under it.
  await page.locator('[data-currency-cat="orbs"] [aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  // Guy's H1: the ruler is All loot's, its dots turn a step off everywhere;
  // Strictness shows its level's name; what it does is its hover text.
  await expect(page.locator('[data-currency-all-steps]')).toContainText('All loot')
  await expect(page.locator('[data-currency-step-dot="1"]').first()).toHaveAttribute('aria-checked', 'true')
  // Customize (Guy's H4 + I3): the section's own step bar and price bias, behind one icon.
  // A step's dot there turns it off in Orbs only; the icon stays lit while it's custom.
  const orbCustom = page.locator('[data-currency-cat="orbs"] [data-currency-cat-customize]')
  await expect(orbCustom).toHaveAttribute('title', 'Customize')
  await orbCustom.click()
  const orbPanel = page.locator('[data-currency-cat="orbs"] [data-currency-cat-customize-panel]')
  await orbPanel.getByRole('switch', { name: 'Orbs: Show Normal' }).click()
  await expect(page.locator('[data-currency-step="2"]').locator('..')).not.toHaveClass(/off/)
  await expect(orbCustom).toHaveAttribute('data-custom', '')
  await orbPanel.getByRole('button', { name: "Orbs back to All loot's" }).click()
  await expect(orbCustom).not.toHaveAttribute('data-custom', '')
  // Typing a price there gives Orbs custom step prices; undo follows All loot again.
  const orbNormal = orbPanel.getByRole('spinbutton', { name: 'Orbs: Normal from this many chaos' })
  await orbNormal.fill('9')
  await orbNormal.press('Enter')
  await expect(orbCustom).toHaveAttribute('data-custom', '')
  await expect(orbPanel.locator('[data-cat-custom-state]')).toContainText('Custom step prices')
  await orbPanel.getByRole('button', { name: "Orbs back to All loot's" }).click()
  await expect(orbCustom).not.toHaveAttribute('data-custom', '')
  await orbCustom.click()
  await expect(orbPanel).toHaveCount(0)
  // The page's own bar (Guy 2026-11-28): follows All loot until it gets its own ruler.
  const pageBar = page.locator('[data-currency-page-ruler]')
  await expect(pageBar.locator('[data-currency-page-own]')).toHaveAttribute('data-currency-page-own', 'all')
  await expect(pageBar.locator('[data-currency-ruler]')).toBeVisible()
  // Typing a price here gives Currency its own ruler, over All loot; undo goes back.
  const pageNormal = pageBar.getByRole('spinbutton', { name: 'Currency: Normal from this many chaos' })
  await pageNormal.fill('9')
  await pageNormal.press('Enter')
  await expect(pageBar.locator('[data-currency-page-own]')).toHaveAttribute('data-currency-page-own', 'custom')
  await overlay.snap('loot tab, currency bar under All loot')
  await pageBar.locator('[data-currency-page-undo]').click()
  await expect(pageBar.locator('[data-currency-page-own]')).toHaveAttribute('data-currency-page-own', 'all')
  const alch = page.locator('[data-currency-item="Orb of Alchemy"]')
  await expect(alch).toBeVisible()
  // Guy's A, Y, D1, L1 (2026-11-30): icon headers over the rows, bar pieces in
  // the step's look with its letter, a line where one stops reaching a step,
  // and the Look sample is an item on Normal now.
  const orbs = page.locator('[data-currency-cat="orbs"]')
  await expect(orbs.locator('[data-loot-row-head]')).toBeVisible()
  await expect(orbs.locator('[data-loot-row-head] [aria-label="Price"]')).toBeVisible()
  await expect(orbs.locator('[data-loot-step-cut]').first()).toBeVisible()
  const lit = orbs.locator('[data-loot-stack-bar] i:not(:empty)').first()
  await expect(lit).toHaveText(/^[SNDBT]$/)
  // The Look sample sits behind the palette icon (Guy's H4).
  await orbs.locator('[data-currency-cat-look-open]').click()
  const sampleTip = await orbs.locator('[data-currency-cat-sample-tip]').getAttribute('title')
  const sampleName = sampleTip?.match(/looks: (.+) is on Normal now$/)?.[1]
  if (sampleName) await expect(orbs.locator('[data-currency-cat-sample]')).toContainText(sampleName)
  await orbs.locator('[data-currency-cat-look-open]').click()
  await overlay.snap('loot tab, orbs rows with headers and step lines')
  // Every row has a state spot (Guy's pick, WOKEPOET-1093): a click hides
  // this one; the cycle comes back to the section's price.
  const alchOn = alch.locator('[data-loot-row-state]')
  await expect(alchOn).toHaveAttribute('data-loot-row-state', 'price')
  await alchOn.click()
  await expect(alch).toContainText('Hidden, set by you')
  await alchOn.click()
  if (await alchOn.getAttribute('data-loot-row-state') === 'always') await alchOn.click()
  await expect(alchOn).toHaveAttribute('data-loot-row-state', 'price')
  await alch.click()
  const editor = page.locator('[data-currency-editor]')
  await expect(editor).toBeVisible()
  // Guy's L1: the row opens the Alt+F card's body, its ruler with a bright
  // full-stack needle, the flags and Show it.
  await expect(editor.locator('[data-currency-card-ruler]')).toBeVisible()
  await expect(editor.locator('[data-ruler-needle="main"]')).toHaveCount(1)
  await editor.locator('[data-currency-card-mode] button').click()
  await overlay.snap('currency item editor, step menu')
  await page.getByRole('menuitemradio', { name: /^Always show · Tink/ }).click()
  await expect(page.locator('[data-currency-cat="orbs"]')).toContainText('1 custom')
  await editor.locator('[data-currency-card-look]').click()
  await editor.locator('[data-look-box] [data-look-box-size]').fill('40')
  await overlay.snap('currency item editor, own look')
  await editor.getByRole('button', { name: 'Let the price decide again' }).click()
  await expect(page.locator('[data-currency-cat="orbs"]')).not.toContainText('custom')

  // Essences sit in tiers; a whole tier switches off in one pick.
  await page.locator('[data-currency-cat="essences"] [aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  const deaf = page.locator('[data-currency-sub="Deafening"]')
  await expect(deaf).toBeVisible()
  await deaf.getByRole('button').first().click()
  // Show it for the whole tier (Guy's M2): the same chip as the section's.
  await deaf.locator('[data-loot-whole-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^Always hide/ }).click()
  await expect(page.locator('[data-currency-cat="essences"]')).toContainText('custom')
  await overlay.snap('currency essences by tier, Deafening off')
  await deaf.locator('[data-loot-whole-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^By price estimate/ }).click()
  await expect(page.locator('[data-currency-cat="essences"]').first()).not.toContainText('custom')

  // Every section has one chip: Always hide / By price estimate / Always show.
  const oils = page.locator('[data-currency-cat="oils"]')
  const oilChip = oils.locator('[data-loot-section-mode]').getByRole('button')
  await oilChip.click()
  await page.getByRole('menuitemradio', { name: /^Always hide/ }).click()
  await expect(oils).toContainText(/(^|\D)0 of \d+/)
  await overlay.snap('loot tab, oils section chip menu')
  await oilChip.click()
  await page.getByRole('menuitemradio', { name: /^By price/ }).click()
  await expect(oils).not.toContainText(/(^|\D)0 of \d+/)
  await expect(oilChip).toHaveAccessibleName('Oils: By price estimate')
  // A penalty, in Customize (Guy's H4): oils count under their price, and the icon says so.
  const oilCustom = oils.locator('[data-currency-cat-customize]')
  await oilCustom.click()
  await oils.locator('[data-cat-bias] [data-bias-range]').fill('80')
  await expect(oilCustom).toHaveAttribute('title', /price bias 80%/)
  await oils.getByRole('button', { name: 'Oils price bias back to none' }).click()
  await expect(oilCustom).toHaveAttribute('title', 'Customize')
  await oilCustom.click()
  // Faint: piles under the line show small and see-through, while it's on.
  await page.getByRole('button', { name: 'Faint settings', exact: true }).click()
  await page.locator('[data-loot-faint]').click()
  await expect(page.locator('[data-loot-faint]')).toHaveAttribute('aria-checked', 'true')
  await expect(page.locator('[data-loot-faint-until] select')).toBeEnabled()
  await overlay.snap('loot tab, faint on')
  await page.locator('[data-currency-step-editor] [data-step-close]').click()

  // Search opens the categories that match.
  await page.getByPlaceholder('Find any item, or paste one').fill('alc')
  await expect(page.locator('[data-currency-item="Orb of Alchemy"]')).toBeVisible()
  await page.getByPlaceholder('Find any item, or paste one').fill('')

  // A label on the ground opens its item.
  const drop = page.locator('[data-currency-pile] [role="button"]').first()
  const label = await drop.getAttribute('aria-label')
  await drop.click()
  await expect(editor).toBeVisible()
  expect(label).toBeTruthy()
})


// The Always on page (Guy's A1, 2026-11-29): what Strictness and prices don't
// decide, in one list, with Reset on what you set.
test('Always on: lists Always sections and rows you set, and Reset takes one back', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true, items: { 'Divine Orb': { step: 5 }, 'Portal Scroll': { step: 0 } }, catMode: { tattoos: 'off' } } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="always"]').click()
  const always = page.locator('[data-always-on]')
  await expect(always).toBeVisible()
  // Tidy-up C: by page, the reason on hover, the count on the tab.
  await expect(always.locator('[data-always-group="uniques"] [data-always-row="sec:uniqboss"] [role="img"]').first()).toHaveAttribute('title', /by default/)
  await expect(always.locator('[data-always-row="step:Divine Orb"]')).toContainText('Tink')
  await expect(always.locator('[data-always-tab="shown"]')).toContainText('yours')
  await always.locator('[data-always-mine]').click()
  await expect(always.locator('[data-always-row="sec:uniqboss"]')).toHaveCount(0)
  await expect(always.locator('[data-always-row="step:Divine Orb"]')).toBeVisible()
  await always.locator('[data-always-mine]').click()
  // A row opens its page; the mouse's back button (and Back) bring Always on back (Guy 2026-11-30).
  await always.locator('[data-always-row="sec:uniqboss"] [data-always-name]').click()
  await expect(page.locator('[data-loot-class="uniques"]')).toHaveAttribute('aria-pressed', 'true')
  await page.locator('[data-loot-back]').dispatchEvent('mouseup', { button: 3, bubbles: true })
  await expect(page.locator('[data-loot-class="always"]')).toHaveAttribute('aria-pressed', 'true')
  await always.locator('[data-always-row="sec:uniqboss"] [data-always-name]').click()
  await page.locator('[data-loot-back]').click()
  await expect(always).toBeVisible()
  // 2C (Guy 2026-11-30): a row's step from its chip, a section's mode on right-click.
  await always.locator('[data-always-row="step:Divine Orb"] [data-always-step] button').first().click()
  await page.locator('[data-state-chip-menu]').getByRole('menuitemradio', { name: /^Big/ }).click()
  await page.keyboard.press('Escape')
  await expect(always.locator('[data-always-row="step:Divine Orb"]')).toContainText('Big')
  // 1A: a section unfolds its own rows right here.
  await always.locator('[data-always-row="sec:uniqboss"] [data-always-unfold]').click()
  await expect(always.locator('[data-always-unfolded="uniqboss"] [data-currency-item]').first()).toBeVisible()
  await always.locator('[data-always-row="sec:uniqboss"] [data-always-unfold]').click()
  await expect(always.locator('[data-always-unfolded="uniqboss"]')).toHaveCount(0)
  await always.locator('[data-always-row="sec:uniqboss"]').click({ button: 'right' })
  await page.getByRole('menuitemcheckbox', { name: /By price/ }).click()
  await expect(always.locator('[data-always-row="sec:uniqboss"]')).toHaveCount(0)
  await overlay.snap('always on page')
  await always.locator('[data-always-tab="hidden"]').click()
  await expect(always.locator('[data-always-row="sec:tattoos"]')).toBeVisible()
  await expect(always.locator('[data-always-row="hid:Portal Scroll"]')).toBeVisible()
  await always.locator('[data-always-row="hid:Portal Scroll"]').getByRole('button', { name: 'Reset' }).click()
  await expect(always.locator('[data-always-row="hid:Portal Scroll"]')).toHaveCount(0)
})


// NeverSink retired (Guy's full cut, 2026-11-28): with no filter file at all,
// our own filter loads, strictness works on it, and a save writes our file.
test('our own filter: no file needed, strictness on the Loot tab, saved as our file', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await expect(page.getByText('Loot filter (woke).filter').first()).toBeVisible()
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-loot-strictness]')).toBeVisible()
  await expect(page.locator('[data-loot-strict-maps]')).toBeVisible()
  await expect(page.getByRole('tab', { name: /^NeverSink/ })).toHaveCount(0)
  // Our own filter's window: Loot, Gear, Style, Prices (Review price moves),
  // Preview, Legend and History, no file tabs.
  await expect(page.getByRole('tab')).toHaveText([/^Loot/, /^Gear/, /^Style/, /^Prices/, /^Preview/, /^Legend/, /^History/])
  // Review price moves: off by default; on, the list of moves to answer.
  await page.getByRole('tab', { name: /^Prices/ }).click()
  await expect(page.locator('[data-price-review]')).toContainText('moves by itself')
  await page.locator('[data-price-review-mode="all"]').click()
  await expect(page.locator('[data-price-review]')).toContainText('No price moves are waiting')
  await overlay.snap('prices tab, review price moves')
  await page.locator('[data-price-review-mode="off"]').click()
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-loot-class="own"]')).toBeVisible()
  await overlay.snap('our own filter window')
  // All loot opens as its full ruler and folds when its name is pressed; the
  // page's ground sits in a side panel beside it (Guy's S1).
  await expect(page.locator('[data-loot-all-open]')).toHaveAttribute('aria-expanded', 'true')
  const ruler = await page.locator('[data-currency-page-ruler]').boundingBox()
  const ground = await page.locator('[data-loot-page-preview]').boundingBox()
  expect(ground!.x).toBeGreaterThan(ruler!.x + ruler!.width - 1)
  await page.locator('[data-loot-all-open]').click()
  await expect(page.getByRole('group', { name: 'Where each step starts', exact: true })).toHaveCount(0)
  await page.locator('[data-loot-all-open]').click()
  // The ground is its own panel and folds to a strip (Guy's S1).
  await page.locator('[data-loot-ground-fold]').click()
  await expect(page.locator('[data-currency-pile]')).toHaveCount(0)
  await page.locator('[data-loot-ground-open]').click()
  await expect(page.locator('[data-currency-pile]')).toBeVisible()
  await page.getByRole('tab', { name: /^Style/ }).click()
  await expect(page.locator('[data-loot-look]')).toBeVisible()
  await overlay.snap('style tab')
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="own"]').click()
  await expect(page.locator('[data-own-rules]')).toBeVisible()
  await page.getByRole('button', { name: /^Save/ }).click()
  await expect.poll(() => fs.existsSync(path.join(folder, 'Loot filter (woke).filter')), { timeout: 20_000 }).toBe(true)
  const text = fs.readFileSync(path.join(folder, 'Loot filter (woke).filter'), 'utf8')
  expect(text).toContain("woke-poe-trade's own loot filter")
  expect(text).toContain('$type->woke->rest')
  // Discard (Guy's F1): a change after the save is listed on hover, Undo
  // names it, and Discard puts the last save back at once. (Save + reload
  // hides the window, so open it again.)
  await openEditor(overlay, fakeApp)
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="currency"]').click()
  const prices = page.getByRole('switch', { name: /^Prices decide endgame currency/ })
  await expect(prices).toBeChecked()
  await prices.click()
  await expect(prices).not.toBeChecked()
  await expect(page.locator('[data-filter-discard]')).toBeVisible()
  await expect(page.locator('[data-filter-unsaved-count]')).toContainText('1 change', { timeout: 10_000 })
  await expect(page.locator('[data-filter-undo]')).toBeVisible()
  await page.locator('[data-filter-unsaved-count]').hover()
  await expect(page.locator('[data-filter-unsaved-list]')).toContainText('Since your last save')
  await overlay.snap('discard footer')
  await page.locator('[data-filter-discard]').click()
  await expect(prices).toBeChecked()
  await expect(page.locator('[data-filter-discard]')).toHaveCount(0)
  // Strictness (Guy 2026-11-30): the slider shows the new level but saves
  // nothing and keeps the window open, until Save + reload or Discard.
  const file = path.join(folder, 'Loot filter (woke).filter')
  const saved = fs.readFileSync(file, 'utf8')
  const slider = page.getByRole('slider', { name: 'Strictness' })
  const was = await slider.inputValue()
  const shown = await page.locator('[data-currency-strict-level]').textContent()
  await slider.fill(was === '5' ? '4' : '5')
  await expect(page.locator('[data-filter-unsaved-count]')).toContainText('1 change', { timeout: 10_000 })
  await page.locator('[data-filter-unsaved-count]').hover()
  await expect(page.locator('[data-filter-unsaved-list]')).toContainText(`Strictness: ${shown}`)
  await expect(page.locator('[data-currency-strict-level]')).not.toHaveText(shown!)
  await page.waitForTimeout(500)
  expect(fs.readFileSync(file, 'utf8')).toBe(saved)
  await expect(slider).toBeVisible()
  await page.locator('[data-filter-discard]').click()
  await expect(page.locator('[data-currency-strict-level]')).toHaveText(shown!)
  await expect(slider).toHaveValue(was)
  await expect(page.locator('[data-filter-discard]')).toHaveCount(0)
})


// Our own filter has no Rules page (WOKEPOET-763, Guy's pick A): a Preview
// label and a search pick open the item's own Loot row, as Alt+F's Go to rule
// does, never the old tier editor.
test('our own filter: a Preview label or a search pick opens its Loot row, not the old tier editor', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const oldEditor = page.getByPlaceholder('Filter groups')
  const box = page.getByPlaceholder('Find any item, or paste one')
  await page.getByRole('tab', { name: /^Preview/ }).click()
  await box.fill('divine orb')
  await expect(page.getByRole('listbox').getByRole('option').first()).toContainText(/currency/i)
  await box.press('Enter')
  const picked = page.locator('[class*="_picked_"]').filter({ hasText: 'Divine Orb' })
  await expect(picked).toBeVisible()
  await picked.dispatchEvent('click')
  await expect(page.getByRole('tab', { name: /^Loot/ })).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('[data-currency-item="Divine Orb"]')).toBeVisible()
  await expect(oldEditor).toHaveCount(0)
  await expect(page.locator('[data-back-link]')).toHaveText('Preview')

  // The search box off Preview opens the row too.
  await page.getByRole('tab', { name: /^Style/ }).click()
  await box.fill('chaos orb')
  await box.press('Enter')
  await expect(page.getByRole('tab', { name: /^Loot/ })).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('[data-currency-item="Chaos Orb"]')).toBeVisible()
  await expect(oldEditor).toHaveCount(0)
})


// WOKEPOET-777, then Guy's P1: a normal map has a Loot row per tier
// (Loot › Maps › Normal maps), so Alt+F on a rare T16 opens its tier's row on
// the Loot card, never the old card with tier keys 1-5. It follows the Maps
// slider until its row is set by hand.
test('our own filter: Alt + F on a normal T16 map opens its tier row on the Loot card', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/map-rare-t16.txt', 'Alt + F')
  const card = page.locator('[data-currency-card="Map (Tier 16)"]')
  await expect(card).toBeVisible()
  await expect(card.locator('[data-currency-card-now]')).toContainText('Shows')
  await expect(page.getByRole('toolbar', { name: 'Quick fixes' })).toHaveCount(0)
  await overlay.snap('alt f, normal t16 map row')
  // Always hide, just this tier.
  await card.locator('[data-currency-card-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^Always hide/ }).click()
  await expect(card.locator('[data-currency-card-now]')).toContainText('Hidden')
  await card.locator('[data-currency-card-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^By price estimate/ }).click()
  await expect(card.locator('[data-currency-card-now]')).toContainText('Shows')
  // The tier slider on the card (Guy 2026-11-30): a click or Left / Right
  // moves "Show normal maps from", an editor change like any other.
  const slider = card.locator('[data-map-tier-slider]')
  await expect(slider).toBeVisible()
  await slider.locator('[data-map-tier="10"]').click()
  await expect(slider.locator('[data-map-tier-from]')).toHaveText('tier 10')
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved')
  await slider.getByRole('slider').press('ArrowRight')
  await expect(slider.locator('[data-map-tier-from]')).toHaveText('tier 11')
  await overlay.snap('alt f, map tier slider')
  // Normal maps' Show it: By price estimate greys the slider.
  await card.locator('[data-currency-card-map-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^By price estimate/ }).click()
  await expect(slider.getByRole('slider')).toHaveAttribute('aria-disabled', 'true')
  await card.locator('[data-currency-card-map-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^From tier/ }).click()
  await expect(slider.getByRole('slider')).toHaveAttribute('aria-disabled', 'false')
  // Go to rule opens the row in Loot › Maps › Normal maps.
  await page.getByRole('button', { name: 'Go to rule ›' }).click()
  await expect(page.locator('[data-loot-class="maps"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-currency-cat="mapnormal"]')).toBeVisible()
  await expect(page.locator('[data-loot-map-normal-mode]')).toContainText('From tier')
  await expect(page.locator('[data-currency-item="Map (Tier 16)"]')).toBeInViewport()
  await overlay.snap('loot maps, normal map rows')
  // An Originator T16 still gets its own row.
  fakeApp.focusGame(true)
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 10_000 }).toContain('Alt+F')
  await overlay.copyItem('items/map-originator-t16.txt', 'Alt + F')
  await expect(page.locator('[data-currency-card]')).toBeVisible()
  await expect(page.locator('[data-currency-card="Map (Tier 16)"]')).toHaveCount(0)
})


test('tutorial: the first window shows a six-card tour, ? explains each part with Show me, and the first Alt + F has three cards', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({ tips: true, widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  // A: the tour, from All loot to Preview.
  const tour = page.locator('[data-filter-tour]')
  await expect(tour).toHaveAttribute('data-step', 'all')
  await expect(tour).toContainText('1 of 6')
  await expect(tour).toContainText('One set of step prices for everything')
  await expect(page.locator('[data-tour-ring]')).toBeVisible()
  await overlay.snap('tour card, All loot')
  for (const id of ['section', 'steps', 'mode', 'gear', 'preview']) {
    await tour.locator('[data-tour-next]').click()
    await expect(tour).toHaveAttribute('data-step', id)
  }
  await expect(tour).toContainText('6 of 6')
  await expect(tour.locator('[data-tour-next]')).toHaveCount(0)
  await tour.locator('[data-tour-done]').click()
  await expect(tour).toHaveCount(0)

  // C: the ? is lit until first opened; its page has a tile per part.
  const q = page.locator('[data-filter-help-btn]')
  await expect(q).toHaveAttribute('data-lit', '')
  await q.click()
  const help = page.locator('[data-filter-help]')
  await expect(help.locator('[data-help-tile]')).toHaveCount(7)
  await expect(q).not.toHaveAttribute('data-lit', '')
  await expect(help.locator('[data-help-tile="altf"]')).toContainText('Ctrl')
  await overlay.snap('how the filter works')
  // Show me closes the page and flashes the part.
  await help.locator('[data-help-tile="mode"] [data-help-show]').click()
  await expect(help).toHaveCount(0)
  await expect(page.locator('[data-loot-section-mode]').first()).toHaveAttribute('data-goto-flashed', '')
  // Esc closes it, and Replay tour plays the tour again.
  await q.click()
  await expect(help).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(help).toHaveCount(0)
  await q.click()
  await help.locator('[data-filter-help-replay]').click()
  await expect(tour).toHaveAttribute('data-step', 'all')
  await tour.getByRole('button', { name: 'End the tour' }).click()
  await expect(tour).toHaveCount(0)

  // F1: the first Alt + F gets the rule path, the needle and Ctrl + Z.
  fakeApp.focusGame(true)
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  await expect(page.locator('[data-currency-card]')).toBeVisible()
  const altf = page.locator('[data-altf-tour]')
  await expect(altf).toHaveAttribute('data-step', 'path')
  await expect(altf).toContainText('1 of 3')
  await overlay.snap('alt f card, rule path')
  await altf.locator('[data-tour-next]').click()
  await expect(altf).toHaveAttribute('data-step', 'needle')
  await altf.locator('[data-tour-next]').click()
  await expect(altf).toHaveAttribute('data-step', 'undo')
  await expect(altf).toContainText('undoes the last change')
  await altf.locator('[data-tour-done]').click()
  await expect(altf).toHaveCount(0)
  // Once only.
  fakeApp.focusGame(true)
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  await expect(page.locator('[data-currency-card]')).toBeVisible()
  await page.waitForTimeout(800)
  await expect(altf).toHaveCount(0)
})
