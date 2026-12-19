// Levelling tools polish (round 2 picks): the Campaign card's steps, XP chip
// and PoE 2 route error with Try again; the Run timer's idle and paused strip
// and Past runs' quit fold. PoE 1 and PoE 2.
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
const T0 = new Date(2026, 11, 1, 10, 0, 0).getTime()
function run (id: number, acts: number[], over: Record<string, unknown> = {}) {
  return {
    id,
    startedAt: T0,
    elapsedMs: acts.length * 10 * MIN + 5 * MIN,
    runningSince: null,
    act: acts.length + 1,
    zone: '',
    zoneSinceMs: 0,
    charName: 'WokeTester',
    className: 'Witch',
    level: 20,
    splits: acts.map((act, i) => ({ act, totalMs: (i + 1) * 10 * MIN, level: null })),
    marks: [],
    finished: false,
    endedAt: null,
    townMs: 0,
    townSinceMs: null,
    ...over
  }
}

test('PoE 1: steps carry a marker column, the XP chip and the run line in the strip look', async ({ overlay }) => {
  await overlay.boot({ widgets: [CAMPAIGN, { ...RUN_TIMER, autoStart: true }] })
  await overlay.replayLog('client-logs/campaign-act1.txt')
  await overlay.hoverDockIcon('campaign')
  const icon = overlay.dockIcon('campaign')
  await expect(icon).toContainText('Lv 13')
  // The square chip says the XP you get, not "+N · edge".
  await expect(icon.locator('[data-band]')).toHaveText(/Full XP|% XP|^[+−]\d+$/)
  await expect(icon).not.toContainText(' · edge')
  // Levels sit in their own column, not after the step text.
  await expect(icon).not.toContainText(' · lv ')
  await expect(icon.getByTestId('campaign-run-line')).toContainText('Run')
  await overlay.snap('campaign card markers and xp chip')
})

test('PoE 2: a route that fails to load says so, and Try again loads it', async ({ overlay, fakeApp }) => {
  let fail = true
  await overlay.page.route('**/poe2/campaign-route.json*', route => fail ? route.fulfill({ status: 503, body: '' }) : route.fallback())
  // Last seen in the Riverbank (a campaign zone): the icon stays to offer Try again.
  const poe2 = {
    step: 0,
    route: { leagueStart: true, library: true, bandit: 'kill' },
    craftsFolded: true,
    state: { zone: 'The Riverbank', areaId: 'G1_1', areaLevel: 1, act: 1, charName: '', className: '', level: 1, updatedAt: 0, gemsGot: [], stepStarts: {} }
  }
  await overlay.boot({ game: 'poe2', widgets: [{ ...CAMPAIGN, poe2 }], overlayActive: true })
  const icon = overlay.dockIcon('campaign')
  await expect(icon).toBeVisible()
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  const err = icon.getByTestId('campaign-route-error')
  await expect(err).toContainText("Couldn't load the PoE 2 route")
  await expect(icon).not.toContainText('Route finished.')
  await overlay.snap('poe2 campaign route error')

  fail = false
  await err.getByRole('button', { name: 'Try again' }).click()
  await expect(err).toHaveCount(0)
  const stamp = '2026/12/01 10:00:00 1 abc'
  fakeApp.appendClientLog([
    `${stamp} [DEBUG Client 1] Generating level 1 area "G1_1" with seed 1`,
    `${stamp} [INFO Client 1] [SCENE] Set Source [The Riverbank]`
  ])
  await expect.poll(() => overlay.savedWidget('woke-campaign')?.poe2?.state?.areaId, { timeout: 15_000 }).toBe('G1_1')
  await expect(icon).toContainText('Act 1')
})

for (const game of ['poe1', 'poe2'] as const) {
  const store = (r: unknown) => game === 'poe1' ? { run: r } : { poe2: { run: r, history: [], compareTo: null, lastLogAt: T0, timelineTrash: [] } }

  test(`${game}: the idle strip names the start zone`, async ({ overlay }) => {
    await overlay.boot({ game, widgets: [{ ...RUN_TIMER, ...store(null) }] })
    const timer = overlay.widget('woke-run-timer')
    await expect(timer.getByTestId('run-timer-idle')).toContainText(game === 'poe1' ? 'The Twilight Strand' : 'The Riverbank')
    await expect(timer).not.toContainText('Campaign timer ·')
    await overlay.snap(`${game} run timer idle strip`)
  })

  test(`${game}: a paused run gets the amber edge and no "paused" word`, async ({ overlay }) => {
    await overlay.boot({ game, widgets: [{ ...RUN_TIMER, ...store(run(T0 + 1, [1])) }] })
    const timer = overlay.widget('woke-run-timer')
    await expect(timer.locator('[data-paused]')).toBeVisible()
    await expect(timer).not.toContainText('paused')
    await overlay.snap(`${game} run timer paused strip`)
  })
}

test('PoE 2: runs quit early fold under their own heading; the cross shows on hover', async ({ overlay }) => {
  // A finished PoE 2 run (every act and interlude split) and one quit in Act 3.
  const full = run(T0 + 3, [1, 2, 3, 4, 22, 21, 23], { finished: true, act: 23, endedAt: T0 + 75 * MIN, charName: 'Finisher', level: 52 })
  const quit = run(T0 + 2, [1, 2], { finished: true, endedAt: T0 + 25 * MIN, charName: 'Quitter' })
  await overlay.boot({
    game: 'poe2',
    widgets: [{ ...RUN_TIMER, expanded: true, poe2: { run: null, history: [full, quit], compareTo: null, lastLogAt: T0, timelineTrash: [] } }],
    overlayActive: true
  })
  const panel = overlay.widget('woke-run-timer')
  await panel.getByRole('tab', { name: /Past runs/ }).click()
  await expect(panel).toContainText('Finisher')
  const head = panel.getByTestId('run-timer-quits')
  await expect(head).toContainText('Quit early (1)')
  await expect(panel).not.toContainText('Quitter')
  await head.click()
  const row = panel.locator('.w-row', { hasText: 'Quitter' })
  await expect(row).toContainText('quit in')
  const cross = row.getByRole('button', { name: /Remove run/ })
  await expect(cross).toHaveCSS('opacity', '0')
  await row.hover()
  await expect(cross).toHaveCSS('opacity', '1')
  await overlay.snap('poe2 run timer quit fold')
})

test('PoE 1: with no finished run yet, quit runs are the list itself', async ({ overlay }) => {
  const quit = run(T0 + 2, [1, 2], { finished: true, endedAt: T0 + 25 * MIN, charName: 'Quitter' })
  await overlay.boot({ widgets: [{ ...RUN_TIMER, expanded: true, history: [quit] }], overlayActive: true })
  const panel = overlay.widget('woke-run-timer')
  await panel.getByRole('tab', { name: /Past runs/ }).click()
  await expect(panel.locator('.w-row', { hasText: 'Quitter' })).toContainText('quit in Act 3')
  await expect(panel.getByTestId('run-timer-quits')).toHaveCount(0)
})
