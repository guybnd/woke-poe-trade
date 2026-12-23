// The setup window follows the game picked in it (SetupWizard.vue): its
// leagues, tools and log are that game's, whichever one the app runs for.
import fs from 'fs'
import type { Page } from '@playwright/test'
import { test, expect, type Overlay } from './harness'

type App = Overlay['app']
const POE1_LOG = 'C:\\Steam\\steamapps\\common\\Path of Exile\\logs\\Client.txt'
const POE2_LOG = 'C:\\Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt'
const POE2_LEAGUE = 'Conquerors of Wraeclast'

// No overlay answers here while setup is open, so each save waits 3 s for one
// (freshConfig), and a few can queue.
test.describe.configure({ timeout: 120_000 })
const SAVED = { timeout: 25_000 }

async function openSetup (overlay: Overlay, opts: { app: 'poe1' | 'poe2', poe1?: boolean, poe2?: boolean }) {
  const { page, app } = overlay
  await page.route('**/api/leagues**', route => route.fulfill({ json: [
    { id: 'Standard', realm: 'pc', rules: [] },
    { id: 'Covens', realm: 'pc', rules: [] },
    { id: 'Hardcore Covens', realm: 'pc', rules: [{ id: 'Hardcore' }] }
  ] }))
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: {
    result: [POE2_LEAGUE, `HC ${POE2_LEAGUE}`, 'Standard', 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id }))
  } }))
  // A new profile: no league, no tool choice.
  await overlay.boot({ firstRun: true, game: opts.app, patch: c => { delete c.leagueId; delete c.woke.poe2; delete c.woke.leagues } })
  app.setup.logs = { poe1: opts.poe1 === false ? [] : [POE1_LOG], poe2: opts.poe2 === false ? [] : [POE2_LOG] }
  // The setup window's own size (main/src/woke/setup.ts).
  await page.setViewportSize({ width: 820, height: 600 })
  await page.goto(`${app.url}#setup`)
  await page.reload()
  await expect(game(page, 'Automatic')).toBeVisible()
}

const game = (page: Page, name: string) => page.locator('[data-qa="setup-game"]').getByRole('radio', { name, exact: true })
const step = (page: Page, name: string) => page.getByRole('navigation').getByRole('button', { name: new RegExp(name) }).click()
const leagues = (page: Page, nth = 0) => page.locator('[data-league-chips]').nth(nth)
const picked = (page: Page, nth = 0) => leagues(page, nth).locator('[aria-checked="true"]')
const tool = (page: Page, name: string) => page.getByRole('switch', { name, exact: true })

async function expectPoe1 (page: Page) {
  await step(page, 'League')
  await expect(leagues(page).getByRole('radio')).toHaveText(['Standard', 'Covens', 'Hardcore Covens'])
  await expect(picked(page)).toHaveText('Covens')
  await expect(page.getByText('Game language')).toBeVisible()
  await expect(page.locator('[data-qa="setup-poe2-english"]')).toHaveCount(0)
  await step(page, 'Tools')
  await expect(tool(page, 'Atlas strategies')).toBeVisible()
  await expect(tool(page, 'Expedition Solver')).toHaveCount(0)
  await expect(page.getByRole('radio', { name: 'Everything' })).toHaveAttribute('aria-checked', 'true')
}

async function expectPoe2 (page: Page, opts = { everything: true }) {
  await step(page, 'League')
  await expect(leagues(page).getByRole('radio')).toHaveText(['Standard', POE2_LEAGUE, `HC ${POE2_LEAGUE}`])
  await expect(picked(page)).toHaveText(POE2_LEAGUE)
  await expect(page.getByText('Game language')).toHaveCount(0)
  await expect(page.locator('[data-qa="setup-poe2-english"]')).toBeVisible()
  await step(page, 'Tools')
  await expect(tool(page, 'Expedition Solver')).toBeVisible()
  await expect(tool(page, 'Atlas strategies')).toHaveCount(0)
  await expect(page.getByRole('radio', { name: 'Everything' })).toHaveAttribute('aria-checked', String(opts.everything))
}

const finish = async (page: Page, app: App) => {
  await page.getByRole('button', { name: 'Finish' }).click()
  await expect.poll(() => app.setup.finished, SAVED).not.toBeNull()
}

test('Path of Exile 2 picked while the app runs for PoE 1: every step is PoE 2\'s', async ({ overlay }) => {
  await openSetup(overlay, { app: 'poe1' })
  const { page, app } = overlay
  await game(page, 'Path of Exile 2').click()
  await expect(page.getByRole('heading', { name: 'Where is Path of Exile 2?' })).toBeVisible(SAVED)
  await expect(page.getByText(POE2_LOG)).toBeVisible(SAVED)
  await overlay.snap('setup game, PoE 2 picked')
  // The PoE 1 app keeps its own hotkeys and Client.txt meanwhile.
  app.clearReceived()
  await expectPoe2(page)
  await overlay.snap('setup tools, PoE 2 picked')
  await step(page, 'League')
  await overlay.snap('setup league, PoE 2 picked')
  await leagues(page).getByRole('radio', { name: 'Standard' }).click()
  await expect.poll(() => app.readConfig()?.woke?.poe2?.leagueId, SAVED).toBe('Standard')
  await step(page, 'Updates')
  await expect(page.getByText('Install updates automatically')).toBeVisible()
  await page.getByRole('button', { name: 'Next' }).click()
  await expect(page.getByText('Open Path of Exile 2, then')).toBeVisible()
  await expect(page.locator('[data-qa="setup-restart-note"]')).toContainText('restarts for Path of Exile 2')
  await finish(page, app)
  expect(app.setup.finished).toEqual({ game: 'poe2' })
  expect(app.readConfig().leagueId).not.toBe('Standard')
  expect(app.readConfig().woke.setupDone).toBe(true)
  expect(app.received.filter(e => e.name === 'CLIENT->MAIN::update-host-config')).toEqual([])
})

test('Path of Exile picked while the app runs for PoE 2: every step is PoE 1\'s', async ({ overlay }) => {
  await openSetup(overlay, { app: 'poe2' })
  const { page, app } = overlay
  await game(page, 'Path of Exile').click()
  await expect(page.getByText(POE1_LOG)).toBeVisible(SAVED)
  await expectPoe1(page)
  await step(page, 'Ready')
  await expect(page.getByText('Open Path of Exile, then')).toBeVisible()
  await finish(page, app)
  expect(app.setup.finished).toEqual({ game: 'poe1' })
})

test('going Back and switching game switches every step again, and keeps each game\'s league', async ({ overlay }) => {
  await openSetup(overlay, { app: 'poe1' })
  const { page, app } = overlay
  await game(page, 'Path of Exile 2').click()
  await expect(page.getByText(POE2_LOG)).toBeVisible(SAVED)
  await expectPoe2(page)
  await page.getByRole('button', { name: 'Back' }).click()
  await leagues(page).getByRole('radio', { name: `HC ${POE2_LEAGUE}` }).click()
  await page.getByRole('button', { name: 'Back' }).click()
  await game(page, 'Path of Exile').click()
  await expect(page.getByText(POE1_LOG)).toBeVisible(SAVED)
  await expectPoe1(page)
  await step(page, 'Game')
  await game(page, 'Path of Exile 2').click()
  await expect(page.getByText(POE2_LOG)).toBeVisible(SAVED)
  await step(page, 'League')
  await expect(picked(page)).toHaveText(`HC ${POE2_LEAGUE}`)
  await expect.poll(() => app.readConfig()?.leagueId, SAVED).toBe('Covens')
  // And the app that can't restart itself says what to do.
  app.setup.canRestart = false
  await page.reload()
  await step(page, 'Ready')
  await expect(page.locator('[data-qa="setup-restart-note"]')).toContainText('Quit the app and start it again')
})

for (const running of ['poe1', 'poe2'] as const) {
  test(`Automatic with both games installed (${running} running): a league for each`, async ({ overlay }) => {
    await openSetup(overlay, { app: running })
    const { page, app } = overlay
    await step(page, 'League')
    await expect(page.locator('[data-league-chips]')).toHaveCount(2)
    const [poe1, poe2] = running === 'poe1' ? [0, 1] : [1, 0]
    await expect(picked(page, poe1)).toHaveText('Covens')
    await expect(picked(page, poe2)).toHaveText(POE2_LEAGUE)
    await expect(page.getByText('Game language')).toBeVisible()
    await expect(page.locator('[data-qa="setup-poe2-english"]')).toBeVisible()
    await overlay.snap(`setup league, both games, ${running} running`)
    await leagues(page, 1).getByRole('radio', { name: 'Standard' }).click()
    const saved = () => ({ poe1: app.readConfig()?.leagueId, poe2: app.readConfig()?.woke?.poe2?.leagueId })
    await expect.poll(saved, SAVED).toEqual(running === 'poe1' ? { poe1: 'Covens', poe2: 'Standard' } : { poe1: 'Standard', poe2: POE2_LEAGUE })
    await step(page, 'Tools')
    await expect(page.locator('[data-qa="setup-tools-game"]')).toBeVisible()
    await step(page, 'Ready')
    await expect(page.locator('[data-qa="setup-restart-note"]')).toHaveCount(0)
  })
}

test('Automatic with only Path of Exile 2 installed: setup is for PoE 2', async ({ overlay }) => {
  await openSetup(overlay, { app: 'poe1', poe1: false })
  const { page, app } = overlay
  await expect(page.getByText(POE2_LOG)).toBeVisible(SAVED)
  await expect(game(page, 'Automatic')).toHaveAttribute('aria-checked', 'true')
  await expectPoe2(page)
  await step(page, 'Ready')
  await finish(page, app)
  expect(app.setup.finished).toEqual({ game: 'poe2' })
  expect(app.setup.game).toBe('auto')
})

test('a pick that could not be saved goes back, and works on the next try', async ({ overlay }) => {
  await openSetup(overlay, { app: 'poe1' })
  const { page, app } = overlay
  await step(page, 'League')
  await leagues(page).getByRole('radio', { name: 'Standard' }).click()
  await expect.poll(() => app.readConfig()?.leagueId, SAVED).toBe('Standard')
  await app.settled()
  const good = fs.readFileSync(app.configPath(), 'utf8')
  fs.writeFileSync(app.configPath(), '{ not json')
  await step(page, 'Tools')
  await tool(page, 'Market').click()
  await step(page, 'Game')
  await game(page, 'Path of Exile 2').click()
  await expect(page.getByText(/Couldn't save/)).toBeVisible(SAVED)
  await expect(game(page, 'Automatic')).toHaveAttribute('aria-checked', 'true')
  await expect(page.getByRole('heading', { name: 'Where is Path of Exile?', exact: true })).toBeVisible()
  expect(app.setup.game).toBe('auto')
  fs.writeFileSync(app.configPath(), good)
  await game(page, 'Path of Exile 2').click()
  await expect(page.getByText(POE2_LOG)).toBeVisible(SAVED)
  await expectPoe2(page, { everything: false })
  expect(app.readConfig().woke.off).toEqual(['market'])
})
