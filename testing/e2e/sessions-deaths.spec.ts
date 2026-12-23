// Deaths in the Sessions window: a mark on the map's row in Map history, and
// under it each death and the map's mods. Saved for the next start.
import fs from 'fs'
import path from 'path'
import { test, expect, haveOcr, openWindow } from './harness'
import type { FakeApp, Overlay } from './harness'
import { enter as poe2Enter, info as poe2Info, poe2Item, poe2League, routePoe2 } from './poe2-world'

// It counts maps and deaths, so none another file's tests ran on the same fake app.
test.use({ ownApp: true })

const stamp = (d = new Date()) => {
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}
const area = (id: string, seed: string, level = 83, at?: Date) =>
  `${stamp(at)} 18884906 1186a8a3 [DEBUG Client 34092] Generating level ${level} area "${id}" with seed ${seed}`
const info = (text: string, at?: Date) => `${stamp(at)} 18887484 cffb065b [INFO Client 34092] ${text}`
const hideout = () => [area('HideoutArenaSearingExarch', '1', 60), info(': You have entered Searing Hideout.')]

const SLOW = { timeout: 20_000 }
const TYPE = 'woke-session-analytics'
const soon = (s: number) => new Date(Date.now() + s * 1000)
const midnight = () => new Date().getHours() === 23 && new Date().getMinutes() > 50

function clear (fakeApp: FakeApp) {
  for (const dir of ['woke-death-recap', 'woke-death-recap-poe2', 'woke-docs']) fs.rmSync(path.join(fakeApp.opts.userData, dir), { recursive: true, force: true })
}
// The tool is lazy-loaded and only hears map checks once mounted; under CI load
// the check could land before it, so wait for its chunk first.
async function recording (overlay: Overlay, resource = 'WidgetSessionAnalytics') {
  await expect.poll(() => overlay.page.evaluate(r => performance.getEntriesByType('resource').some(e => e.name.includes(r)), resource), SLOW).toBe(true)
  await overlay.page.waitForTimeout(300)
}
const deaths = (fakeApp: FakeApp, dir: string) => {
  const file = path.join(fakeApp.opts.userData, dir, 'deaths.json')
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : { deaths: [], runs: [] }
}

test("a death marks its map's row, with the checked map's mods under it", async ({ overlay, fakeApp }) => {
  test.skip(midnight(), 'too close to midnight')
  clear(fakeApp)
  await overlay.boot({ patch: openWindow(TYPE), widgets: [{ wmType: 'woke-map-mods' }] })
  await overlay.log(hideout())
  await recording(overlay)

  await overlay.copyItem('items/map-rare-t16-deadly.txt', 'Alt + M')
  await expect(overlay.page.locator('body')).toContainText('Cemetery')
  // The map check took focus; back to playing, where the dock shows.
  overlay.app.focusGame(true)
  await overlay.page.waitForTimeout(300)
  await overlay.log([
    area('MapWorldsCemetery', '42'),
    info(': You have entered Cemetery.'),
    info('The Maven: Show me.', soon(95)),
    info(': luminyahu has been slain.', soon(97)),
    info(': luminyahu has been slain.', soon(180)),
    // A second map nobody checked, a third without a death, and a fourth that saves it.
    area('HideoutArenaSearingExarch', '1', 60, soon(200)),
    area('MapWorldsBeach', '43', 83, soon(210)),
    info(': You have entered Beach.', soon(211)),
    info(': luminyahu has been slain.', soon(260)),
    area('HideoutArenaSearingExarch', '1', 60, soon(270)),
    area('MapWorldsStrand', '44', 83, soon(280)),
    info(': You have entered Strand.', soon(281)),
    area('HideoutArenaSearingExarch', '1', 60, soon(400)),
    area('MapWorldsStrand', '45', 83, soon(410)),
    info(': You have entered Strand.', soon(411)),
    area('HideoutArenaSearingExarch', '1', 60, soon(420))
  ])

  await overlay.pressHotkey(overlay.config.overlayKey)
  const panel = overlay.widget(TYPE)
  await panel.getByRole('tab', { name: 'Map history' }).click()
  const rows = panel.locator('[data-map-row]')
  await expect(rows).toHaveCount(3, SLOW)
  await expect(panel.locator('[data-history-summary] [data-cell="deaths"]')).toContainText('3 in 2')
  const row = (name: string) => rows.filter({ hasText: name })
  await expect(row('Cemetery').locator('[data-history-deaths]')).toHaveText(/2/)
  await expect(row('Beach').locator('[data-history-deaths]')).toHaveText(/1/)
  await expect(row('Strand').locator('[data-history-deaths]')).toHaveText('')

  // The mods, and how each death went.
  await row('Cemetery').click()
  const box = panel.locator('[data-map-deaths]')
  await expect(box.locator('[data-map-death]')).toHaveCount(2)
  await expect(box.locator('[data-map-death]').first()).toContainText('1st death')
  await expect(box.locator('[data-map-death]').first()).toContainText('The Maven')
  await expect(box.locator('[data-map-death]').nth(1)).toContainText('2nd death')
  await expect(box).toContainText('Exact')
  await expect(box.locator('[data-death-mod]', { hasText: 'Players cannot Regenerate Life, Mana or Energy Shield' })).toBeVisible()
  // Off the row, whose tooltip covers the mods.
  await overlay.page.mouse.move(1700, 1060)
  await expect(overlay.page.getByRole('tooltip')).toHaveCount(0)
  await overlay.snap('sessions-deaths')

  // A map with no known mods says how to have them next time.
  await row('Beach').click()
  await expect(box).toHaveCount(1)
  await expect(box).toContainText('Unknown')
  const cues = box.locator('[data-death-cues]')
  await expect(cues).toContainText('Mod list open')
  await expect(cues.locator('kbd')).toHaveText(['Alt', 'M'])
  // A second click folds it; a map without a death has nothing to unfold.
  await row('Beach').click()
  await expect(box).toHaveCount(0)
  await row('Strand').click()
  await expect(box).toHaveCount(0)

  // Only the maps with a death.
  await panel.locator('[data-history-filter]').click()
  await overlay.page.getByRole('menu').getByText(/a death \(2\)/).click()
  await expect(rows).toHaveCount(2)

  // Saved for the next start.
  await expect.poll(() => deaths(fakeApp, 'woke-death-recap').deaths.length, SLOW).toBe(3)
  expect(deaths(fakeApp, 'woke-death-recap').runs).toHaveLength(1)
  expect(deaths(fakeApp, 'woke-death-recap').runs[0]).toMatchObject({ key: 'MapWorldsCemetery:42', match: 'exact', tier: 16 })
})

test("Death recap's and Session story's saved files from before show in Sessions", async ({ overlay, fakeApp }) => {
  test.skip(midnight(), 'too close to midnight')
  clear(fakeApp)
  const userData = fakeApp.opts.userData
  const put = (file: string, value: unknown) => {
    fs.mkdirSync(path.dirname(path.join(userData, file)), { recursive: true })
    fs.writeFileSync(path.join(userData, file), JSON.stringify(value))
  }
  const at = new Date()
  at.setHours(0, 1, 0, 0)
  const start = at.getTime()
  const day = `${at.getFullYear()}-${String(at.getMonth() + 1).padStart(2, '0')}-${String(at.getDate()).padStart(2, '0')}`
  put(`woke-docs/map-history/${day}.json`, [{ key: 'MapWorldsAtoll:9', name: 'Atoll', areaLevel: 83, enteredAt: start, leftAt: start + 240_000, mapMs: 240_000, deaths: 1, npcs: ['Niko'], char: 'whekq', className: 'Gladiator', charLevel: 95, levelsGained: 0 },
    // A logbook run: a row of its own, but no map to the death log (no run key).
    { key: 'ExpeditionLogBook_Tundra:5', name: 'Frigid Bluffs', areaLevel: 83, enteredAt: start + 300_000, leftAt: start + 500_000, mapMs: 200_000, deaths: 1, npcs: [], char: 'whekq', className: 'Gladiator', charLevel: 95, levelsGained: 0 }])
  const death = { character: 'whekq', level: 83, nth: 1, sinceEnterMs: 60_000, returned: false, voice: null }
  put('woke-death-recap/deaths.json', {
    deaths: [
      { ...death, id: 'c', at: start + 400_000, areaId: 'ExpeditionLogBook_Tundra', key: 'ExpeditionLogBook_Tundra:5', runKey: null, name: 'Frigid Bluffs' },
      { ...death, id: 'b', at: start + 120_000, areaId: '1_1_2', key: '1_1_2:3', runKey: null, name: 'The Tidal Island', level: 3 },
      { ...death, id: 'a', at: start + 60_000, areaId: 'MapWorldsAtoll', key: 'MapWorldsAtoll:9', runKey: 'MapWorldsAtoll:9', name: 'Atoll' }
    ],
    runs: [{ key: 'MapWorldsAtoll:9', name: 'Atoll', level: 83, at: start, tier: 16, match: 'exact', checkedAt: start - 5000, mods: [{ matcher: 'Players cannot Regenerate Life, Mana or Energy Shield' }], unknown: [] }]
  })
  await overlay.boot()
  // The icon shows once a session is going, and opens the window at Map history.
  const icon = overlay.dockIcon('session-analytics')
  await expect(icon).toHaveCount(0)
  await overlay.log([...hideout(), area('MapWorldsStrand', '5'), info(': You have entered Strand.')])
  await expect(icon).toBeVisible(SLOW)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await icon.click()
  const panel = overlay.widget(TYPE)
  await panel.getByRole('tab', { name: 'Map history' }).click()
  await expect(panel.locator('[data-map-row]')).toHaveCount(2, SLOW)
  // A death outside any listed run has a row of its own.
  await expect(panel.locator('[data-death-row]')).toHaveCount(1)
  await expect(panel.locator('[data-death-row]')).toContainText('The Tidal Island')
  await panel.locator('[data-map-row]').filter({ hasText: 'Frigid Bluffs' }).click()
  await expect(panel.locator('[data-map-deaths] [data-map-death]')).toHaveCount(1)
  await panel.locator('[data-map-row]').filter({ hasText: 'Atoll' }).click()
  await expect(panel.locator('[data-map-deaths] [data-death-mod]')).toHaveCount(1)
})

test("reads the game's mod list on entering a map, with no check", async ({ overlay, fakeApp }) => {
  test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
  clear(fakeApp)
  await overlay.boot({ patch: openWindow(TYPE), widgets: [{ wmType: 'woke-map-mods' }] })
  await recording(overlay)
  await overlay.showScreen('screens/area-mods-real-1.png')
  await overlay.log([area('MapWorldsJungleValley', '77'), info(': You have entered Jungle Valley.')])

  const runs = () => deaths(fakeApp, 'woke-death-recap').runs
  await expect.poll(runs, SLOW).toHaveLength(1)
  expect(runs()[0]).toMatchObject({ key: 'MapWorldsJungleValley:77', match: 'screen', unknown: [] })
  expect(runs()[0].mods).toContainEqual({ matcher: 'Monsters deal #% extra Physical Damage as Lightning', roll: 137 })
  expect(runs()[0].mods).toHaveLength(8)

  // The map you're still in has no row yet: its death has.
  await overlay.log([info(': luminyahu has been slain.')])
  await overlay.pressHotkey(overlay.config.overlayKey)
  const panel = overlay.widget(TYPE)
  await panel.getByRole('tab', { name: 'Map history' }).click()
  await panel.locator('[data-death-row]').click(SLOW)
  const box = panel.locator('[data-map-deaths]')
  await expect(box).toContainText('From screen')
  await expect(box).toContainText('Players are Cursed with Elemental Weakness')
})

test("PoE 2: a death marks its map's row, with the checked waystone's mods", async ({ overlay, fakeApp }) => {
  test.skip(midnight(), 'too close to midnight')
  clear(fakeApp)
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: c => { poe2League(c); openWindow(TYPE)(c) }, widgets: [{ wmType: 'woke-map-mods' }] })
  await overlay.log(poe2Enter('HideoutFelled', 'Felled Hideout', 65, 1))
  await recording(overlay)
  // PoE 2's area rules (tiers, which areas are maps) load from the area table.
  await recording(overlay, 'poe2/areas.json')
  // The waystone checked with Alt+M: tier 15, so a level 79 map.
  await overlay.copyItem(poe2Item('RareWaystoneT15Corrupted'), 'Alt + M')
  // Its card is up, not just in the page: that text is there before it opens.
  await expect(overlay.widget('woke-map-check').getByRole('button', { name: 'Close', exact: true })).toBeVisible(SLOW)
  await expect(overlay.page.locator('body')).toContainText('more Monster Life', SLOW)
  overlay.app.focusGame(true)
  await overlay.page.waitForTimeout(300)
  await overlay.log([
    ...poe2Enter('MapCrypt', 'Crypt', 79, 42, soon(1)),
    poe2Info(': Exile_one has been slain.', soon(60)),
    ...poe2Enter('HideoutFelled', 'Felled Hideout', 65, 1, soon(70)),
    ...poe2Enter('MapBluff', 'Bluff', 78, 43, soon(80)),
    ...poe2Enter('HideoutFelled', 'Felled Hideout', 65, 1, soon(300)),
    ...poe2Enter('MapCrypt', 'Crypt', 79, 44, soon(310)),
    ...poe2Enter('HideoutFelled', 'Felled Hideout', 65, 1, soon(320))
  ])
  await overlay.pressHotkey(overlay.config.overlayKey)
  const panel = overlay.widget(TYPE)
  await panel.getByRole('tab', { name: 'Map history' }).click()
  const rows = panel.locator('[data-map-row]')
  await expect(rows).toHaveCount(2, SLOW)
  const crypt = rows.filter({ hasText: 'Crypt' })
  await expect(crypt).toContainText('T15')
  await expect(crypt.locator('[data-history-deaths]')).toHaveText(/1/)
  await crypt.click()
  const box = panel.locator('[data-map-deaths]')
  await expect(box).toContainText('1st death')
  // A waystone never names its map: matched by tier, so "Likely".
  await expect(box).toContainText(/likely/i)
  await expect(box.locator('[data-death-mod]', { hasText: 'more Monster Life' })).toBeVisible()
  // Off the row, whose tooltip covers the mods.
  await overlay.page.mouse.move(1700, 1060)
  await expect(overlay.page.getByRole('tooltip')).toHaveCount(0)
  await overlay.snap('poe2-sessions-deaths')

  // Saved in PoE 2's own folder.
  await expect.poll(() => deaths(fakeApp, 'woke-death-recap-poe2').deaths.length, SLOW).toBe(1)
  expect(deaths(fakeApp, 'woke-death-recap-poe2').runs.at(-1)).toMatchObject({ key: 'MapCrypt:42', match: 'likely' })
})
