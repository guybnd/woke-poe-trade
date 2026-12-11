// PoE 2's loot filter editor: a step's Style editor, the Style page and the
// Preview page (WOKEPOET-864, the lf-editor overnight pick), on NeverSink's
// PoE 2 filter from the app's cache. PoE 1's Style editor and Preview are
// covered by loot-filter-look.spec.ts and the PoE 1 preview specs.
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

test('PoE 2 editor: a step\'s look, the Style page and the Preview pile', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [widget()] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const editor = page.locator('[data-loot2-editor]')
  await expect(editor.locator('[data-loot2-class="currency"]')).toHaveAttribute('aria-pressed', 'true')

  // A step's Style editor: open the first step of the first section.
  const section = editor.locator('[data-loot2-section]').first()
  await section.locator('[data-loot2-tag]').last().locator('[data-ruler-name]').click()
  await section.locator('[data-loot2-style-step]').click()
  const style = section.locator('[data-loot2-style-editor]')
  await expect(style).toBeVisible()
  // PoE 2's sounds: the game's numbered ones and NeverSink's sound pack (as
  // PoE 1's step editor; copied into PoE 2's filter folder on pick), no Sh sounds.
  await style.getByRole('button', { name: /Sound/ }).first().click()
  await expect(style.locator('optgroup[label^="NeverSink\'s sound pack"]')).toHaveCount(1)
  await expect(style.locator('select[aria-label="Alert sound"] option[value="6veryvaluable.mp3"]')).toHaveCount(1)
  await expect(style.locator('select[aria-label="Alert sound"] option[value="1"]')).toHaveCount(1)
  await expect(style.locator('select[aria-label="Alert sound"] option[value^="Sh"]')).toHaveCount(0)
  const size = style.locator('input[type="range"]').first()
  await size.evaluate((el: HTMLInputElement) => { el.value = '20'; el.dispatchEvent(new Event('change', { bubbles: true })) })
  await expect(section.locator('[data-loot2-look-reset]')).toBeVisible()
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('1 change of yours')
  await overlay.snap('poe2 loot filter, step style editor')

  // The Style page: the whole filter's sliders, and the step you restyled.
  await editor.locator('[data-loot2-class="style"]').click()
  const stylePage = editor.locator('[data-loot2-style-page]')
  await expect(stylePage.locator('[data-loot2-restyled-row]')).toHaveCount(1)
  await expect(stylePage.locator('[data-loot2-look-sample]').first()).toBeVisible()
  await stylePage.locator('[data-loot2-look="size"]').evaluate((el: HTMLInputElement) => { el.value = '80'; el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })) })
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('2 changes of yours')
  await expect(stylePage.locator('[data-loot2-look-reset-all]')).toBeVisible()
  await overlay.snap('poe2 loot filter, style page')
  // Back to NeverSink's look for the step.
  await stylePage.locator('[data-loot2-restyled-row] button[aria-label$="back to NeverSink\'s look"]').click()
  await expect(stylePage.locator('[data-loot2-restyled-row]')).toHaveCount(0)
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('1 change of yours')

  // The Preview page: a drop for every step, by loot class.
  await editor.locator('[data-loot2-class="preview"]').click()
  const preview = editor.locator('[data-loot2-preview]')
  await expect(preview.locator('[data-loot2-preview-group="currency"] [data-loot2-preview-drop]').first()).toBeVisible()
  const count = preview.locator('[data-loot2-preview-count]')
  await expect(count).toContainText('shown')
  const shownOnly = await preview.locator('[data-loot2-preview-drop]').count()
  await preview.locator('[data-loot2-preview-hidden]').click()
  await expect.poll(() => preview.locator('[data-loot2-preview-drop]').count()).toBeGreaterThanOrEqual(shownOnly)
  // Area: a T1 waystone's level.
  await preview.locator('[data-loot2-preview-area]').getByRole('button', { name: 'T1', exact: true }).click()
  // Drop any PoE 2 item from the search.
  await preview.getByRole('searchbox', { name: 'Drop an item' }).fill('Divine')
  await preview.locator('[data-loot2-preview-hit]').first().click()
  await expect(preview.locator('[data-loot2-preview-picks] [data-loot2-preview-drop]')).toHaveCount(1)
  await overlay.snap('poe2 loot filter, preview')
  // A click opens the step that decides it.
  await preview.locator('[data-loot2-preview-picks] [data-loot2-preview-drop]').click()
  await expect(editor.locator('[data-loot2-class="currency"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(editor.locator('[data-loot2-step]')).toBeVisible()
})
