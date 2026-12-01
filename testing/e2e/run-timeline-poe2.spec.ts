// PoE 2's run timeline: the Timeline tab of the run you're on, and a past
// run rebuilt from Client.txt with its interludes in the order played.
// PoE 1's is in run-timeline.spec.ts. Lines as PoE 2 writes them
// (testing/fixtures/client-logs/poe2-lines.txt), areas from data/poe2/areas.json.
import { test, expect } from './harness'

const RUN_TIMER = {
  wmType: 'woke-run-timer',
  wmWants: 'show' as const,
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tc', x: 50, y: 1 },
  autoStart: true,
  charName: '',
  expanded: true,
  compareTo: null,
  subSplits: true,
  run: null,
  history: [] as unknown[]
}

const stamp = (t: number) => {
  const d = new Date(t)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} 1 abc`
}
const enter = (t: number, id: string, name: string) => [
  `${stamp(t)} [DEBUG Client 1] Generating level 10 area "${id}" with seed 1`,
  `${stamp(t)} [INFO Client 1] [SCENE] Set Source [(null)]`,
  `${stamp(t + 1000)} [INFO Client 1] [SCENE] Set Source [${name}]`
]
const MIN = 60_000

test("PoE 2: the run you're on has a live Timeline tab", async ({ overlay, fakeApp }) => {
  await overlay.boot({ game: 'poe2', widgets: [RUN_TIMER], overlayActive: true })
  const t0 = new Date(2026, 11, 1, 10, 0, 0).getTime()
  const lines = [
    ...enter(t0, 'G1_1', 'The Riverbank'),
    `${stamp(t0 + MIN)} [INFO Client 1] : Exile_one (Mercenary) is now level 2`,
    ...enter(t0 + 3 * MIN, 'G1_2', 'Clearfell'),
    `${stamp(t0 + 4 * MIN)} [INFO Client 1] : Exile_one has been slain.`,
    ...enter(t0 + 5 * MIN, 'G1_town', 'Clearfell Encampment'),
    ...enter(t0 + 10 * MIN, 'G2_1', 'Vastiri Outskirts')
  ]
  const timer = () => overlay.savedWidget('woke-run-timer')
  // The timer runs on the clock, not the log's stamps, and a zone falls in the
  // act whose split (whole seconds) comes after it. Act 2 must start over a
  // second after Act 1's zones arrived, or they round into Act 2 (it flaked:
  // the log is read every 450 ms, so all lines came in one or two reads).
  for (const l of lines) {
    if (l.includes('"G2_1"')) {
      await expect.poll(() => timer()?.poe2?.run?.areaId, { timeout: 15_000 }).toBe('G1_town')
      await overlay.page.waitForTimeout(1500)
    }
    fakeApp.appendClientLog([l])
    await overlay.page.waitForTimeout(40)
  }
  await expect.poll(() => timer()?.poe2?.run?.splits?.length, { timeout: 15_000 }).toBe(1)
  // PoE 1's runs stay as they were.
  expect(timer()?.run ?? null).toBeNull()
  const panel = overlay.widget('woke-run-timer')
  await panel.getByRole('tab', { name: 'Timeline' }).click()
  await expect(panel).toContainText('The Riverbank')
  await expect(panel).toContainText('Clearfell Encampment')
  await expect(panel).toContainText('Vastiri Outskirts')
  await expect(panel).toContainText('Deaths 1')
  await expect(panel.locator('.w-row .w-head-font')).toHaveText(['Act 1', 'Act 2'])
  // A zone entered while it's open shows up.
  fakeApp.appendClientLog(enter(t0 + 15 * MIN, 'G2_town', 'The Ardura Caravan'))
  await expect(panel).toContainText('The Ardura Caravan')
  await overlay.snap('poe2 current run timeline')
})

test('PoE 2: a past run is rebuilt from Client.txt, interludes in the order played', async ({ overlay }) => {
  const t0 = new Date(2026, 11, 1, 11, 0, 0).getTime()
  // Acts 1-4, then interludes 2, 1 and 3, 10 minutes each.
  const order = [1, 2, 3, 4, 22, 21, 23]
  const old = {
    // Its own id: tests in a worker share the timeline folder.
    id: t0 + 13,
    startedAt: t0,
    elapsedMs: 70 * MIN,
    runningSince: null,
    act: 23,
    zone: '',
    zoneSinceMs: 0,
    charName: 'Exile_one',
    className: 'Mercenary',
    level: 52,
    splits: order.map((act, i) => ({ act, totalMs: (i + 1) * 10 * MIN, level: null })),
    marks: [],
    finished: true,
    endedAt: t0 + 70 * MIN,
    townMs: 0,
    townSinceMs: null
  }
  await overlay.boot({
    game: 'poe2',
    widgets: [{ ...RUN_TIMER, autoStart: false, poe2: { run: null, history: [old], compareTo: null, lastLogAt: t0 + 5 * 60 * MIN, timelineTrash: [] } }],
    overlayActive: true,
    logBefore: [
      ...enter(t0, 'G1_1', 'The Riverbank'),
      `${stamp(t0 + MIN)} [INFO Client 1] : Exile_one (Mercenary) is now level 2`,
      ...enter(t0 + 10 * MIN, 'G2_1', 'Vastiri Outskirts'),
      ...enter(t0 + 20 * MIN, 'G3_1', 'Sandswept Marsh'),
      ...enter(t0 + 30 * MIN, 'G4_1_1', 'Isle of Kin'),
      ...enter(t0 + 40 * MIN, 'P2_1', 'The Khari Crossing'),
      ...enter(t0 + 50 * MIN, 'P1_1', 'Scorched Farmlands'),
      ...enter(t0 + 60 * MIN, 'P3_1', 'Ashen Forest'),
      ...enter(t0 + 70 * MIN, 'G_Endgame_Town', 'The Ziggurat Refuge')
    ]
  })
  const panel = overlay.widget('woke-run-timer')
  await panel.getByText('Past runs').click()
  await panel.locator('.w-row', { hasText: 'Exile_one' }).first().click()
  await expect(panel).toContainText('The Khari Crossing')
  await expect(panel).toContainText('rebuilt')
  await expect(panel.locator('.w-row .w-head-font')).toHaveText(['Act 1', 'Act 2', 'Act 3', 'Act 4', 'Interlude 2', 'Interlude 1', 'Interlude 3'])
  // The endgame town ends the run: not a zone of any chapter.
  await expect(panel).not.toContainText('Ziggurat')
  await expect(panel.locator('.w-row', { hasText: 'Interlude 1' }).first()).toContainText('10:00')
  await overlay.snap('poe2 run timeline review')
})
