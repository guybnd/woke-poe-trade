// The loot filter's Prices tab with real moves waiting (Guy's picks,
// 2026-12-15): item art and drop labels, Going up / Going down, tick boxes
// with Apply and Undo, and the three modes. The filter's saved prices are
// seeded far from poe.ninja's so moves wait, in PoE 1 and PoE 2.
import fs from 'fs'
import path from 'path'
import { test, expect, tempDir } from './harness'
import type { Overlay } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { POE2_LEAGUE, poe2League, routePoe2 } from './poe2-world'

// The filter's saved prices, a few times under (rises) or over (drops)
// what the fixtures' poe.ninja says (chaos in PoE 1, exalts in PoE 2). The
// filter boots on Review all: on Automatic, the first build would take
// today's prices for these big jumps at once.
function seed (userData: string, collection: string, league: string, cat: string, was: Record<string, number>, keys: Record<string, number> = {}) {
  const p: Record<string, number> = { ...keys }
  for (const [n, v] of Object.entries(was)) p[`${cat}|${n}`] = v
  const dir = path.join(userData, 'woke-docs', collection)
  fs.mkdirSync(dir, { recursive: true })
  // PoE 2's are in chaos (u: 2); one saved before, in other units, is dropped.
  fs.writeFileSync(path.join(dir, 'step-hold.json'), JSON.stringify({ league, p, s: {}, h: {}, ...(collection.endsWith('poe2') ? { u: 2 } : {}) }))
}

// Unique bases, far from their price so they wait: under every unique
// section (the fixtures decide which one each base lands in; the others are
// never read), with the unique left out of an average where there is one.
const UNIQUE_CATS = ['uniqchase', 'uniqplain', 'uniqvar', 'uniqearly', 'uniqboss', 'uniqbossmix', 'uniqspec', 'uniqfoul', 'uniques']
function uniqueKeys (bases: string[], outs: string[], v: number): Record<string, number> {
  const p: Record<string, number> = {}
  for (const c of UNIQUE_CATS) for (const b of bases) for (const o of ['', ...outs]) p[`${c}|${b}${o ? `|${o}` : ''}`] = v
  return p
}

// Guy's fixes after round 2 (2026-12-15): a unique base's name in unique
// colour with the unique that sets its price (with its own item tooltip);
// the section chips at their full height; the ! right after the name; prices
// with their orb icon.
async function uniqueRows (overlay: Overlay, label: string) {
  const page = overlay.page
  const row = page.locator('[data-price-review-row]').filter({ has: page.locator('[data-price-review-top]') }).first()
  await expect(row, 'a unique base row').toBeVisible()
  const colour = await row.locator('[data-price-review-name]').evaluate(el => [getComputedStyle(el).color, getComputedStyle(document.documentElement).getPropertyValue('--w-r-unique').trim()])
  expect(colour[0], 'unique colour').not.toBe('rgb(255, 255, 255)')
  await expect(row.locator('[data-price-review-name]')).toHaveClass(/w-rarity-unique/)
  // Every price draws its orb.
  await expect(page.locator('[data-price-review-new] img').first()).toBeVisible()
  await expect(page.locator('[data-price-review-old] img').first()).toBeVisible()
  // The chips stand at full height: no border through their text.
  const chips = page.locator('[data-price-review-chips]')
  await expect(chips).toBeVisible()
  const crushed = await chips.evaluate(el => [...el.children].some(c => (c as HTMLElement).scrollHeight > (c as HTMLElement).clientHeight + 1 || c.getBoundingClientRect().bottom > el.getBoundingClientRect().bottom + 0.5))
  expect(crushed, 'chips not squashed').toBe(false)
  // The ! sits right after the name, not across the row.
  const why = page.locator('[data-price-review-row]').filter({ has: page.locator('[data-price-review-why]') }).first()
  const gap = await why.evaluate(r => r.querySelector('[data-price-review-why]')!.getBoundingClientRect().left - r.querySelector('[data-item-row]')!.getBoundingClientRect().right)
  expect(gap, '! next to the name').toBeLessThan(12)
  await row.scrollIntoViewIfNeeded()
  await overlay.snap(`${label} prices tab, unique base rows`)
}

// WOKEPOET-998 and -1002 (Guy's picks, 2026-12-15, density=A, label=A):
// one 32px line per row, every column on one grid so every row's labels and
// prices start at the same spot; step labels named by the step, all one
// width and never cut off; ×N or %; a week line or "no week" on every row;
// 24px art.
const STEPS = ['Hidden', 'Small', 'Normal', 'Decent', 'Big', 'Tink']
async function oneLineRows (overlay: Overlay, label: string, count: number) {
  const page = overlay.page
  const rows = page.locator('[data-price-review-row]')
  const tags = page.locator('[data-price-review-row] [data-price-review-step]')
  await expect(tags).toHaveCount(count * 2)
  for (const t of await tags.allTextContents()) expect(STEPS).toContain(t)
  for (const c of await page.locator('[data-price-review-change]').allTextContents()) expect(c).toMatch(/^(×[\d,.]+|[+−]\d+%|0%)$/)
  await expect(page.locator('[data-price-review-row] :is([data-price-review-week], [data-price-review-no-week])')).toHaveCount(count)
  const geo = await rows.evaluateAll(els => els.map(r => {
    const box = (s: string) => r.querySelector(s)!.getBoundingClientRect()
    const name = box('[data-item-row] .w-trunc')
    const mid = (b: DOMRect) => (b.top + b.bottom) / 2
    return {
      steps: box('[data-price-review-steps]').left,
      oldRight: box('[data-price-review-old]').right,
      newLeft: box('[data-price-review-new]').left,
      change: (box('[data-price-review-change]').left + box('[data-price-review-change]').right) / 2,
      tagW: [...r.querySelectorAll('[data-price-review-step]')].map(t => Math.round(t.getBoundingClientRect().width)),
      cut: [...r.querySelectorAll('[data-price-review-step]')].some(t => t.scrollWidth > t.clientWidth),
      art: box('[data-item-row] > :first-child').height,
      height: r.getBoundingClientRect().height,
      // One line: the labels sit level with the name.
      level: Math.abs(mid(box('[data-price-review-steps]')) - mid(name)) < 4
    }
  }))
  const same = (k: 'steps' | 'oldRight' | 'newLeft' | 'change') => { const xs = geo.map(g => g[k]); expect(Math.max(...xs) - Math.min(...xs), `${k} lines up on every row`).toBeLessThan(1.5) }
  // The chip is centred in its column: its middle lines up.
  same('steps'); same('oldRight'); same('newLeft'); same('change')
  expect(new Set(geo.flatMap(g => g.tagW)).size, 'every step label is one width').toBe(1)
  for (const g of geo) {
    expect(g.level, 'labels on the name\'s line').toBe(true)
    expect(g.cut, 'no step label cut off').toBe(false)
    expect(g.art).toBeGreaterThanOrEqual(23.5)
    expect(g.height, 'a 32px row').toBeLessThan(36)
  }
  // Hovering the step labels shows the full drop labels, with the name.
  const first = rows.first()
  await first.locator('[data-price-review-steps]').hover()
  await expect(first.locator('[data-price-review-full]')).toBeVisible()
  await expect(first.locator('[data-price-review-full] [data-label-preview]').first()).toBeVisible()
  await overlay.snap(`${label} prices tab, full labels on hover`)
  await page.mouse.move(0, 0)
  await expect(first.locator('[data-price-review-full]')).toBeHidden()
}

// WOKEPOET-999 (Guy's picks unit=A, group=A, head=A): divines past one
// divine, the bar's Select menu instead of tick links, bulk Keep and
// Tomorrow on the right-click menu. WOKEPOET-1002: no Catch up on the bar
// (catch=A: Apply all on the Going up header), gold ticks (tick=A), fold
// headers that stick under the bar (head=A), a plain help icon.
async function topBar (overlay: Overlay, label: string, count: number) {
  const page = overlay.page
  const rows = page.locator('[data-price-review-row]')
  // The Divine Orb's own new price reads in divines (about one).
  await expect(page.locator('[data-price-review-new]', { hasText: / div$/ }).first()).toBeVisible()
  await expect(page.locator('[data-price-review-later-picked], [data-price-review-keep-picked], [data-price-review-catch-up]')).toHaveCount(0)
  await expect(page.locator('[data-price-review-help]')).toBeVisible()
  await expect(page.locator('[data-price-review] .w-info')).toHaveCount(0)
  const up = page.locator('[data-price-review-fold="up"]')
  await expect(up.locator('[data-price-review-apply-all]')).toHaveText(/^Apply all \d+$/)
  await expect(up.locator('[data-price-review-count]')).toHaveText(/^\d+$/)
  const stick = () => up.evaluate(el => {
    const bar = el.closest('[data-price-review]')!.querySelector<HTMLElement>('[data-price-review-bar]')!
    const cs = getComputedStyle(el)
    return { position: cs.position, gap: Math.abs(parseFloat(cs.top) - bar.offsetHeight), size: parseFloat(cs.fontSize) }
  })
  expect((await stick()).position).toBe('sticky')
  expect((await stick()).size).toBeGreaterThanOrEqual(16)
  await expect.poll(async () => (await stick()).gap, { message: 'sticks right under the bar' }).toBeLessThan(1.5)
  // The fold's own tick box ticks every row in it, then clears them (Guy, 2026-12-15).
  const upTicks = up.locator('xpath=..').locator('[data-price-review-row] [role="checkbox"]')
  const foldTick = up.locator('[data-price-review-fold-tick]')
  const ticks = () => upTicks.evaluateAll(els => els.map(e => e.getAttribute('aria-checked')))
  // Sure rises start ticked, so the box starts ticked and the first click clears them.
  await expect(foldTick).toHaveAttribute('aria-checked', 'true')
  await foldTick.click()
  await expect.poll(ticks).not.toContain('true')
  await expect(foldTick).toHaveAttribute('aria-checked', 'false')
  await expect(up).toHaveAttribute('aria-expanded', 'true')
  await foldTick.click()
  await expect.poll(ticks).not.toContain('false')
  // Select ▾ > Going up ticks the rises; Apply moves them; Undo brings them back.
  await page.locator('[data-price-review-select]').click()
  await expect(page.getByRole('menuitem', { name: /All · \d+/ })).toBeVisible()
  await expect(page.getByRole('menuitem', { name: /Needs a second look · \d+$/ })).toBeVisible()
  await overlay.snap(`${label} prices tab, Select menu`)
  await page.getByRole('menuitem', { name: /Going up · \d+/ }).click()
  // Ticked rows: a gold box, a lit row (tick=A).
  const ticked = up.locator('xpath=..').locator('[data-price-review-row] [role="checkbox"]').first()
  await expect(ticked).toHaveAttribute('aria-checked', 'true')
  expect(await ticked.evaluate(el => getComputedStyle(el).backgroundColor)).not.toBe('rgba(0, 0, 0, 0)')
  await overlay.snap(`${label} prices tab, rises ticked`)
  await page.locator('[data-price-review-apply-picked]').click()
  await expect(rows).not.toHaveCount(count)
  await page.locator('[data-price-review-undo]').click()
  await expect(rows).toHaveCount(count)
  // Select ▾ > All, then right-click a ticked row: Keep every ticked one.
  await page.locator('[data-price-review-select]').click()
  await page.getByRole('menuitem', { name: /All · / }).click()
  await rows.nth(1).click({ button: 'right' })
  await page.getByRole('menuitem', { name: `Keep ${count} where they are` }).click()
  await expect(rows).toHaveCount(0)
  await page.locator('[data-price-review-undo]').click()
  await expect(rows).toHaveCount(count)
}

// Bug hunt 2026-12-15 (WOKEPOET-1010): a folded list's ticked rows still
// count. Its header's box shows them ticked, so the bar and Apply count them
// too (they counted only the rows on screen).
async function foldedTicks (overlay: Overlay) {
  const page = overlay.page
  const apply = page.locator('[data-price-review-apply-picked]')
  const up = page.locator('[data-price-review-fold="up"]')
  await expect(up.locator('[data-price-review-fold-tick]')).toHaveAttribute('aria-checked', 'true')
  const before = (await apply.textContent())!.trim()
  expect(before).toMatch(/^Apply \d+$/)
  await up.focus()
  await page.keyboard.press('Enter')
  await expect(up).toHaveAttribute('aria-expanded', 'false')
  await expect(up.locator('[data-price-review-fold-tick]')).toHaveAttribute('aria-checked', 'true')
  await expect(apply).toHaveText(before)
  await page.keyboard.press('Enter')
  await expect(up).toHaveAttribute('aria-expanded', 'true')
}

// Bug hunt 2026-12-15: a section chip whose last move you answer leaves the
// line, and All lights again; when its moves come back (Undo) the list shows
// every move, not just that section's.
async function chipEmpties (overlay: Overlay, count: number) {
  const page = overlay.page
  const rows = page.locator('[data-price-review-row]')
  const chip = page.locator('[data-price-review-cat]').last()
  const id = await chip.getAttribute('data-price-review-cat')
  await chip.click()
  await expect(chip).toHaveClass(/\bon\b/)
  const n = await rows.count()
  expect(n, 'the chip narrows the list').toBeLessThan(count)
  for (let i = 1; i <= n; i++) {
    await rows.first().locator('[data-price-review-keep]').click()
    await expect(rows).toHaveCount(i === n ? count - n : n - i)
  }
  await expect(page.locator(`[data-price-review-cat="${id}"]`)).toHaveCount(0)
  if (await page.locator('[data-price-review-chips]').count()) await expect(page.locator('[data-price-review-cat-all]')).toHaveClass(/\bon\b/)
  for (let i = 0; i < n; i++) await page.locator('[data-price-review-undo]').click()
  await expect(rows).toHaveCount(count)
}

async function reviewMoves (overlay: Overlay, label: string) {
  const page = overlay.page
  await page.getByRole('tab', { name: /^Price updates/ }).click()
  await page.locator('[data-price-review-mode="all"]').click()
  const rows = page.locator('[data-price-review-row]')
  await expect(rows.first()).toBeVisible({ timeout: 20_000 })
  await expect(page.locator('[data-price-review-fold="up"]')).toBeVisible()
  // Each row: its art and item tooltip, and the label now and after.
  await expect(rows.first().locator('[data-item-row]')).toBeVisible()
  // Needs a second look (WOKEPOET-997): the Divine Orb's 10x+ rise waits in
  // its own fold on top, unticked. Its ! says why on hover (reason=B).
  const second = page.locator('[data-price-review-fold="second"]')
  await expect(second).toBeVisible()
  await expect(rows.first().locator('[role="checkbox"]')).toHaveAttribute('aria-checked', 'false')
  await overlay.snap(`${label} prices tab, moves waiting`)
  await page.locator('[data-price-review-why]').first().hover()
  const card = page.getByRole('tooltip').filter({ hasText: 'on poe.ninja' })
  await expect(card).toBeVisible()
  await expect(card).toContainText('in your filter')
  await overlay.snap(`${label} prices tab, why it needs a second look`)
  await page.mouse.move(0, 0)
  await expect(card).toBeHidden()
  await uniqueRows(overlay, label)
  const count = await rows.count()
  await oneLineRows(overlay, label, count)
  await topBar(overlay, label, count)
  await foldedTicks(overlay)
  await chipEmpties(overlay, count)
  // Tomorrow takes one off the list into Asking again later (the last row:
  // the first is the doubtful one, checked again under Review drops).
  await rows.last().locator('[data-price-review-later]').click()
  await expect(rows).toHaveCount(count - 1)
  await expect(page.locator('[data-price-review-fold="later"]')).toBeVisible()
  // Review drops only: the sure rises leave the list; the doubtful one stays.
  await page.locator('[data-price-review-mode="drops"]').click()
  // The choice saves by itself.
  await expect(page.locator('[data-price-review-saved]')).toBeVisible()
  await expect(page.locator('[data-price-review-fold="up"]')).toHaveCount(0)
  await expect(second).toBeVisible()
  await overlay.snap(`${label} prices tab, review drops only`)
  await page.locator('[data-price-review-mode="off"]').click()
  await expect(page.locator('[data-price-review]')).toContainText('How your filter follows poe.ninja prices')
  // Automatic (Guy's picks 2026-12-22): what moved by itself is under Recent
  // moves (today open), and what waits out its day under Moving soon.
  await expect(page.locator('[data-price-log-row], [data-price-soon-row]').first()).toBeVisible({ timeout: 20_000 })
  await expect(page.locator('[data-price-log-row] [data-item-row], [data-price-soon-row] [data-item-row]').first()).toBeVisible()
  // The Keeps undone above left nothing in the log.
  await expect(page.locator('[data-price-log-row]').filter({ hasText: 'you kept it' })).toHaveCount(0)
  await overlay.snap(`${label} price updates tab, recent moves`)
  // Guy 22 Dec: biggest step first, column headers sort (a second click turns
  // it round), a ✓ applies one now, Apply all now applies the rest, Undo.
  const soonRows = page.locator('[data-price-soon-row]')
  const n = await soonRows.count()
  expect(n).toBeGreaterThan(1)
  const names = async () => soonRows.evaluateAll(els => els.map(e => e.getAttribute('data-price-soon-name') ?? ''))
  await page.locator('[data-price-soon-sort="name"]').click()
  const az = await names()
  expect(az).toEqual([...az].sort((x, y) => x.localeCompare(y)))
  await page.locator('[data-price-soon-sort="name"]').click()
  expect(await names()).toEqual([...az].reverse())
  await page.locator('[data-price-soon-sort="step"]').click()
  await expect(page.locator('[data-price-row-week]').first()).toBeVisible()
  const first = (await names())[0]
  await soonRows.first().locator('[data-price-soon-apply]').click()
  await expect(soonRows).toHaveCount(n - 1)
  await expect(page.locator('[data-price-log-row]').filter({ hasText: first }).filter({ hasText: 'you applied' })).toHaveCount(1)
  await page.locator('[data-price-soon-undo]').click()
  await expect(soonRows).toHaveCount(n)
  await expect(page.locator('[data-price-log-row]').filter({ hasText: 'you applied' })).toHaveCount(0)
  // Apply all moves every row, second-look prices too (Guy picked Fix, 23 Dec).
  const weeks = await soonRows.locator('[data-price-row-week]').count()
  const soonUniques = await soonRows.locator('.w-rarity-unique').count()
  await page.locator('[data-price-soon-apply-all]').click()
  await expect(soonRows).toHaveCount(0)
  const applied = page.locator('[data-price-log-row]').filter({ hasText: 'you applied' })
  await expect(applied).toHaveCount(n)
  // Moved items keep their 7-day line in Recent moves (looked up on the Loot tab).
  await expect(applied.locator('[data-price-row-week]')).toHaveCount(weeks)
  // Unique names keep their unique colour in Recent moves, as in Moving soon.
  await expect(applied.locator('.w-rarity-unique')).toHaveCount(soonUniques)
  // The fold stays for its Undo.
  await expect(page.locator('[data-price-soon-undo]')).toBeVisible()
  await overlay.snap(`${label} price updates tab, applied now`)
}

test('PoE 1 Prices tab: moves waiting, ticked, applied, undone, snoozed', async ({ overlay, fakeApp }) => {
  seed(fakeApp.opts.userData, 'loot-filter', 'Testleague', 'orbs', { 'Divine Orb': 2, 'Orb of Annulment': 2, 'Exalted Orb': 40, 'Vaal Orb': 3 },
    uniqueKeys(['Leather Belt', 'Heavy Belt', 'Despot Axe', 'Onyx Amulet', 'Varnished Coat', 'Simple Robe'], ['Headhunter', 'Mageblood', 'Kingmaker'], 0.3))
  const folder = tempDir('woke-filters-')
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true, review: true } } }] })
  await openEditor(overlay, fakeApp)
  await reviewMoves(overlay, 'poe1')
})

test('PoE 2 Prices tab: moves waiting, ticked, applied, undone, snoozed', async ({ overlay, fakeApp }) => {
  // In chaos (the Loot tab counts in chaos): the prices once in exalts at the
  // fixture's 404.3 ex = 14.05 c a divine.
  const u = (ex: number) => Number((ex * 14.05 / 404.3).toPrecision(3))
  seed(fakeApp.opts.userData, 'loot-filter-poe2', POE2_LEAGUE, 'orbs2', { 'Perfect Chaos Orb': u(1500), 'Divine Orb': u(10), "Gemcutter's Prism": u(6), 'Greater Exalted Orb': u(90), 'Regal Orb': u(5) },
    uniqueKeys(['Runemastered Familial Talisman', 'Runeforged Crescent Quarterstaff', 'Runeforged Familial Talisman', 'Crescent Quarterstaff', 'Familial Talisman'], [], 0.001))
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', presets: { currency: { on: true, review: true } } }] })
  await openEditor(overlay, fakeApp)
  await expect(overlay.page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await reviewMoves(overlay, 'poe2')
})

// Bug hunt 2026-12-15 (WOKEPOET-1010): the Prices tab is there in every mode,
// so What's new's Show me lands on it in Automatic too and flashes the mode
// switch (it opened the Loot tab unless the mode was Review all).
test('PoE 1 What\'s new: Show me on Review price moves opens the Prices tab in Automatic', async ({ overlay }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ overlayActive: true, whatsNew: ['loot-filter-price-review'], widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } }] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  await icon.locator('[data-whats-new-line]').getByRole('button', { name: 'Show me' }).click()
  const page = overlay.page
  await expect(page.getByRole('tab', { name: /^Price updates/, selected: true })).toBeVisible({ timeout: 20_000 })
  await expect(page.locator('[data-price-review-mode="off"]')).toBeVisible()
  await expect(page.locator('[data-goto-spot="price-review"]')).toHaveAttribute('data-goto-flashed', '')
  await overlay.snap('poe1 what\'s new show me, prices tab in Automatic')
})
