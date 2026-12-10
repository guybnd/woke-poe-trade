// PoE 2's loot filter in a new league's first days: the League start chip
// (league-start2.ts, PoE 1's pick A ported) in the editor and on the dock
// card, and a click turning it off for the league. PoE 1's mode is covered by
// renderer/test/woke/filter-league-start.test.ts.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { openEditor } from './loot-filter-kit'

const VERSION = '0.10.4'
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const LEAGUE = 'Conquerors of Wraeclast'
// A day after 1.0's start (POE2_LEAGUE_STARTS): two days left.
const NOW = new Date(Date.UTC(2026, 11, 12, 19, 30))

function seedNeverSink2 (userData: string) {
  const text = fs.readFileSync(path.join(FIXTURES, 'filters/neversink2-regular-trimmed.filter'), 'utf8')
  const dir = path.join(userData, 'woke', 'neversink-poe2', VERSION, 'DEFAULT')
  fs.mkdirSync(dir, { recursive: true })
  fs.mkdirSync(path.join(userData, 'Documents', 'My Games', 'Path of Exile 2'), { recursive: true })
  for (const l of LEVELS) fs.writeFileSync(path.join(dir, `${l}.filter`), text.replace('# TYPE:     1-REGULAR', `# TYPE:     ${l}`))
}

const widget = () => ({
  wmType: 'woke-loot-filter',
  wmFlags: ['invisible-on-blur'],
  sampleHotkey: 'Alt + F',
  editorHotkey: 'Alt + Shift + F',
  poe2Loot: { ns: { version: VERSION, style: '', level: 4, latest: VERSION, checkedAt: NOW.getTime() } }
})

test('PoE 2 editor: League start chip in a new league, off for the league on a click', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await overlay.page.clock.install({ time: NOW })
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({
    game: 'poe2',
    widgets: [widget()],
    patch: (config) => {
      config.woke = { ...(config.woke ?? {}), poe2: { ...(config.woke?.poe2 ?? {}), leagueId: LEAGUE, leagues: { list: [LEAGUE, 'Standard'], known: [LEAGUE, 'Standard'] } } }
    }
  })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const editor = page.locator('[data-loot2-editor]')
  const chip = editor.locator('[data-loot2-league-start]')
  await expect(chip).toHaveText(/League start · 2d/)
  await expect(chip).toHaveAttribute('title', /show at your Strictness/)

  await chip.click()
  await expect(chip).toHaveCount(0)
  await expect(page.getByText('League start mode off for this league')).toBeVisible()
})
