// Net worth's inflation hover says which side moved, the divine or chaos
// (WOKEPOET-905): a basket of staple currencies from the saved price
// snapshots, here real Covens prices (league days 1 and 4: the divine
// 143.6c -> 172.1c): day 1 saved 25 hours ago, day 4 as poe.ninja's prices
// now, which the app saves as its newest snapshot. PoE 1 only: Net worth
// in PoE 2 is the sales window, with no inflation line
// (renderer/test/woke/net-worth-basket.test.ts checks PoE 2 reads nothing).
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES, fixtureText } from './harness'

const LIST = fs.readFileSync(path.join(FIXTURES, 'stash/tab-list.json'), 'utf8')
const DUMP = fs.readFileSync(path.join(FIXTURES, 'stash/tab-dump.json'), 'utf8')
const COVENS = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'market/covens-currency-snapshots.json'), 'utf8')) as { snapshots: Array<{ ts: number, divine: number, items: Array<{ name: string, chaos: number }> }> }
const DENSE = '**/poe.ninja/poe1/api/economy/current/dense/overviews*'
// --w-frame in the game look (theme.css): the bronze line every panel wears.
const FRAME = 'rgb(107, 86, 54)'

test('the inflation line says chaos fell against the basket', async ({ overlay, fakeApp }) => {
  test.setTimeout(60_000)
  // Day 1, saved 25 hours ago where market-store.ts keeps the test league's snapshots.
  const dir = path.join(fakeApp.opts.userData, 'woke-market', 'Testleague', 'snapshots')
  fs.mkdirSync(dir, { recursive: true })
  const first = COVENS.snapshots[0]
  const last = COVENS.snapshots[COVENS.snapshots.length - 1]
  const startTs = Date.now() - 25.2 * 3_600_000
  fs.writeFileSync(path.join(dir, `${startTs}.json`), JSON.stringify({ league: 'Testleague', ts: startTs, divine: first.divine, items: first.items }))
  // Day 4 as poe.ninja's currency prices now.
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json')) as { currencyOverviews: Array<{ type: string, lines: Array<{ name: string, chaos: number, graph: number[] }> }> }
  const currency = dense.currencyOverviews.find(o => o.type === 'Currency')!
  for (const it of last.items) {
    if (it.name === 'Chaos Orb') continue
    const line = currency.lines.find(l => l.name === it.name)
    if (line) line.chaos = it.chaos
    else currency.lines.push({ name: it.name, chaos: it.chaos, graph: [0, 0, 0, 0, 0, 0, 0] })
  }
  await overlay.page.route(DENSE, route => route.fulfill({ json: dense }))
  fakeApp.site.reply = (url) => {
    const u = new URL(url)
    if (u.pathname === '/my-account') return { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    if (u.pathname === '/character-window/get-stash-items') return { status: 200, body: u.searchParams.get('tabIndex') === '0' ? LIST : DUMP }
    if (u.pathname.startsWith('/api/trade/history/')) return { status: 200, body: JSON.stringify({ result: [] }) }
    return null
  }
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ overlayActive: true, titleTips: true })
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  // The fake app is shared by a worker's tests: the reader may already be on.
  const reader = settings.getByRole('switch', { name: 'Net worth' })
  await expect(reader).toBeVisible()
  await expect(reader).toHaveAttribute('aria-checked', /true|false/)
  if (await reader.getAttribute('aria-checked') !== 'true') {
    const turnOn = settings.getByRole('button', { name: 'Turn on' })
    await expect(async () => {
      if (!await turnOn.isVisible()) await reader.click()
      await expect(turnOn).toBeVisible({ timeout: 2000 })
    }).toPass({ timeout: 20_000 })
    await turnOn.click()
    await expect(reader).toHaveAttribute('aria-checked', 'true')
  }
  await expect(settings.getByText('Signed in as Tester#1234')).toBeVisible()
  await settings.getByTitle('Close').first().click()

  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
  const page = overlay.page
  let panelId = ''
  await expect(async () => {
    for (const id of await page.locator('[id^="widget-"]').evaluateAll(els => els.map(e => e.id))) {
      const w = page.locator(`#${id}`)
      if (await w.getByText('Tabs to read').isVisible() || await w.getByRole('button', { name: 'Refresh' }).isVisible()) { panelId = id; return }
    }
    throw new Error('Net worth window not open yet')
  }).toPass({ timeout: 20_000 })
  const panel = page.locator(`#${panelId}`)
  if (await panel.getByText('Tabs to read').isVisible()) {
    await panel.getByRole('checkbox', { name: /Dump/ }).check()
    await panel.getByRole('button', { name: 'Read these tabs' }).click()
  } else {
    await panel.getByRole('button', { name: 'Refresh' }).click()
  }
  await expect(panel.getByText('Headhunter').first()).toBeVisible({ timeout: 20_000 })
  // The stash fixture's icon URLs don't load here (as offline, or a moved icon):
  // a Holdings row keeps an empty box, never a broken-image glyph (Guy, Dec 3).
  const rowsArt = panel.locator('[data-nw-row] img')
  await expect.poll(() => rowsArt.evaluateAll((imgs) => {
    const art = imgs as HTMLImageElement[]
    // WIcon loads lazily: an icon below the fold would never load (or fail) here.
    for (const i of art) if (i.loading !== 'eager') i.loading = 'eager'
    // Still loading: ask again (-1), so a load that fails later is seen.
    return art.some(i => !i.complete) ? -1 : art.filter(i => i.naturalWidth === 0).length
  }), { timeout: 10_000 }).toBe(0)
  // Read again: by now the app has saved poe.ninja's prices as its newest snapshot.
  await expect.poll(() => fs.readdirSync(dir).length, { timeout: 15_000 }).toBeGreaterThan(1)
  await panel.getByRole('button', { name: 'Refresh' }).click()

  // Today's hover: the app's help card (the WInfo "?" card), a lead line then
  // bullets, not a wall of text in a title (Guy, Dec 3: "doesn't fit our protocol").
  const today = panel.locator('[data-nw-today]')
  await expect(today).not.toHaveAttribute('title', /./)
  const tip = page.getByRole('tooltip')
  // The real gap between the two snapshots, not a fixed 24h. One hover: the basket
  // loads after the read, and the open card follows its text.
  await today.hover()
  await expect(tip).toContainText('Last 25h: Divine up 20% in chaos. Mostly chaos fell; your items held in divines. (Basket of 12 staple currencies: up 17% in chaos, down 2% in divines)', { timeout: 15_000 })
  await expect(tip.locator('p').first()).toHaveText("Since yesterday's last read")
  const bullets = tip.locator('li')
  await expect(bullets.filter({ hasText: 'Inflation (price moves on what you held, against divines)' })).toHaveCount(1)
  await expect(bullets.filter({ hasText: /^Inflation \(/ }).locator('b').first()).toHaveText('Inflation')
  await expect(bullets.filter({ hasText: 'Last 25h' })).toHaveCount(1)
  // Framed like the panels: the game art's frame, or the bronze line; lit corners drawn on top.
  expect(await tip.evaluate((el, frame) => {
    const cs = getComputedStyle(el)
    return cs.borderImageSource !== 'none' || cs.borderTopColor === frame
  }, FRAME)).toBe(true)
  expect(await tip.evaluate(el => getComputedStyle(el, '::after').content)).not.toBe('none')
  // Screen readers get the same text.
  await expect(today).toHaveAttribute('aria-description', /Last 25h: Divine up 20% in chaos/)
  await overlay.snap('net worth today hover with basket')
  // A press closes it, as a title card does.
  await page.mouse.down()
  await expect(tip).toHaveCount(0)
  await page.mouse.up()
  await page.mouse.move(0, 0)

  // In Per hour, under Details: one line, the divine's move and the basket's in
  // chaos with an arrow each, then the span (Guy's pick A, 2026-12-19).
  const details = panel.getByRole('button', { name: /^Details/ })
  if (await details.getAttribute('aria-expanded') !== 'true') await details.click()
  const rows = panel.locator('[data-nw-basket]')
  await expect(rows).toHaveText(/Divine\s*20%\s*·\s*Basket\s*17%\s*·\s*25h/)
  await expect(rows.locator('.fa-caret-up')).toHaveCount(2)
  // One line: every part on the same line, the sentence moved to the hover.
  const tops = await rows.locator(':scope > span').evaluateAll(ss => ss.map(x => Math.round(x.getBoundingClientRect().top)))
  expect(new Set(tops).size).toBe(1)
  await rows.scrollIntoViewIfNeeded()
  await rows.hover()
  await expect(tip).toContainText('Mostly chaos fell; your items held in divines.')
  await expect(tip).toContainText('Basket of 12 staple currencies +17% in chaos')
  await overlay.snap('net worth per hour basket rows')
  await page.mouse.move(0, 0)

  // Per hour's two switches sit behind one chip (WOKEPOET-1095, pick A): a click
  // opens both, a pick keeps the menu open and the chip follows it.
  const counts = panel.locator('[data-counts-chip]')
  await expect(counts).toHaveText(/Play · Loot/)
  await expect(panel.locator('[data-rate-time-pick], [data-inflation-pick]')).toHaveCount(0)
  await counts.click()
  const menu = page.getByRole('menu')
  await expect(menu).toContainText('Time counted')
  await expect(menu).toContainText('Counts')
  await menu.getByRole('menuitemradio', { name: '+ Inflation' }).click()
  await expect(counts).toHaveText(/Play · \+ Inflation/)
  await menu.getByRole('menuitemradio', { name: 'Loot' }).click()
  await expect(counts).toHaveText(/Play · Loot/)
  await page.keyboard.press('Escape')
  await expect(menu).toHaveCount(0)

  // Share is a hairline under Total, inside the row's height (pick A): no Share
  // column, and every row stays one line high.
  await expect(panel.getByRole('columnheader', { name: /Share/ })).toHaveCount(0)
  const nwRows = panel.locator('[data-nw-row]')
  const heights = await nwRows.evaluateAll(rs => rs.map(r => r.getBoundingClientRect().height))
  expect(Math.max(...heights) - Math.min(...heights)).toBeLessThan(2)
  const hh = nwRows.filter({ hasText: 'Headhunter' }).first()
  await expect(hh.locator('[data-nw-share]')).toHaveCount(1)
  await expect(hh.locator('[data-nw-total]')).toHaveAttribute('title', /of your net worth/)
  // The footer: icon cues and the read's age with its dot.
  const foot = panel.locator('[data-nw-foot]')
  await expect(foot.locator('[data-foot-cue] i.fa-layer-group')).toHaveCount(1)
  await expect(foot.locator('[data-read-age]')).toContainText('just now')
  await expect(foot.locator('[data-read-dot]')).toHaveAttribute('data-tone', 'fresh')
  await overlay.snap('net worth polish table and footer')
})
