// Campaign card → run times and leaving town, hideout and AFK time out of
// the splits. PoE 1 and PoE 2.
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

const CAMPAIGN = { wmType: 'woke-campaign', wmWants: 'show' as const }
const RUN_TIMER = {
  wmType: 'woke-run-timer',
  wmWants: 'show' as const,
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tc', x: 50, y: 1 },
  autoStart: false,
  charName: '',
  expanded: false,
  compareTo: null,
  subSplits: true,
  run: null,
  history: [] as unknown[]
}
const MIN = 60_000
// After PoE 2's Early Access (its runs there can't be PB).
const T0 = new Date(2026, 11, 14, 10, 0, 0).getTime()

// A finished run: `acts` with 30 minutes each, 5 of them in town. Without
// `stamped` it was timed before town time was kept per split.
function finished (id: number, acts: number[], stamped: boolean) {
  return {
    id,
    startedAt: T0,
    elapsedMs: acts.length * 30 * MIN,
    runningSince: null,
    act: acts[acts.length - 1],
    zone: '',
    zoneSinceMs: 0,
    charName: 'whekq',
    className: 'Slayer',
    level: 66,
    splits: acts.map((act, i) => ({ act, totalMs: (i + 1) * 30 * MIN, level: null, ...(stamped ? { townMs: (i + 1) * 5 * MIN, afkMs: 0, bothMs: 0 } : {}) })),
    marks: [],
    finished: true,
    endedAt: T0 + acts.length * 30 * MIN,
    townMs: 0,
    townSinceMs: null
  }
}

const POE1_ACTS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
const POE2_ACTS = [1, 2, 3, 4, 5, 6]

test('PoE 1: the card\'s Runs button opens Past runs, Splits opens Splits', async ({ overlay }) => {
  await overlay.boot({ widgets: [CAMPAIGN, { ...RUN_TIMER, autoStart: true, history: [finished(T0, POE1_ACTS, false)] }], overlayActive: true })
  await overlay.replayLog('client-logs/campaign-act1.txt')
  await overlay.hoverDockIcon('campaign')
  const icon = overlay.dockIcon('campaign')
  const line = icon.getByTestId('campaign-run-line')
  await expect(line.locator('[data-run-open="splits"]')).toBeVisible()
  await expect(line.locator('[data-run-open="history"]')).toContainText('Runs1')
  // Icon and label sit side by side on one line, not stacked and cut off.
  for (const b of ['splits', 'history']) expect((await line.locator(`[data-run-open="${b}"]`).boundingBox())!.height).toBeLessThan(30)
  await overlay.snap('poe1 campaign card run line')
  await line.locator('[data-run-open="history"]').click()
  const timer = overlay.widget('woke-run-timer')
  await expect(timer.getByRole('tab', { name: /Past runs/ })).toHaveAttribute('aria-selected', 'true')
  await expect(timer).toContainText('whekq')
  await overlay.snap('poe1 runs from the card')
})

for (const game of ['poe1', 'poe2'] as const) {
  // The campaign icon has the time, so the strip isn't there: this opened nothing.
  // Its window can also be open already with nothing in it: then its icon is on
  // the rail, and a click there opens the splits too.
  for (const [from, wmWants] of [['All tools', 'hide'], ['All tools, open before', 'show'], ['the rail', 'show']] as const) test(`${game}: opened from ${from} beside the campaign icon, the run timer shows its splits`, async ({ overlay }) => {
    test.skip(!!process.env.WOKE_NATIVE_HOST && wmWants === 'show', 'the native app starts with every window shut')
    await overlay.boot({ game, widgets: [CAMPAIGN, { ...RUN_TIMER, wmWants }], overlayActive: true })
    if (game === 'poe1') await overlay.replayLog('client-logs/campaign-act1.txt')
    else await overlay.log([...enter('poe2', T0, 'G1_1', 'The Riverbank'), ...enter('poe2', T0 + MIN, 'G1_2', 'Clearfell')])
    await expect(overlay.dockIcon('campaign')).toBeVisible()
    const timer = overlay.widget('woke-run-timer')
    const rail = overlay.widget('menu')
    const tools = overlay.page.locator('[data-w-popup]:has([data-launcher-foot])').getByRole('button', { name: /Run timer$/ }).last()
    for (let i = 0; i < 2; i++) {
      if (from === 'the rail') {
        await rail.getByRole('button', { name: 'Run timer' }).first().click()
      } else {
        await rail.getByRole('button', { name: 'All tools' }).click()
        await tools.click()
      }
      await expect(timer.getByRole('tab', { name: 'Splits' })).toBeVisible()
      await overlay.page.waitForTimeout(700)
      // All tools stays up for a tool that was open already.
      if (await tools.isVisible()) await overlay.page.mouse.click(1700, 900)
      await expect(tools).toBeHidden()
      await timer.getByRole('button', { name: 'Hide', exact: true }).first().click()
      await expect(timer.getByRole('tab', { name: 'Splits' })).toBeHidden()
      // Opened by hand, it's shut again: an open one has its icon on the rail.
      await expect(rail.getByRole('button', { name: 'Run timer' })).toHaveCount(wmWants === 'show' ? 1 : 0)
    }
  })
}

const HIDEOUT = { poe1: ['HideoutLuxurious', 'Luxurious Hideout'], poe2: ['HideoutShoreline', 'Shoreline Hideout'] } as const
for (const game of ['poe1', 'poe2'] as const) {
  for (const by of ['the campaign card', 'All tools'] as const) {
    test(`${game}: with its splits shut again, opened from ${by}, the run timer's strip is in a hideout as before`, async ({ overlay }) => {
      const before = by === 'the campaign card'
      test.skip(!!process.env.WOKE_NATIVE_HOST && before, 'the native app starts with every window shut')
      await overlay.boot({ game, widgets: [CAMPAIGN, { ...RUN_TIMER, wmWants: before ? 'show' : 'hide' }], overlayActive: true })
      const zones = OLD[game].zones
      const go = (n: number, [id, name]: readonly string[]) => overlay.log(enter(game, T0 + n * MIN, id, name))
      await go(0, zones[0])
      await go(1, zones[2])
      const icon = overlay.dockIcon('campaign')
      await expect(icon).toBeVisible()
      const timer = overlay.widget('woke-run-timer')
      const strip = timer.locator('[data-w-strip]')
      const splits = timer.getByRole('tab', { name: 'Splits' })
      for (let n = 2; n < 6; n += 2) {
        if (before) {
          await overlay.hoverDockIcon('campaign')
          await icon.locator('[data-run-open="history"]').click()
        } else {
          await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
          await overlay.page.locator('[data-w-popup]:has([data-launcher-foot])').getByRole('button', { name: /Run timer$/ }).last().click()
        }
        await expect(splits).toBeVisible()
        await overlay.page.waitForTimeout(700)
        await timer.getByRole('button', { name: 'Hide', exact: true }).first().click()
        await expect(splits).toBeHidden()
        await go(n, HIDEOUT[game])
        await expect(icon).toBeHidden()
        if (before) await expect(strip).toBeVisible()
        else await overlay.page.waitForTimeout(500)
        await expect(strip).toBeVisible({ visible: before })
        await expect(splits).toBeHidden()
        await go(n + 1, zones[2])
        await expect(icon).toBeVisible()
        await expect(strip).toBeHidden()
        await expect(splits).toBeHidden()
      }
    })
  }
}

test('PoE 1: no run going, the card shows your best and Runs', async ({ overlay }) => {
  await overlay.boot({ widgets: [CAMPAIGN, { ...RUN_TIMER, history: [finished(T0, POE1_ACTS, false)] }], overlayActive: true })
  await overlay.replayLog('client-logs/campaign-act1.txt')
  await overlay.hoverDockIcon('campaign')
  const idle = overlay.dockIcon('campaign').getByTestId('campaign-run-idle')
  await expect(idle).toContainText('No run going')
  await expect(idle).toContainText('5:00:00')
  await overlay.snap('poe1 campaign card no run')
  await idle.locator('[data-run-open="history"]').click()
  await expect(overlay.widget('woke-run-timer').getByRole('tab', { name: /Past runs/ })).toHaveAttribute('aria-selected', 'true')
})

test('PoE 2: no run yet, the card says where the timer starts', async ({ overlay }) => {
  const poe2 = {
    step: 0,
    route: { leagueStart: true, library: true, bandit: 'kill' },
    craftsFolded: true,
    state: { zone: 'Clearfell', areaId: 'G1_2', areaLevel: 2, act: 1, charName: '', className: '', level: 3, updatedAt: 0, gemsGot: [], stepStarts: {} }
  }
  await overlay.boot({ game: 'poe2', widgets: [{ ...CAMPAIGN, poe2 }, RUN_TIMER], overlayActive: true })
  const icon = overlay.dockIcon('campaign')
  await expect(icon).toBeVisible()
  await overlay.hoverDockIcon('campaign')
  const idle = icon.getByTestId('campaign-run-idle')
  await expect(idle).toContainText('No run yet')
  await expect(idle).toContainText('Starts in The Riverbank')
  await overlay.snap('poe2 campaign card no run')
  await idle.locator('[data-run-open="history"]').click()
  await expect(overlay.widget('woke-run-timer').getByRole('tab', { name: /Past runs/ })).toHaveAttribute('aria-selected', 'true')
})

// "Orb of Transmutation" in a step had no tooltip. PoE 1's guide names quest
// items only, which have none.
test('PoE 2: an item named in a step of the guide has its tooltip', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', widgets: [CAMPAIGN], overlayActive: true })
  await overlay.log([
    ...enter('poe2', T0, 'G1_1', 'The Riverbank'), ...enter('poe2', T0 + MIN, 'G1_town', 'Clearfell Encampment'),
    ...enter('poe2', T0 + 2 * MIN, 'G1_2', 'Clearfell'), ...enter('poe2', T0 + 3 * MIN, 'G1_4', 'The Grelwood')
  ])
  await overlay.hoverDockIcon('campaign')
  const item = overlay.dockIcon('campaign').locator('[data-item-tip]', { hasText: 'Orb of Transmutation' }).first()
  await expect(item).toBeVisible()
  await item.hover()
  await expect(overlay.page.locator('[role="tooltip"]').filter({ hasText: 'Orb of Transmutation' }).first()).toBeVisible()
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the Town switch leaves town time out of the splits and PB`, async ({ overlay }) => {
    const acts = game === 'poe1' ? POE1_ACTS : POE2_ACTS
    const best = finished(T0, acts, true)
    const old = finished(T0 + 1, acts, false)
    const runs = { run: null, history: [best, old], compareTo: null, lastLogAt: T0, timelineTrash: [] }
    await overlay.boot({ game, widgets: [{ ...RUN_TIMER, expanded: true, ...(game === 'poe1' ? runs : { poe2: runs }) }], overlayActive: true })
    const timer = overlay.widget('woke-run-timer')
    const chips = timer.getByTestId('run-timer-leave')
    const full = acts.length * 30
    const clock = (m: number) => `${Math.floor(m / 60)}:${String(m % 60).padStart(2, '0')}:00`
    await expect(timer).toContainText(`PB ${clock(full)}`)
    await chips.locator('[data-leave="town"]').click()
    // Town (5 min an act) comes off the stamped run; the old one keeps it, marked ~.
    await expect(timer).toContainText(`PB ${clock(full - acts.length * 5)}`)
    await overlay.snap(`${game} splits tab town switch off`)
    await timer.getByRole('tab', { name: /Past runs/ }).click()
    await expect(timer).toContainText(`~${clock(full)}`)
    await overlay.snap(`${game} splits without town`)
    await expect.poll(() => {
      const w = overlay.savedWidget('woke-run-timer')
      return game === 'poe1' ? w?.skipTown : w?.poe2?.skipTown
    }).toBe(true)
  })
}

// A run timed before town time was kept, with its zones in Client.txt: 3-8
// minutes in town in a 20 minute, two-act run.
const stamp = (t: number) => {
  const d = new Date(t)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} 1 abc`
}
// PoE 2 names the zone in a SCENE line, PoE 1 in "You have entered".
const enter = (game: 'poe1' | 'poe2', t: number, id: string, name: string) => [
  `${stamp(t)} [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`,
  game === 'poe2' ? `${stamp(t + 1000)} [INFO Client 1] [SCENE] Set Source [${name}]` : `${stamp(t + 1000)} [INFO Client 1] : You have entered ${name}.`
]
const OLD = {
  poe1: { acts: [1, 2], zones: [['1_1_1', 'The Twilight Strand'], ['1_1_town', "Lioneye's Watch"], ['1_1_2', 'The Coast'], ['1_2_1', 'The Southern Forest']] },
  poe2: { acts: [1, 2], zones: [['G1_1', 'The Riverbank'], ['G1_town', 'Clearfell Encampment'], ['G1_2', 'Clearfell'], ['G2_1', 'Vastiri Outskirts']] }
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the Town switch reaches Timeline and fills in runs timed before it`, async ({ overlay }) => {
    const t0 = T0 + (game === 'poe1' ? 101 : 202) // own ids: tests in a worker share the timeline folder
    const old = {
      ...finished(t0, OLD[game].acts, false),
      startedAt: t0,
      elapsedMs: 20 * MIN,
      splits: [{ act: 1, totalMs: 10 * MIN, level: null }, { act: 2, totalMs: 20 * MIN, level: null }],
      act: 2,
      endedAt: t0 + 20 * MIN
    }
    const z = OLD[game].zones
    const store = { run: null, history: [old], compareTo: null, lastLogAt: t0 + 60 * MIN, timelineTrash: [] }
    await overlay.boot({
      game,
      widgets: [{ ...RUN_TIMER, expanded: true, ...(game === 'poe1' ? store : { poe2: store }) }],
      overlayActive: true,
      logBefore: [
        ...enter(game, t0, z[0][0], z[0][1]), ...enter(game, t0 + 3 * MIN, z[1][0], z[1][1]),
        ...enter(game, t0 + 8 * MIN, z[2][0], z[2][1]), ...enter(game, t0 + 10 * MIN, z[3][0], z[3][1])
      ]
    })
    const panel = overlay.widget('woke-run-timer')
    await panel.getByText('Past runs').click()
    await panel.locator('.w-row', { hasText: 'whekq' }).first().click()
    await expect(panel).toContainText(z[1][1])
    await expect(panel.locator('[data-review-total]')).toHaveText('20:00')
    // Town off: out of the run time, act times and zone list, here too.
    const chips = panel.getByTestId('run-timer-leave')
    await chips.locator('[data-leave="town"]').click()
    await expect(chips.locator('[data-leave="town"]')).toHaveAttribute('aria-pressed', 'false')
    await expect(panel.locator('[data-review-total]')).toHaveText('15:00')
    await expect(panel.locator('.w-row', { hasText: 'Act 1' }).first()).toContainText('5:00')
    await expect(panel.locator('.w-row', { hasText: z[1][1] })).toHaveCount(0)
    await overlay.snap(`${game} timeline town switch off`)
    // On Splits: the run got its town time from that timeline (saved when it
    // was rebuilt), so the Splits switch cuts it too. Rebuilt: an estimate, said so.
    await panel.getByRole('tab', { name: 'Splits' }).click()
    const st = () => { const w = overlay.savedWidget('woke-run-timer'); return game === 'poe1' ? w : w?.poe2 }
    await expect.poll(() => st()?.history?.[0]?.splits?.map((x: { townMs?: number }) => x.townMs), { timeout: 15_000 }).toEqual([5 * MIN, 5 * MIN])
    await expect(panel.getByTestId('run-timer-leave-note')).toContainText('estimate')
    expect(st()?.history?.[0]?.awayEstimated).toBe(true)
  })
}

// The strip and its splits window are two things: no window frame around both,
// whose title plaque covered the strip.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: without the campaign tracker, only the splits window has a frame`, async ({ overlay }) => {
    await overlay.boot({ game, overlayActive: true, widgets: [{ ...RUN_TIMER, expanded: true }] })
    const timer = overlay.widget('woke-run-timer')
    await expect(timer.getByTestId('run-timer-idle')).toBeVisible()
    await expect(timer.locator('[data-w-panel]')).toHaveCount(1)
    await expect(timer.locator('[data-w-panel] [data-testid="run-timer-idle"]')).toHaveCount(0)
  })
  // It still follows Settings' panel size and the hide-all key, as panels do.
  test(`${game}: the strip follows the panel size and the hide-all key`, async ({ overlay }) => {
    await overlay.boot({ game, overlayActive: true, widgets: [RUN_TIMER], patch: c => { c.woke.hideAllHotkey = 'Alt + H' } })
    const strip = overlay.widget('woke-run-timer').locator('[data-w-strip]')
    await expect(strip).toBeVisible()
    await overlay.page.evaluate(() => document.documentElement.style.setProperty('--w-ui-scale', '1.4'))
    await expect(strip).toHaveCSS('zoom', '1.4')
    // The key works over the game, the strip shows only with the overlay open.
    // The native app draws the note itself (crates/app overlay/marks.rs): the page then has none.
    const note = overlay.page.getByText('Toolkit panels hidden')
    const noted = () => process.env.WOKE_NATIVE_HOST ? expect(note).toHaveCount(0) : expect(note).toBeVisible()
    const pressOverGame = async () => {
      overlay.app.focusGame(true)
      await expect(strip).toBeHidden()
      await overlay.pressHotkey('Alt + H')
    }
    await pressOverGame()
    await noted()
    await overlay.pressHotkey(overlay.config.overlayKey)
    await noted()
    await expect(strip).toBeHidden()
    await pressOverGame()
    await expect(note).toBeHidden()
    await overlay.pressHotkey(overlay.config.overlayKey)
    await expect(strip).toBeVisible()
  })
}
