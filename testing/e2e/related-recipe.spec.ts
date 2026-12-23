// The price check's side window says what an item is made from, makes, drops
// from and which cards give it. Checking one Lost Unity ring shows all five
// rings, Lost Unity, and the parts' total. Nothing searches until a click.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FLAT = [0, 0, 0, 0, 0, 0, 0]

test('side window: a Lost Unity ring lists the recipe with prices', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-will-of-uul-netol.txt')
  const page = overlay.page
  const side = page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Lost Unity recipe')).toBeVisible()
  for (const ring of ['The Will of Xoph', 'The Will of Tul', 'The Will of Esh', 'The Sundered Will']) {
    await expect(side.locator('button[data-item-row]', { hasText: ring })).toBeVisible()
  }
  // The ring being checked is its own row, not a click.
  await expect(side.locator('div[data-item-row]', { hasText: 'The Will of Uul-Netol' })).toBeVisible()
  await expect(side.getByText('Makes', { exact: true })).toBeVisible()
  // 40 + 35 + 30 + 25; The Sundered Will has no poe.ninja price in the fixture,
  // and Lost Unity is 900c at 180c a divine.
  await expect(side.getByText(/Parts\s*130 c/)).toBeVisible()
  await expect(side.getByText('1 unpriced')).toBeVisible()
  await expect(side.getByText(/Makes\s*5 div/)).toBeVisible()
  // Where the rings drop, from the item data's drop groups.
  await expect(side.getByText('Drops from')).toBeVisible()
  await expect(side.locator('button[data-item-row]', { hasText: 'Hivebrain Gland' })).toBeVisible()

  const result = side.locator('button[data-item-row]', { hasText: 'Lost Unity' })
  await result.click()
  const panel = overlay.widget('price-check')
  await expect(panel.getByText('Lost Unity').first()).toBeVisible()
  // Lost Unity's own check lists the same recipe, with Lost Unity as itself.
  await expect(side.locator('div[data-item-row]', { hasText: 'Lost Unity' })).toBeVisible()
})

test('side window: a Breach unique lists its Flesh of Xesht upgrade', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-skin-of-the-lords.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Upgrade to Skin of the Lords')).toBeVisible()
  await expect(side.locator('button[data-item-row]', { hasText: 'Skin of the Loyal' })).toBeVisible()
  await expect(side.locator('button[data-item-row]', { hasText: 'Flesh of Xesht' })).toBeVisible()
  // The Chayula group is a recipe now, not "Drops in".
  await expect(side.getByText(/^Drops in /)).toHaveCount(0)
})

test('side window: Headhunter lists the cards that give it, priced as a stack', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-headhunter.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Related cards')).toBeVisible()
  // 8 × 900c at 180c a divine.
  const doctor = side.locator('button[data-item-row]', { hasText: 'The Doctor' })
  // The Doctor, The Nurse, The Patient group isn't listed again under Drops from.
  await expect(doctor).toHaveCount(1)
  await expect(doctor).toContainText('8 ×')
  await expect(doctor).toContainText('40')
  await expect(side.locator('button[data-item-row]', { hasText: 'The Fiend' })).toContainText('corrupted')
})

test('side window: a Timeless jewel lists its conquerors\' keystones and the emblems', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-brutal-restraint-330.txt')
  const page = overlay.page
  const side = page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  const keys = side.locator('[data-keystone-row]')
  await expect(keys).toHaveText([/The Traitor\s*Balbala/, /Dance with Death\s*Asenath/, /Second Sight\s*Nasima/])
  // The splinter "recipe" isn't in the game (Guy): the emblems are listed instead.
  await expect(side.getByText('Brutal Restraint recipe')).toHaveCount(0)
  await expect(side.getByText('Drops in Timeless Conflict')).toBeVisible()
  for (const who of ['Karui', 'Maraketh', 'Eternal', 'Templar', 'Vaal']) {
    await expect(side.locator('[data-item-row]', { hasText: `Timeless ${who} Emblem` })).toBeVisible()
  }
  await expect(side.locator('[data-item-row]', { hasText: 'Timeless Maraketh Emblem' })).toContainText('its own')

  // A keystone's hover is the keystone, as the tree shows it.
  await keys.nth(2).hover()
  await expect(page.getByRole('tooltip')).toContainText('You are Blind')
  await overlay.snap('timeless-keystones')

  // A click: that conqueror's line alone, no number.
  await keys.nth(2).click()
  const panel = overlay.widget('price-check')
  const row = panel.locator('.w-pc-modtext, .search-text', { hasText: 'Nasima' }).first()
  await expect(row).toBeVisible()
  const nasima = panel.locator('input.w-roll-input').nth(4)
  await expect(nasima).toHaveValue('')
})

test('number boxes: the × keeps the line and empties both', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-brutal-restraint-330.txt')
  const panel = overlay.widget('price-check')
  const clear = panel.locator('[data-clear-nums]').first()
  const box = panel.locator('input.w-roll-input').first()
  await expect(box).toHaveValue('7993', { timeout: 20_000 })
  await box.hover()
  await expect(clear).toBeVisible()
  await overlay.snap('clear-numbers')
  await clear.click()
  await expect(box).toHaveValue('')
  await expect(panel.locator('input.w-roll-input').nth(1)).toHaveValue('')
  await expect(panel.locator('[data-clear-nums]')).toHaveCount(2)
})

test('side window: the Abyss conquest jewels show the keystone each gives', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-baleful-dominion.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  // The Reclaimed Malevolence recipe already lists all five: each gets its keystone.
  await expect(side.getByText('Reclaimed Malevolence recipe')).toBeVisible()
  await expect(side.locator('div[data-item-row]', { hasText: 'Baleful Dominion' })).toContainText('Reconstructed Essence')
  await side.getByText('Reconstructed Essence').hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Life Recoup also recovers Mana')
  await overlay.snap('abyss-keystones')
  for (const [jewel, key] of [['Destructive Aspiration', 'The Loyal Few'], ['Extinguishing Grasp', 'Weighted Exchange'], ['Festering Vengeance', 'Overwhelming Hate'], ['Reclaimed Malevolence', 'Zorath']]) {
    await expect(side.locator('button[data-item-row]', { hasText: jewel })).toContainText(key)
  }
})

test('side window: Dawnbreaker drops from the invitation, a click, with the boss\'s other drops', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-dawnbreaker.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Drops from')).toBeVisible()
  // The invitation price checks like any other row.
  await expect(side.locator('button[data-item-row]', { hasText: 'Incandescent Invitation' })).toBeVisible()
  // What the boss also drops waits behind "N more" (Guy's pick S1).
  await expect(side.getByText('Also drops', { exact: true })).toHaveCount(0)
  await side.locator('[data-related-more]').first().click()
  await expect(side.getByText('Also drops', { exact: true })).toBeVisible()
  for (const other of ['Forbidden Flame', 'Dawnstrider']) {
    await expect(side.locator('button[data-item-row]', { hasText: other })).toBeVisible()
  }
  await expect(side.locator('[data-item-row]', { hasText: 'Dawnbreaker' })).toHaveCount(0)
})

test("instant card: a card's Full set line stands in for the Full stack group, and checks the reward", async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/card-the-doctor.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  const reward = card.getByTestId('instant-card-set-reward')
  await expect(reward).toHaveText('Headhunter', { timeout: 20_000 })
  await expect(card.getByTestId('instant-card-set-sum')).toContainText('+')
  // The same numbers aren't said twice beside it (Guy's pick B, 2026-11-29).
  await expect(card.getByText('Full stack')).toHaveCount(0)
  await reward.click()
  // The reward's own price check takes the card's place.
  await expect(overlay.page.getByTestId('instant-card-set')).toHaveCount(0, { timeout: 20_000 })
  await expect(overlay.page.locator('[data-testid=instant-ninja-card], #price-window').getByText('Headhunter').first()).toBeVisible()
})

test('instant card: the side list ends after its rows, or reaches the graph box when it nearly does', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/essence-deafening-misery.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  const side = card.locator('.w-pc-side')
  await expect(side.locator('[data-item-row]').first()).toBeVisible({ timeout: 20_000 })
  // Guy's pick C (2026-11-29): a short list gets no empty box under it. Folding
  // every group leaves only their headings: the list must shrink to them.
  const open = side.locator('[data-related-head][aria-expanded="true"]')
  const foldAll = async () => { for (let n = await open.count(); n > 0; n--) await open.first().click() }
  // The folded list is short beside the card, and ends after its headings: only
  // its own footer lines may sit under the last one, not an empty box.
  await expect.poll(async () => {
    // A group that loads late comes in open.
    await foldAll()
    return await card.evaluate((node) => {
      const main = node.querySelector('[data-main]')!.getBoundingClientRect()
      const lists = node.querySelector('[data-lists]')!.getBoundingClientRect()
      const last = Math.max(...[...node.querySelectorAll('[data-lists] [data-related-head]')].map(e => e.getBoundingClientRect().bottom))
      return { short: last - lists.top < main.height * 2 / 3, fits: lists.bottom - last < 40, open: node.querySelectorAll('.w-pc-side [data-related-head][aria-expanded="true"]').length }
    })
  }).toEqual({ short: true, fits: true, open: 0 })
})

test('side window: a card shows what its full stack gives, and the gain', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/card-the-doctor.txt')
  await expect(overlay.page.getByTestId('instant-ninja-card')).toBeVisible({ timeout: 20_000 })
  // The window, not the instant card, keeps the Full stack group.
  await overlay.page.keyboard.press('Space')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Full stack')).toBeVisible()
  // The card itself, as a stack: 8 × 900c = 40 div at 180c a divine.
  await expect(side.locator('div[data-item-row]', { hasText: 'The Doctor' }).first()).toContainText('8 ×')
  // What it gives: Headhunter at 9000c = 50 div, a click to price check it.
  await expect(side.locator('button[data-item-row]', { hasText: 'Headhunter' })).toContainText('50')
  await expect(side.getByText(/Stack\s*40 div/)).toBeVisible()
  await expect(side.getByText(/Makes\s*50 div/)).toBeVisible()
  await expect(side.getByText(/Gain\s*\+10 div/)).toBeVisible()
})

test('side window: a transfigured gem lists its base and the other kinds, priced', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  const gems = JSON.stringify({
    type: 'SkillGem',
    lines: [
      { name: 'Ice Nova', variant: '1', chaos: 1, graph: FLAT },
      { name: 'Ice Nova of Frostbolts', variant: '1', chaos: 30, graph: FLAT },
      { name: 'Ice Nova of Deep Freeze', variant: '1', chaos: 12, graph: FLAT }
    ]
  })
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${gems},{"type":"`)
  }))
  await overlay.boot()
  await overlay.copyItem('items/gem-transfigured.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Ice Nova, transfigured')).toBeVisible()
  // The checked gem is its own row; the base and the other kind are clicks.
  await expect(side.locator('div[data-item-row]', { hasText: 'Ice Nova of Frostbolts' })).toContainText('30')
  await expect(side.locator('button[data-item-row]', { hasText: 'Ice Nova of Deep Freeze' })).toContainText('12')
  await expect(side.locator('button[data-item-row]', { hasText: /^Ice Nova\s*1/ })).toBeVisible()
  await expect(side.getByText(/Priced as level 1\./)).toBeVisible()
})

test('side window: a normal base lists the uniques an Orb of Chance can make', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/normal-glorious-plate.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Uniques on Glorious Plate')).toBeVisible()
  await expect(side.locator('button[data-item-row]', { hasText: "Kaom's Heart" })).toContainText('15')
  // A Heist replica never drops at random, so no Orb of Chance makes it.
  await expect(side.getByText("Replica Kaom's Heart")).toHaveCount(0)
  await expect(side.getByText('An Orb of Chance can make one of these.')).toBeVisible()
})

test('side window: a Templar Vault reward lists its vault and the other rewards', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/currency-orb-of-intention.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText("Drops from Scholar's Vault")).toBeVisible()
  await expect(side.locator('div[data-item-row]', { hasText: 'Orb of Intention' })).toBeVisible()
  for (const other of ['Orb of Remembrance', 'Reflecting Mist', "Valdo's Puzzle Box"]) {
    await expect(side.locator('button[data-item-row]', { hasText: other })).toBeVisible()
  }
  await expect(side.getByText(/offers four rewards and you take one/)).toBeVisible()
  // The rewards that aren't one item are named, not counted.
  await expect(side.getByText(/It can also give valuable currency; regular currency\./)).toBeVisible()
})

test('side window: a Delve boss unique drops from its boss, with the boss\'s others', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-hale-negator.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  await expect(side.getByText('Drops from Kurgal, the Blackblooded')).toBeVisible()
  await expect(side.locator('div[data-item-row]', { hasText: 'Hale Negator' })).toBeVisible()
  for (const other of ['Command of the Pit', "Ahkeli's Valley", "Uzaza's Mountain"]) {
    await expect(side.locator('button[data-item-row]', { hasText: other })).toBeVisible()
  }
})

test('side window: a Foulborn unique lists its Foulborn kinds, priced, its own lit, and its Vestigial mod', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-carcass-jack-foulborn.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  const kinds = side.locator('[data-foul-kind]')
  await expect(kinds).toHaveCount(2)
  // Each kind: what it adds, what it loses, its price against a plain copy (20c).
  const aura = kinds.filter({ hasText: 'Non-Curse Auras' })
  await expect(aura).toContainText('(15-30)% increased Effect of Non-Curse Auras from your Skills on Enemies')
  await expect(aura).toContainText('(40-50)% increased Area Damage')
  // 360c at 180c a divine: 2 (divine icon), 18 times a plain copy's 20c.
  await expect(aura).toContainText(/Damage2×18$/)
  // The checked copy is the Intensify kind.
  const intensify = kinds.filter({ hasText: 'Intensify' })
  await expect(intensify).toHaveAttribute('data-own', 'true')
  await expect(aura).not.toHaveAttribute('data-own')
  // No captions: no kind name, no Chance it explainer, no footer hint.
  await expect(side).not.toContainText('Aura Effect')
  await expect(side).not.toContainText('Orb of Chance')
  await expect(side).not.toContainText('Click to price check')
  await expect(intensify).toContainText(/90×4\.5$/)
  await expect(side.locator('[data-vestigial-mod]')).toHaveText('25% increased Area of Effect')
  // A random drop: chance it on its base.
  await expect(side.getByText('Chance it')).toBeVisible()
  await expect(side.locator('[data-item-row]', { hasText: 'Varnished Coat' })).toBeVisible()
  // Hover: the Foulborn copy's tooltip.
  await intensify.hover()
  await expect(overlay.page.getByRole('tooltip').getByText('Foulborn Carcass Jack').first()).toBeVisible()
  // Click: the trade site's search for Foulborn copies with that kind's mod.
  await overlay.page.evaluate(() => {
    const w = window as unknown as { open: (url: string) => null, __opened?: string }
    w.open = (url: string) => { w.__opened = url; return null }
  })
  await aura.click()
  await expect.poll(() => overlay.page.evaluate(() => (window as unknown as { __opened?: string }).__opened ?? '')).toContain('trade')
  const url = decodeURIComponent(await overlay.page.evaluate(() => (window as unknown as { __opened?: string }).__opened ?? ''))
  expect(url).toContain('"foulborn_item":{"option":"true"}')
  expect(url).toContain('"id":"explicit.stat_1636209393"')
  expect(url).toContain('"name":"Carcass Jack"')
  // Folding Foulborn is remembered on the next unique checked.
  const head = side.locator('[data-related-head]', { hasText: 'Foulborn' })
  await head.click()
  await expect(kinds).toHaveCount(0)
  await overlay.copyItem('items/unique-impresence-fire.txt')
  await expect(side.locator('[data-unique-version]')).toHaveCount(2, { timeout: 20_000 })
  await overlay.copyItem('items/unique-carcass-jack-foulborn.txt')
  await expect(side.locator('[data-related-head]', { hasText: 'Foulborn' })).toHaveAttribute('aria-expanded', 'false', { timeout: 20_000 })
  await expect(kinds).toHaveCount(0)
  await side.locator('[data-related-head]', { hasText: 'Foulborn' }).click()
  await expect(kinds).toHaveCount(2)
})

test('side window: a unique with many Foulborn kinds shows the first 3, one line per mod, until "N more"', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-headhunter.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  const head = side.locator('[data-related-head]', { hasText: 'Foulborn' })
  await expect(head).toBeVisible()
  if (await head.getAttribute('aria-expanded') === 'false') await head.click()
  const kinds = side.locator('[data-foul-kind]')
  await expect(kinds).toHaveCount(3)
  const all = Number((await head.textContent())!.match(/Foulborn(\d+)/)![1])
  expect(all).toBeGreaterThan(4)
  // Folded: every mod line stays on one line (the full text is in the row's tooltip).
  const line = kinds.first().locator('span span').first()
  const box = (await line.boundingBox())!
  expect(box.height).toBeLessThan(22)
  const more = side.locator('[data-foul-more]')
  await expect(more).toHaveText(`${all - 3} more`)
  await overlay.snap('headhunter foulborn folded')
  await more.click()
  await expect(kinds).toHaveCount(all)
  await expect(more).toHaveCount(0)
})

test('side window: a unique with versions lists each, priced, its own lit; a click checks that version', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-impresence-fire.txt')
  const side = overlay.page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  const versions = side.locator('[data-unique-version]')
  // The 6L row is the links' price, not a version's.
  await expect(versions).toHaveCount(2)
  await expect(versions.nth(0)).toContainText('Chaos')
  await expect(versions.nth(0)).toContainText('Adds (17-22) to (23-34) Chaos Damage')
  await expect(versions.filter({ hasText: 'Fire' })).toContainText('this one')
  await versions.nth(0).click()
  // The Chaos version's own mods, not an unidentified copy.
  const panel = overlay.widget('price-check')
  await expect(panel.getByText(/Chaos Damage/).first()).toBeVisible()
  await expect(versions.filter({ hasText: 'Chaos' })).toContainText('this one')
})

