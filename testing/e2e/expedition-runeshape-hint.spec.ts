// PoE 2's Expedition dock card tells you Expedition Solver's scan key, in the
// map where the card lives, until you close it. PoE 1's card has no such line.
import { test, expect } from './harness'
import { poe2League } from './poe2-world'

// Expedition Solver's widget with this scan key, set up already (a fresh one
// would take its default key on mount).
const scanKey = (key: string | null) => (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  poe2League(config)
  const w = config.widgets.find((w: { wmType: string }) => w.wmType === 'woke-runeshape-scan')
  const keys = { wmFlags: [], keysQV: true, keysQ1: true, hotkey: null, scanHotkey: key }
  if (w) Object.assign(w, keys)
  else config.widgets.push({ wmId: 900, wmType: 'woke-runeshape-scan', wmTitle: '', wmWants: 'hide', wmZorder: null, carryHotkey: null, resetHotkey: null, ...keys })
}
const area = (id: string) => `2026/12/18 20:49:09 18884906 1186a8a3 [DEBUG Client 34092] Generating level 80 area "${id}" with seed 666232010`
const SLOW = { timeout: 20_000 }
// The read key's test leaves main's scan running, which the next file's would find on.
test.use({ ownApp: 'expedition-hint' })
const TIP = /On the Runeshape Combinations panel, press/

test('PoE 2 Expedition card: the scan key tip, gone for good with ×', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: scanKey('Alt + Q'), tips: true, widgets: [{ wmType: 'woke-mechanics' }] })
  await overlay.log([area('ExpeditionSubArea_Forest')])
  await expect(overlay.dockIcon('mechanics')).toBeVisible(SLOW)
  const tip = overlay.page.locator('[data-hint="expedition-runeshape-key"]')
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(tip).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await expect(tip).toContainText(TIP)
  await expect(tip).toContainText('Q')
  await overlay.snap('poe2 expedition card, scan key tip')
  await tip.getByRole('button', { name: 'Close tip' }).click()
  await expect(tip).toHaveCount(0)
  await overlay.moveMouse(300, 500)
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(overlay.page.getByText('Logbooks and sagas')).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await expect(tip).toHaveCount(0)
})

test('PoE 2 Expedition card: pressing the read key retires the tip', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: scanKey('Alt + Q'), tips: true, widgets: [{ wmType: 'woke-mechanics' }] })
  await overlay.log([area('ExpeditionSubArea_Forest')])
  const tip = overlay.page.locator('[data-hint="expedition-runeshape-key"]')
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(tip).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await overlay.moveMouse(300, 500)
  await overlay.pressHotkey('Alt + Q')
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(overlay.page.getByText('Logbooks and sagas')).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await expect(tip).toHaveCount(0)
})

test('PoE 2 Expedition card: no tip without a scan key', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: scanKey(null), tips: true, widgets: [{ wmType: 'woke-mechanics' }] })
  await overlay.log([area('ExpeditionSubArea_Forest')])
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(overlay.page.getByText('Logbooks and sagas')).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await expect(overlay.page.getByText(TIP)).toHaveCount(0)
})

test('PoE 1 Expedition card: no Runeshape tip', async ({ overlay }) => {
  await overlay.boot({ patch: scanKey('Alt + Q'), tips: true, widgets: [{ wmType: 'woke-mechanics' }] })
  await overlay.log([area('ExpeditionBattlegroundGraves')])
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(overlay.page.getByText(/Refresh currency/)).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await expect(overlay.page.getByText(TIP)).toHaveCount(0)
})
