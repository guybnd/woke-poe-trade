// Net worth's inflation hover says which side moved, the divine or chaos
// (WOKEPOET-905): a basket of staple currencies from the saved price
// snapshots, here real Covens snapshots (league days 1 and 4: the divine
// 143.6c -> 172.1c) re-timed to 24 hours ago and now. PoE 1 only: Net worth
// in PoE 2 is the sales window, with no inflation line
// (renderer/test/woke/net-worth-basket.test.ts checks PoE 2 reads nothing).
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'

const LIST = fs.readFileSync(path.join(FIXTURES, 'stash/tab-list.json'), 'utf8')
const DUMP = fs.readFileSync(path.join(FIXTURES, 'stash/tab-dump.json'), 'utf8')
const COVENS = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'market/covens-currency-snapshots.json'), 'utf8')) as { snapshots: Array<{ ts: number, divine: number, items: unknown[] }> }

test('the inflation hover says chaos fell against the basket', async ({ overlay, fakeApp }) => {
  test.setTimeout(60_000)
  // The saved snapshots, where market-store.ts keeps them for the test league.
  const dir = path.join(fakeApp.opts.userData, 'woke-market', 'Testleague', 'snapshots')
  fs.mkdirSync(dir, { recursive: true })
  const now = Date.now()
  const first = COVENS.snapshots[0]
  const last = COVENS.snapshots[COVENS.snapshots.length - 1]
  const seeded = [[first, now - 24 * 3_600_000], [last, now - 60_000]] as const
  for (const [snap, ts] of seeded) {
    fs.writeFileSync(path.join(dir, `${ts}.json`), JSON.stringify({ league: 'Testleague', ts, divine: snap.divine, items: snap.items }))
  }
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
  await overlay.page.getByRole('button', { name: /Net worth/ }).first().click()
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
  // The app saved a snapshot of its own (the poe.ninja fixture's few prices)
  // when prices loaded: drop it so the window ends on the real one, and read again.
  const mine = new Set(seeded.map(([, ts]) => `${ts}.json`))
  for (const f of fs.readdirSync(dir)) if (!mine.has(f)) fs.rmSync(path.join(dir, f))
  await panel.getByRole('button', { name: 'Refresh' }).click()

  // Today's hover: the inflation line, then which side moved.
  const today = panel.locator('[data-nw-today]')
  await expect(today).toHaveAttribute('title', /Inflation: price moves on what you held, against divines/)
  await expect(today).toHaveAttribute('title', /Last 24h: Chaos fell 15% vs a basket of 12 staple currencies \(basket up 17% in chaos, down 2% in divines\)/, { timeout: 15_000 })
  await today.hover()
  const tip = page.getByRole('tooltip')
  await expect(tip).toContainText('Chaos fell 15% vs a basket')
  await overlay.snap('net worth today hover with basket')
  await page.mouse.move(0, 0)

  // In Per hour, under Details: the divine's move, the basket's in chaos, and one sentence.
  const details = panel.getByRole('button', { name: /^Details/ })
  if (await details.getAttribute('aria-expanded') !== 'true') await details.click()
  const rows = panel.locator('[data-nw-basket]')
  await expect(rows).toContainText('Divine+20% in 24h')
  await expect(rows).toContainText('Basket in chaos+17%')
  await expect(rows).toContainText('Mostly chaos fell; your items held in divines.')
  await rows.scrollIntoViewIfNeeded()
  await rows.hover()
  await expect(tip).toContainText('Chaos fell 15% vs a basket')
  await overlay.snap('net worth per hour basket rows')
  await page.mouse.move(0, 0)
})
