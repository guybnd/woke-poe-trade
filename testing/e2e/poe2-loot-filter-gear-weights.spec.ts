// PoE 2's loot filter editor: the Gear ranks page and the Weights page
// (WOKEPOET-864), on NeverSink's PoE 2 filter from the app's cache and the
// app's PoE 2 item data. PoE 1's Gear and Weights pages are covered by
// the loot filter specs.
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

test('PoE 2 editor: Gear ranks and Weights with test drops', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [widget()] })
  await openEditor(overlay, fakeApp)
  const editor = overlay.page.locator('[data-loot2-editor]')
  await expect(editor.locator('[data-loot2-class="currency"]')).toHaveAttribute('aria-pressed', 'true')

  // Gear ranks: bases by slot, NeverSink's rank and yours.
  await editor.locator('[data-loot2-class="gearranks"]').click()
  const gear = editor.locator('[data-loot2-gear]')
  await gear.locator('[data-loot2-gear-class="Gloves"]').click()
  const row = gear.locator('[data-loot2-gear-row]').first()
  await expect(row).toBeVisible()
  const base = await row.getAttribute('data-loot2-gear-row')
  await row.locator('select').selectOption('1')
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('1 change of yours')
  await gear.locator('[data-loot2-gear-mine]').click()
  await expect(gear.locator('[data-loot2-gear-row]')).toHaveCount(1)
  await expect(gear.locator(`[data-loot2-gear-row="${base}"]`)).toBeVisible()
  await overlay.snap('poe2 loot filter, gear ranks')

  // 1.0's new bases NeverSink 0.10.4a doesn't rank: the estimate, marked.
  await gear.locator('[data-loot2-gear-mine]').click()
  await gear.locator('[data-loot2-gear-class="Helmets"]').click()
  await gear.locator('[data-loot2-gear-search] input, input[type="search"]').first().fill('Crown')
  const est = gear.locator('[data-loot2-gear-est="Archon Crown"]')
  await expect(est).toHaveText('T3 est.')
  await expect(est).toHaveAttribute('title', /NeverSink 2 1.0.0/)
  await expect(gear.locator('[data-loot2-gear-est="Inquisitor Crown"]')).toHaveCount(0)
  await overlay.snap('poe2 loot filter, gear ranks, 1.0 estimates')
  await gear.locator('[data-loot2-gear-search] input, input[type="search"]').first().fill('')

  // Never hide value: PoE 1's safety net control, on the Always on page.
  await editor.locator('[data-loot2-class="always"]').click()
  const net = editor.locator('[data-loot2-always] [data-safety-net]')
  await expect(net).toContainText('Always show anything worth')
  await expect(net.getByRole('spinbutton')).toHaveValue('0.1')
  await net.getByRole('spinbutton').fill('0.5')
  await net.getByRole('spinbutton').blur()
  await expect(net.getByRole('spinbutton')).toHaveValue('0.5')
  await overlay.snap('poe2 loot filter, always on, safety net')
  await net.getByText('Always show anything worth').click()
  await expect(net).toContainText('off')

  // Weights: off until switched on; test drops on the ground.
  await editor.locator('[data-loot2-class="weights"]').click()
  const weights = editor.locator('[data-loot2-weights]')
  await expect(weights.locator('[data-loot2-weights-drop]').first()).toBeVisible()
  await weights.locator('[data-loot2-weights-on]').click()
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('2 changes of yours')
  await expect(weights.locator('[data-score-ruler]')).toBeVisible()
  const first = await weights.locator('[data-loot2-weights-drop]').first().getAttribute('data-loot2-weights-drop')
  await weights.locator('[data-loot2-weights-roll]').click()
  await expect(weights.locator('[data-loot2-weights-drop]').first()).not.toHaveAttribute('data-loot2-weights-drop', first!)
  await weights.locator('input[aria-label="Base rank T1"]').fill('20')
  await weights.locator('input[aria-label="Base rank T1"]').press('Enter')
  await weights.locator('input[aria-label="Base rank T1"]').blur()
  await expect(weights.locator('input[aria-label="Base rank T1"]')).toHaveValue('20')
  await overlay.snap('poe2 loot filter, weights')
})
