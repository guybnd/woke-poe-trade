// PoE 2's loot filter editor: the Charms page (flasks and charms per base,
// and a quality rule) and the Always on page (WOKEPOET-864), on NeverSink's
// PoE 2 filter from the app's cache and the app's PoE 2 item data. PoE 1's
// Flasks and Always on pages are covered by the loot filter specs.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { openEditor } from './loot-filter-kit'

const VERSION = '0.10.4'
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']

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
  poe2Loot: { ns: { version: VERSION, style: '', level: 1, latest: VERSION, checkedAt: Date.now() } }
})

test('PoE 2 editor: Charms picks and the Always on page', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [widget()] })
  await openEditor(overlay, fakeApp)
  const editor = overlay.page.locator('[data-loot2-editor]')
  await expect(editor.locator('[data-loot2-class="currency"]')).toHaveAttribute('aria-pressed', 'true')

  // Charms: every flask and charm base from PoE 2's item data.
  await editor.locator('[data-loot2-class="charms"]').click()
  const charms = editor.locator('[data-loot2-charms]')
  await expect(charms.locator('[data-loot2-charm-group="Charms"] [data-loot2-charm]').first()).toBeVisible()
  await expect(charms.locator('[data-loot2-charm-group="Life Flasks"]')).toBeVisible()
  await charms.locator('[data-loot2-charm-pick="Ruby Charm"]').getByRole('button', { name: 'Hide', exact: true }).click()
  await charms.locator('[data-loot2-charm-quality]').getByRole('button', { name: '20%', exact: true }).click()
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('2 changes of yours')
  // The row now reads hidden by this page.
  await expect(charms.locator('[data-loot2-charm="Ruby Charm"] [aria-label="White: hidden"]')).toBeVisible()
  await overlay.snap('poe2 loot filter, charms page')

  // Always on: NeverSink's always-shown steps, and yours.
  await editor.locator('[data-loot2-class="always"]').click()
  const always = editor.locator('[data-loot2-always]')
  await expect(always.locator('[data-loot2-always-row]').first()).toBeVisible()
  await always.locator('[data-loot2-always-tab="hidden"]').click()
  await expect(always.locator('[data-loot2-always-row="charm|Ruby Charm"]')).toBeVisible()
  await overlay.snap('poe2 loot filter, always on')
  await always.locator('[data-loot2-always-mine]').click()
  await always.locator('[data-loot2-always-row="charm|Ruby Charm"] [data-loot2-always-reset]').click()
  await expect(always.locator('[data-loot2-always-row="charm|Ruby Charm"]')).toHaveCount(0)
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('1 change of yours')
  await always.locator('[data-loot2-always-tab="shown"]').click()
  await expect(always.locator('[data-loot2-always-row="charmQuality"]')).toBeVisible()
})
