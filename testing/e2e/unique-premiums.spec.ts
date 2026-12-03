// Unique premiums (WOKEPOET-901): a unique's price check shows one chip row under
// the verdict with what each version sells for against a plain copy, the
// multiplier dim after the price. PoE 1 from poe.ninja's rows (links, Foulborn);
// PoE 2 from your own searches (Corrupted, sockets), since poe.ninja's PoE 2
// rows are one per unique. A chip's click searches that version.
import fs from 'fs'
import path from 'path'
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import { POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

// poe.ninja's rows for Carcass Jack as its dense overview sends them (Covens, 2026-12-03).
const CARCASS = [
  { name: 'Carcass Jack', variant: 'Varnished Coat, 6L', chaos: 35 },
  { name: 'Carcass Jack', variant: 'Varnished Coat, 5L', chaos: 5 },
  { name: 'Carcass Jack', variant: 'Varnished Coat', chaos: 2 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Varnished Coat, 6L', chaos: 378.6 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Aura Effect, Varnished Coat', chaos: 15 },
  { name: 'Foulborn Carcass Jack', variant: 'Intensify, Varnished Coat', chaos: 5 },
  { name: 'Foulborn Carcass Jack', variant: 'Aura Effect, Varnished Coat', chaos: 4.3 }
]

async function routeCarcass (page: Page) {
  await page.route('**/dense/overviews**', (route) => {
    const data = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
    const armour = data.itemOverviews.find((o: { type: string }) => o.type === 'UniqueArmour')
    armour.lines.push(...CARCASS.map(r => ({ ...r, graph: [0, 0, 0, 0, 0, 0, 0] })))
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify(data) })
  })
}

const readsFile = (userData: string) => path.join(userData, 'woke-docs', 'unique-premiums', 'reads.json')

// The row is one line: every chip shown sits on the head's line, and the row is no taller than a chip.
async function oneLine (line: ReturnType<Page['locator']>) {
  return line.evaluate((row) => {
    const shown = [...row.querySelectorAll<HTMLElement>('button')].filter(b => getComputedStyle(b).visibility !== 'hidden')
    // Chips of different heights sit centred on the line: count lines by centre, 3 px apart.
    const mids = shown.map(b => { const r = b.getBoundingClientRect(); return r.top + r.height / 2 }).sort((a, b) => a - b)
    const tops = new Set<number>()
    let last = -Infinity
    for (const m of mids) { if (m - last > 3) tops.add(m); last = m }
    const chipH = Math.max(...shown.map(b => b.getBoundingClientRect().height), row.querySelector('span')!.getBoundingClientRect().height)
    return { lines: tops.size, rowH: row.getBoundingClientRect().height, chipH, overflow: row.scrollWidth > row.clientWidth + 1, shown: shown.map(b => b.dataset.premium ?? 'more') }
  })
}

test('PoE 1: a 6-link Carcass Jack shows the 6-link, 5-link and Foulborn prices, 6-link lit; a chip searches its version', async ({ overlay, fakeApp }) => {
  fs.rmSync(readsFile(fakeApp.opts.userData), { force: true })
  await routeCarcass(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/unique-carcass-jack-6l.txt')
  const panel = overlay.widget('price-check')
  const line = panel.locator('[data-unique-premiums]')
  await expect(line).toBeVisible(SLOW)
  await expect(line).toContainText('Worth vs plain')
  // Price first (orange: above the plain copy's 2 c), the multiplier dim after it.
  // Prices carry the game's currency icon (not a letter c) and the app's gold, not orange (Guy, Dec 3).
  await expect(line.locator('[data-premium="6L"]')).toHaveText('6-link 35 ×18')
  await expect(line.locator('[data-premium="5L"]')).toHaveText('5-link 5 ×2.5')
  await expect(line.locator('[data-premium="foulborn"]')).toHaveText('Foulborn 4.3–15 ×2.2–7.5')
  await expect(line.locator('[data-premium="6L"] [data-premium-price] img[alt="c"]')).toHaveCount(1)
  await expect(line.locator('[data-premium="foulborn"] [data-premium-price] img[alt="c"]')).toHaveCount(2)
  expect(await line.locator('[data-premium="6L"] [data-premium-price]').evaluate(el => {
    const probe = document.createElement('span')
    probe.style.color = 'var(--w-gold)'
    document.body.append(probe)
    const gold = getComputedStyle(probe).color
    probe.remove()
    return getComputedStyle(el).color === gold && gold !== 'rgb(245, 160, 74)'
  })).toBe(true)
  await expect(line.locator('[data-applies]')).toHaveCount(1)
  await expect(line.locator('[data-premium="6L"]')).toHaveAttribute('data-applies', 'true')
  // The hover says where each number comes from.
  await expect(line).toHaveAttribute('title', /6-link 35 c, ×18 the plain price: poe\.ninja's 6-link row against its plain row/)
  await expect(line).toHaveAttribute('title', /poe\.ninja: \d+ rows of this unique, loaded/)
  // No Corrupted or Foil: no data for them yet.
  await expect(line.locator('[data-premium="corrupted"], [data-premium="foil"]')).toHaveCount(0)
  await overlay.snap('unique premiums poe1')

  // A click on 5-link searches 5-link copies with the check's own filters; again, the item's own search.
  const bodies = () => fakeApp.requests.filter(r => r.url.includes('/api/trade/search')).map(r => JSON.parse(r.body as string))
  await expect.poll(() => bodies().length, SLOW).toBeGreaterThan(0)
  expect(bodies().at(-1).query.filters.socket_filters.filters.links.min).toBe(6)
  const asked = bodies().length
  await line.locator('[data-premium="5L"]').click()
  await expect.poll(() => bodies().length, SLOW).toBe(asked + 1)
  expect(bodies().at(-1).query.filters.socket_filters.filters.links).toEqual({ min: 5, max: 5 })
  expect(bodies().at(-1).query.filters.misc_filters.filters.corrupted.option).toBe('false')
  await expect(line.locator('[data-premium="5L"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(line.locator('[data-lit]')).toHaveCount(1)
  await expect(line.locator('[data-premium="5L"]')).toHaveAttribute('data-lit', 'true')
  await overlay.snap('unique premiums poe1 5-link searched')
  // Back to the item's own search: the same query as the first, so the app's
  // trade cache answers it (no new request), and 6-link is lit again.
  await line.locator('[data-premium="5L"]').click()
  await expect(line.locator('[data-premium="5L"]')).toHaveAttribute('aria-pressed', 'false')
  await expect(line.locator('[data-premium="6L"]')).toHaveAttribute('data-lit', 'true')
  await overlay.page.waitForTimeout(1000)
  expect(bodies().length).toBe(asked + 1)
  expect(overlay.errors).toEqual([])
})

for (const scale of [100, 130]) {
  test(`PoE 1 at ${scale}% text: the chip row stays one line, the lit chip first; +N opens the rest, Less closes`, async ({ overlay, fakeApp }) => {
    fs.rmSync(readsFile(fakeApp.opts.userData), { force: true })
    if (scale !== 100) await overlay.page.addInitScript(v => { try { localStorage.setItem('woke.textScale', v) } catch {} }, String(scale))
    await routeCarcass(overlay.page)
    await overlay.boot()
    await overlay.copyItem('items/unique-carcass-jack-6l.txt')
    const line = overlay.widget('price-check').locator('[data-unique-premiums]')
    await expect(line.locator('[data-premium="foulborn"]')).toHaveCount(1, SLOW)
    await expect.poll(async () => (await oneLine(line)).lines, SLOW).toBe(1)
    const shut = await oneLine(line)
    expect(shut.rowH).toBeLessThanOrEqual(shut.chipH + 1)
    expect(shut.overflow).toBe(false)
    // The lit chip (this copy is a 6-link) comes first.
    expect(shut.shown[0]).toBe('6L')
    const more = line.locator('[data-premium-more]')
    if (shut.shown.includes('more')) {
      // Some chips folded: +N counts them, and a click shows every chip; Less folds them again.
      await expect(more).toHaveText(`+${3 - (shut.shown.length - 1)}`)
      await overlay.snap(`unique premiums one line ${scale}`)
      await more.click()
      await expect(line).toHaveAttribute('data-open', 'true')
      await expect(more).toHaveText('Less')
      const opened = await oneLine(line)
      expect(opened.shown).toEqual(['6L', '5L', 'foulborn', 'more'])
      await overlay.snap(`unique premiums opened ${scale}`)
      await more.click()
      await expect.poll(async () => (await oneLine(line)).lines).toBe(1)
    } else {
      await expect(more).toHaveCount(0)
    }
    expect(overlay.errors).toEqual([])
  })
}

test('PoE 1: a unique poe.ninja has only a plain row for, and no searches of yours: no line', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.getByText("Kaom's Heart").first()).toBeVisible(SLOW)
  await expect(panel.locator('[data-unique-premiums]')).toHaveCount(0)
})

test('PoE 2: your Corrupted search shows against a plain copy; a click searches corrupted copies; the own search is kept as plain', async ({ overlay, fakeApp }) => {
  const file = readsFile(fakeApp.opts.userData)
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, JSON.stringify([
    { g: 'poe2', league: POE2_LEAGUE, name: 'Mask of the Sanguimancer', tag: 'corrupted', fair: 56.2, n: 12, ts: Date.now() - 60 * 60 * 1000 },
    // PoE 1's read of the same name never shows in PoE 2.
    { league: POE2_LEAGUE, name: 'Mask of the Sanguimancer', tag: 'foil', fair: 99, n: 3, ts: Date.now() - 60 * 60 * 1000 }
  ]))
  // Every listing at 2 div: the check's own (plain) verdict is 2 div.
  const trade = await routePoe2(overlay, { listings: Array.from({ length: 8 }, () => ({ amount: 2, currency: 'divine' })) })
  // poe.ninja's PoE 2 row for the mask: 0.1 div at 1 div = 50 c, so 5 c.
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', (route) => {
    const type = new URL(route.request().url()).searchParams.get('type')
    if (type !== 'UniqueArmours') return route.fallback()
    return route.fulfill({ json: { core: { items: [], rates: { exalted: 400, chaos: 50 }, primary: 'divine', secondary: 'chaos' }, lines: [{ name: 'Mask of the Sanguimancer', baseType: 'Face Mask', primaryValue: 0.1, listingCount: 4489 }] } })
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueKeystone'))
  const panel = overlay.widget('price-check')
  const line = panel.locator('[data-unique-premiums]')
  await expect(line).toBeVisible(SLOW)
  // 4 div, with the divine icon (1 div = 14.05 c in the PoE 2 Currency fixture), at first against poe.ninja's plain row.
  await expect(line.locator('[data-premium="corrupted"]')).toContainText('Corrupted 4 ×', SLOW)
  await expect(line.locator('[data-premium="foil"], [data-premium="6L"], [data-premium="foulborn"]')).toHaveCount(0)
  await expect(line.locator('[data-applies]')).toHaveCount(0)
  await expect(line).toHaveAttribute('title', /your search for Corrupted copies .* \(12 listings\)/)
  // The check's own search (by name, uncorrupted, no mod ticked) is saved as the
  // plain price, and the row goes by it: 4 div against 2 div.
  await expect.poll(() => {
    try { return JSON.parse(fs.readFileSync(file, 'utf8')).some((r: { g?: string, tag: string }) => r.g === 'poe2' && r.tag === 'plain') } catch { return false }
  }, { timeout: 20_000 }).toBe(true)
  await expect(line.locator('[data-premium="corrupted"]')).toHaveText('Corrupted 4 ×2', SLOW)
  await expect(line.locator('[data-premium="corrupted"] [data-premium-price] img[alt="div"]')).toHaveCount(1)
  await expect(line).toHaveAttribute('title', /against your plain search/)
  await overlay.snap('unique premiums poe2')

  // A click on Corrupted searches corrupted copies on trade2; again, the item's own uncorrupted search.
  const corruptedOption = () => trade.searches.at(-1)?.body.query.filters?.misc_filters?.filters?.corrupted?.option
  await expect.poll(() => trade.searches.length, SLOW).toBeGreaterThan(0)
  expect(corruptedOption()).toBe('false')
  const asked = trade.searches.length
  await line.locator('[data-premium="corrupted"]').click()
  await expect.poll(() => trade.searches.length, SLOW).toBe(asked + 1)
  expect(corruptedOption()).toBe('true')
  await expect(line.locator('[data-premium="corrupted"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(line.locator('[data-premium="corrupted"]')).toHaveAttribute('data-lit', 'true')
  await overlay.snap('unique premiums poe2 corrupted searched')
  // Again: the item's own search back (the trade cache answers it, same query as the first).
  await line.locator('[data-premium="corrupted"]').click()
  await expect(line.locator('[data-premium="corrupted"]')).toHaveAttribute('aria-pressed', 'false')
  await expect(line.locator('[data-lit]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
