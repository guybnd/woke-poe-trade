// The icon row's message shelf (Guy's picks, 21 Dec 2026): messages go in one
// strip under the row (above it when the row is low), so the icons never move;
// two lines then "+N more"; each counts down and closes with its x. The
// Campaign step is a steady line there, hidden for this run or always.
import { test, expect, logFixture } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const TRADE = { wmType: 'woke-trade', ping: false }
const CAMPAIGN = { wmType: 'woke-campaign', wmWants: 'show' as const }
const POE1 = logFixture('client-logs/trade-hideout.txt')
const upTo = (text: string) => POE1.slice(0, POE1.findIndex(l => l.includes(text)) + 1)
const POE2_OFFER = logFixture('client-logs/poe2-lines.txt').filter(l => l.includes('Buyer_one: Hi, I would like to buy'))
// A second PoE 2 buyer, a few seconds later (made up from the real line).
const POE2_SECOND = POE2_OFFER.map(l => l.replace('10:00:03', '10:00:09').replace('Buyer_one', 'Buyer_two').replace('5 exalted', '7 exalted'))

async function box (overlay: Overlay, id: string) {
  return (await overlay.dockIcon(id).locator('[data-woke-frame]').first().boundingBox())!
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: offers go in the shelf, newest on top, and the icon doesn't grow`, async ({ overlay, fakeApp }) => {
    await overlay.boot({ game, widgets: [TRADE] })
    const lines = overlay.shelfLines('trade')
    await overlay.log(game === 'poe1' ? upTo('Kaltenhalt: Hi, I would like to buy your Headhunter') : POE2_OFFER)
    await expect(lines).toHaveCount(1)
    const before = await box(overlay, 'trade')
    await overlay.log(game === 'poe1' ? upTo('#Spammer').slice(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter').length) : POE2_SECOND)
    await expect(lines).toHaveCount(2)
    await expect(lines.first()).toContainText(game === 'poe1' ? 'xXLeagueStartXx' : 'Buyer_two')
    // Each line counts down from the 30 seconds.
    await expect(lines.first().locator('[data-shelf-secs]')).toHaveText(/^(2\d|30)s$/)
    const after = await box(overlay, 'trade')
    expect(after.width).toBe(before.width)
    expect(after.x).toBe(before.x)
    // Above the row, which is at the bottom of the screen.
    const shelf = overlay.page.locator('[data-dock-shelf]')
    await expect(shelf).toHaveAttribute('data-side', 'above')
    const s = (await shelf.boundingBox())!
    expect(s.y + s.height).toBeLessThan(after.y)
    await overlay.snap(`${game} message shelf two offers`)

    // The x closes one line, and it stays closed.
    await lines.first().locator('[data-shelf-close]').click()
    await expect(lines).toHaveCount(1)
    await expect(lines).toContainText(game === 'poe1' ? 'Kaltenhalt' : 'Buyer_one')
  })
}

test('three messages: two show, then "+1 more" opens the rest', async ({ overlay }) => {
  await overlay.boot({ widgets: [TRADE] })
  const lines = overlay.shelfLines('trade')
  const third = POE1.find(l => l.includes('xXLeagueStartXx'))!.replace('21:40:30', '21:40:40').replace('xXLeagueStartXx', 'Xhelza')
  await overlay.log([...upTo('#Spammer'), third])
  await expect(lines).toHaveCount(2)
  const more = overlay.page.locator('[data-shelf-more]')
  await expect(more).toHaveText('+1 more')
  await overlay.snap('message shelf with more')
  await more.click()
  await expect(lines).toHaveCount(3)
})

test('a high row gets the shelf under it', async ({ overlay }) => {
  await overlay.boot({
    widgets: [TRADE],
    patch: (config) => { config.woke.dock = { x: 30, y: 4, vertical: false, peeks: true, noPeek: [], hidden: [], dismissed: {} } }
  })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  const shelf = overlay.page.locator('[data-dock-shelf]')
  await expect(shelf).toHaveAttribute('data-side', 'below')
  const icon = await box(overlay, 'trade')
  const s = (await shelf.boundingBox())!
  expect(s.y).toBeGreaterThan(icon.y + icon.height)
  await overlay.snap('message shelf under a high row')
})

test('poe1: the pinned step is a steady shelf line, hidden for this run from its x', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [{ ...CAMPAIGN, pins: ['level', 'step', 'hint'] }] })
  await overlay.replayLog('client-logs/campaign-act1.txt')
  const icon = overlay.dockIcon('campaign')
  await expect(icon).toContainText('Lv 13')
  const steady = overlay.page.locator('[data-shelf-steady][data-shelf-from="campaign"]')
  await expect(steady).toBeVisible()
  const text = (await steady.innerText()).split('\n')[0]
  expect(text.length).toBeGreaterThan(3)
  // Not on the icon: it stays small.
  await expect(icon).not.toContainText(text)
  await overlay.snap('campaign step in the shelf')

  await steady.locator('[data-shelf-close]').click()
  // The first choice keeps it down for this run (or this character when no
  // run timer is going), never for good.
  const first = steady.locator('[data-shelf-hide]').first()
  await expect(first).toHaveText(/^(This run|This character)$/)
  await first.click()
  await expect(steady).toHaveCount(0)
  await expect.poll(() => overlay.savedWidget('woke-campaign')?.stepHiddenFor).toMatch(/^(run:.+|char:WokeTester)$/)
  // Still pinned: back on the next run.
  expect(overlay.savedWidget('woke-campaign')?.pins).toContain('step')
})

test('poe2: "Always" unpins the step and its hint', async ({ overlay }) => {
  const poe2 = {
    step: 0,
    route: { leagueStart: true, library: true, bandit: 'kill' },
    craftsFolded: true,
    state: { zone: 'Clearfell', areaId: 'G1_2', areaLevel: 2, act: 1, charName: '', className: '', level: 3, updatedAt: 0, gemsGot: [], stepStarts: {} }
  }
  await overlay.boot({ game: 'poe2', widgets: [{ ...CAMPAIGN, poe2, pins: ['level', 'step', 'hint'] }] })
  const steady = overlay.page.locator('[data-shelf-steady][data-shelf-from="campaign"]')
  await expect(steady).toBeVisible({ timeout: 20_000 })
  await overlay.snap('poe2 campaign step in the shelf')
  await steady.locator('[data-shelf-close]').click()
  await steady.locator('[data-shelf-hide]', { hasText: 'Always' }).click()
  await expect(steady).toHaveCount(0)
  await expect.poll(() => overlay.savedWidget('woke-campaign')?.pins).toEqual(['level'])
})
