// Craft keeps still (Guy, 24 Dec, layout A and faded rows): whatever currency is
// held, the window, the item, the held currency's box, the search, the log, the
// essences, the rail and the two boxes on the right stay exactly where they are.
// What a currency does shows in those two boxes. Real items from each game.
import { fixtureText, test, expect, type Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }
type Win = ReturnType<Overlay['widget']>

async function open (overlay: Overlay, item: string, game: 'poe1' | 'poe2') {
  await overlay.boot(game === 'poe2' ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(item, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft-card]')).toBeVisible(SLOW)
  await expect(win.locator('[data-craft-action="vaal"]')).toBeVisible(SLOW)
  return win
}

// Where everything that must not move is, to the pixel.
const places = (win: Win) => win.evaluate((w) => {
  const at = (e: Element) => { const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height].map(Math.round).join(' ') }
  const out: Record<string, string> = {}
  for (const [name, sel] of Object.entries({
    window: '[data-craft]', card: '[data-craft-card]', slot: '[data-craft-slot]', log: '[data-craft-log]', essences: '[data-craft-essence-grid]',
    search: '[data-craft-slots]', implicits: '[data-craft-implicits]', boxes: '[data-craft-boxes]', runes: '[data-craft-socketed]'
  })) {
    const e = w.matches(sel) ? w : w.querySelector(sel)
    if (e) out[name] = at(e)
  }
  w.querySelectorAll('[data-craft-box]').forEach((e, i) => { out[`box ${i + 1}`] = at(e) })
  w.querySelectorAll('[data-craft-action], [data-craft-essences]').forEach((e) => { out[`rail ${e.getAttribute('data-craft-action') ?? 'essences'}`] = at(e) })
  return out
})

for (const [game, fixture, least, runes, size] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 5, false, null],
  ['poe1', 'items/rare-sword-ele-chaos.txt', 5, false, { width: 1280, height: 720 }],
  ['poe2', 'poe2/RareFlail.txt', 6, false, null],
  ['poe2', 'poe2/RareRingResLife.txt', 8, false, { width: 1280, height: 720 }],
  ['poe2', 'poe2/FracturedCraftedDagger.txt', 5, true, null]
] as const) {
  test(`Craft steady, ${game}, ${fixture.replace(/^.*\/|\.txt$/g, '')}: no currency, grade, omen or tab moves anything`, async ({ overlay }) => {
    test.setTimeout(120_000)
    if (size) await overlay.page.setViewportSize(size)
    const win = await open(overlay, fixture, game)
    // PoE 2's lists come a moment later: wait until nothing moves on its own.
    let still = await places(win)
    await expect.poll(async () => {
      const was = still
      still = await places(win)
      return JSON.stringify(still) === JSON.stringify(was)
    }, { ...SLOW, intervals: [600] }).toBe(true)
    // All of it was found, so nothing drops out of the check unseen.
    expect(Object.keys(still)).toEqual(expect.arrayContaining(['window', 'card', 'slot', 'log', 'essences', 'search', 'implicits', 'boxes', 'box 1', 'box 2', 'rail essences', ...runes ? ['runes'] : []]))
    const same = async (what: string) => {
      await overlay.page.waitForTimeout(80)
      expect.soft(await places(win), what).toEqual(still)
    }
    const orbs = await win.locator('[data-craft-action]').evaluateAll(els => els.map(e => e.getAttribute('data-craft-action')!))
    expect(orbs.length).toBeGreaterThanOrEqual(least)
    for (const orb of orbs) {
      await win.locator(`[data-craft-action="${orb}"]`).click()
      await expect(win.locator('[data-craft-picked]')).toHaveCount(1)
      await same(orb)
      for (const g of await win.locator('[data-craft-grade]').all()) { await g.click(); await same(`${orb}, ${await g.textContent()}`) }
      const omens = win.locator('[data-craft-omen]')
      for (let i = 0; i < await omens.count(); i++) { await omens.nth(i).click(); await same(`${orb}, omen ${i + 1}`) }
    }
    // An essence, the Rolls tab, and nothing held.
    const essence = win.locator('[data-craft-essence]:not([data-craft-essence-dim])').first()
    // Opened, the rune list keeps each group whole: it scrolls, nothing in it is squeezed.
    if (runes) {
      const list = win.locator('[data-craft-socketed]')
      await list.locator('[data-craft-fold]').first().click()
      const groups = list.locator('[data-craft-rune-group]')
      await expect(groups.first()).toBeVisible()
      expect(await groups.evaluateAll(els => els.filter(e => e.scrollHeight - e.clientHeight > 1).map(e => e.getAttribute('data-craft-rune-group')))).toEqual([])
      await list.locator('[data-craft-fold]').first().click()
    }
    if (await essence.count()) {
      const scroll = win.locator('[data-craft-left]')
      await essence.click()
      await scroll.evaluate((el) => { el.scrollTop = 0 })
      await same('an essence')
    }
    await win.locator('[data-tab="rolls"]').click()
    await same('Rolls')
    await win.locator('[data-tab="mods"]').click()
    await win.locator('[data-craft-tabs]').click({ button: 'right' })
    await expect(win.locator('[data-craft-slot-none]')).toBeVisible()
    await same('let go')
  })
}

for (const [game, fixture, mods] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'implicit'],
  ['poe2', 'poe2/FracturedCraftedDagger.txt', 'enchant']
] as const) {
  test(`Craft results, ${game}: a Vaal Orb's and a Divine Orb's results fill the two boxes on the right`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game)
    const [left, right] = [win.locator('[data-craft-box]').nth(0), win.locator('[data-craft-box]').nth(1)]
    await expect(left).toContainText('Prefixes')
    await expect(right).toContainText('Suffixes')
    await win.locator('[data-craft-action="vaal"]').click()
    await expect(left).toContainText('What it can do')
    await expect(left.locator(`[data-craft-vaal-outcome="${mods}"]`)).toBeVisible(SLOW)
    if (game === 'poe2') {
      // Each enchantment on its own row, the count and its chance in the heading, apart from the words.
      const n = await right.locator('[data-craft-enchant]').count()
      expect(n).toBeGreaterThan(5)
      await expect(right.locator('[data-craft-list-count]')).toHaveText(`${n} · each ${(100 / n).toFixed(1).replace(/\.0$/, '')}%`)
      // The search narrows them.
      await win.locator('[data-craft-mod-search]').fill('zzz')
      await expect(right.locator('[data-craft-enchant]')).toHaveCount(0)
      await win.locator('[data-craft-mod-search]').fill('')
    } else {
      await expect(right).toContainText('Corrupted implicits')
      // Every one the item can get, each with its chance (Guy, 24 Dec).
      await expect(right.locator('[data-craft-enchant-chance]').first()).toHaveText(/%$/, SLOW)
    }
    await expect(win.locator('[data-craft-left] [data-craft-corrupt]')).toHaveCount(0)
    await overlay.snap(`craft-steady-vaal-${game}`)
    // The mods stay a click away with the orb still held; picking it again brings its results back.
    await win.locator('[data-tab="mods"]').click()
    await expect(left).toContainText('Prefixes')
    await expect(win.locator('[data-craft-picked]')).toContainText('Vaal Orb')
    await win.locator('[data-craft-action="vaal"]').click()
    await expect(left).toContainText('What it can do')
    // Let go, the mods are back and their tab is lit.
    await win.locator('[data-craft-action="vaal"]').click()
    await expect(win.locator('[data-craft-slot-none]')).toBeVisible()
    await expect(left).toContainText('Prefixes')
    await expect(win.locator('[data-tab="mods"]')).toHaveAttribute('aria-selected', 'true')

    await win.locator('[data-craft-action="divine"]').click()
    await expect(left.locator('[data-craft-divine]')).toBeVisible()
    await expect(right.locator('[data-craft-roll]').first()).toBeVisible()
    await overlay.snap(`craft-steady-divine-${game}`)
    // Nothing is cut off: neither box scrolls sideways.
    for (const b of [left, right]) expect(await b.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(1)
    // A filter is the mods': it goes there.
    await win.locator('[data-craft-filter="on"]').click()
    await expect(left.locator('[data-craft-row="on"]').first()).toBeVisible()
  })
}

test('Craft faded rows, poe2: a bone and a Forgemark list every mod; a lord\'s omen and a Bloodvial only their own', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const rows = win.locator('[data-craft-key]')
  await expect(rows.first()).toBeVisible(SLOW)
  const keys = () => rows.evaluateAll(els => els.map(e => e.getAttribute('data-craft-key')))
  const before = await keys()
  await expect(win.locator('[data-craft-faded]')).toHaveCount(0)
  await win.locator('[data-craft-action="exalt"]').click()
  // The same rows in the same order, some faded.
  expect(await keys()).toEqual(before)
  await expect(win.locator('[data-craft-faded] > [data-craft-row="on"]').first()).toHaveCSS('opacity', '1')
  await expect(win.locator('[data-craft-faded]').first()).toHaveCSS('opacity', '0.32')
  await win.locator('[data-craft-action="bone"]').click()
  // Every mod is still there (Guy, 24 Dec), its own first; its three suffixes are full, so only the prefixes light.
  const own = win.locator('[data-craft-bones="prefix"]')
  await expect(own.locator('[data-craft-bone]').first()).toBeInViewport()
  expect(await keys()).toEqual(before)
  await expect(win.locator('[data-craft-side="prefix"] [data-craft-faded] > [data-craft-row="can"]')).toHaveCount(0)
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-faded]').first()).toBeVisible()
  const all = await own.locator('[data-craft-bone]').count()
  await overlay.snap('craft-steady-bone')
  // One lord's omen: only that lord's.
  await win.locator('[data-craft-omen="Omen of the Blackblooded"]').click()
  await expect(rows).toHaveCount(0)
  await expect(own.locator('[data-craft-bone]').first()).toContainText('Kurgal')
  const kurgal = await own.locator('[data-craft-bone]').allTextContents()
  expect(kurgal.every(t => t.includes('Kurgal'))).toBe(true)
  expect(kurgal.length).toBeLessThan(all)
  await expect(win.locator('[data-craft-side-none]')).toHaveText(/^\w+ Collarbone adds no suffixes here\.$/)
  await overlay.snap('craft-steady-bone-lord')
  await win.locator('[data-craft-omen="Omen of the Blackblooded"]').click()
  expect(await keys()).toEqual(before)
  // A Forgemark: every mod in its place, what the bench can make of it unfaded.
  await win.locator('[data-craft-action="forge-gold"]').click()
  expect(await keys()).toEqual(before)
  await expect(win.locator('[data-craft-faded] > [data-craft-row="can"]')).toHaveCount(0)
  await win.locator('[data-craft-action="blood-rithva"]').click()
  await expect(win.locator('[data-craft-blood]').first()).toBeVisible()
  await expect(win.locator('[data-craft-row="can"]')).toHaveCount(0)
  await win.locator('[data-craft-tabs]').click({ button: 'right' })
  await expect(win.locator('[data-craft-faded]')).toHaveCount(0)
})

// The held currency's box says the right thing: a vial its hint and no grade warning, and an
// essence the item can't take why, with what it would add. Its name isn't cut.
test('Craft held box, poe2: a Bloodvial, a Perfect orb and an essence the item can\'t take', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const text = win.locator('[data-craft-slot-text]')
  await win.locator('[data-craft-action="blood-rithva"]').click()
  await expect(text.locator('[data-craft-blood-hint]')).toContainText(/becomes one of [1-9]\d* Bloodforged suffixes/, SLOW)
  await expect(text.locator('[data-craft-grade-warn]')).toHaveCount(0)
  await win.locator('[data-craft-action="exalt"]').click()
  await win.locator('[data-craft-grade="exalt:perfect"]').click()
  const name = win.locator('[data-craft-slot]').getByText('Perfect Exalted Orb')
  expect(await name.evaluate(el => el.scrollWidth - el.clientWidth)).toBeLessThanOrEqual(0)
  await win.locator('[data-craft-essence^="Lesser "][data-craft-essence-dim]').first().click()
  await expect(text.locator('[data-craft-why]')).toBeVisible()
  await expect(text.locator('[data-craft-forced]')).toContainText('Guaranteed')
  // An essence picked on Rolls shows the mods, not the Divine Orb's results.
  await win.locator('[data-tab="rolls"]').click()
  await win.locator('[data-craft-essence]').nth(1).click()
  await expect(win.locator('[data-craft-box]').first()).toContainText('Prefixes')
})

test('Craft marks, both parts of a fractured line sit level with its text', async ({ overlay }) => {
  const win = await open(overlay, fixtureText('poe2/FracturedFireResBody.txt'), 'poe2')
  const row = win.locator('[data-craft-card] [data-craft-mod]:has([data-craft-fractured])').first()
  await expect(row).toBeVisible(SLOW)
  const mid = await row.evaluate((el) => {
    const y = (r: DOMRect) => r.y + r.height / 2
    const text = document.createRange()
    text.selectNodeContents(el.children[1].querySelector('.block')!.firstElementChild!)
    return { text: y(text.getBoundingClientRect()), tier: y(el.querySelector('[data-craft-tier-badge]')!.getBoundingClientRect()), chip: y(el.querySelector('[data-craft-fractured]')!.getBoundingClientRect()) }
  })
  expect(Math.abs(mid.tier - mid.text)).toBeLessThanOrEqual(3)
  expect(Math.abs(mid.chip - mid.text)).toBeLessThanOrEqual(3)
})

// Dragged as narrow as it goes, a bone's grades and all its omens stay in their row.
test('Craft held box, poe2: every omen fits the narrowest left side', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1280, height: 720 })
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  await win.locator('[data-craft-action="bone"]').click()
  await expect(win.locator('[data-craft-omen]')).toHaveCount(5)
  const bar = (await win.locator('[data-craft-split]').boundingBox())!
  await overlay.page.mouse.move(bar.x + bar.width / 2, bar.y + 200)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(bar.x - 600, bar.y + 200, { steps: 6 })
  await overlay.page.mouse.up()
  expect((await win.locator('[data-craft-left]').boundingBox())!.width).toBeLessThanOrEqual(245)
  const slot = (await win.locator('[data-craft-slot]').boundingBox())!
  for (const o of await win.locator('[data-craft-omen], [data-craft-grade]').all()) {
    const b = (await o.boundingBox())!
    expect(b.x).toBeGreaterThanOrEqual(slot.x)
    expect(b.x + b.width).toBeLessThanOrEqual(slot.x + slot.width)
    // In the window's own pixels: at this size it is drawn smaller as a whole.
    expect(await o.evaluate(e => (e as HTMLElement).offsetWidth)).toBeGreaterThanOrEqual(18)
  }
  await overlay.snap('craft-steady-narrow')
})

// One tier per mod: the card's badge is the one on the mod's row in the lists.
// The sword's Fire Resistance can't roll on a sword today, so no list has it: the card keeps the copy's T1.
for (const [game, fixture, unlisted] of [['poe1', 'items/rare-sword-ele-chaos.txt', ['1']], ['poe2', 'poe2/FracturedFireResBody.txt', []]] as const) {
  test(`Craft tiers, ${game}: the item card and the lists agree`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game)
    await win.locator('[data-craft-filter="on"]').click()
    const card = await win.locator('[data-craft-card] [data-craft-tier-badge]').allTextContents()
    expect(card.length).toBeGreaterThan(3)
    const rows = await win.locator('[data-craft-row="on"]').evaluateAll(els => els.map(e => [...e.querySelectorAll('span')].map(x => /^\s*T(\d+)\s*$/.exec(x.textContent!)?.[1]).find(Boolean) ?? ''))
    expect([...rows, ...unlisted].sort()).toEqual(card.sort())
  })
}
