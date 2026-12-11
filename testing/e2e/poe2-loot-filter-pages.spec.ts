// PoE 2's loot filter editor: Your rules, History and Share (Guy's lf-pages
// pick A, 2026-12-01) and Strictness by waystone tier (lf-autostrict A), on
// NeverSink's PoE 2 filter from the app's cache. PoE 1's own rules page is
// covered by loot-filter-own.spec.ts.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { openEditor } from './loot-filter-kit'

const VERSION = '0.10.4'
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']

// NeverSink's PoE 2 filter at every strictness, as a download leaves it.
function seedNeverSink2 (userData: string) {
  const text = fs.readFileSync(path.join(FIXTURES, 'filters/neversink2-regular-trimmed.filter'), 'utf8')
  // History is kept on disk, and userData is the worker's: another PoE 2
  // filter test's steps would show up in this one's History.
  fs.rmSync(path.join(userData, 'woke-docs', 'loot-filter', 'history-poe2.json'), { force: true })
  const dir = path.join(userData, 'woke', 'neversink-poe2', VERSION, 'DEFAULT')
  fs.mkdirSync(dir, { recursive: true })
  // The game's own folder, where the filter goes (the game makes it).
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

// Where the app wrote a file (PoE 2's own game folder under Documents).
function findFile (dir: string, name: string): string {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name)
    if (e.isFile() && e.name === name) return p
    if (e.isDirectory()) {
      const got = findFile(p, name)
      if (got) return got
    }
  }
  return ''
}

const area = (id: string, level: number) => `2026/12/01 10:00:00 1 abc [DEBUG Client 1] Generating level ${level} area "${id}" with seed 1`
const code = (o: object) => 'WOKE2F0.' + Buffer.from(JSON.stringify({ v: 1, ...o })).toString('base64url')

test('PoE 2 editor: your rules, History with undo, and a share code', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [widget()] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const editor = page.locator('[data-loot2-editor]')
  await expect(editor.locator('[data-loot2-class="currency"]')).toHaveAttribute('aria-pressed', 'true')

  // Your rules: first on the rail, PoE 2's conditions only.
  await editor.locator('[data-loot2-class="own"]').click()
  await editor.locator('[data-loot2-new-rule]').click()
  const own = editor.locator('[data-loot2-own]')
  await expect(own.locator('[data-loot2-rule-row]')).toHaveCount(1)
  const add = own.getByRole('combobox', { name: 'Add a condition' })
  await expect(add.locator('option', { hasText: 'Waystone tier' })).toHaveCount(1)
  await expect(add.locator('option', { hasText: 'Influence' })).toHaveCount(0)
  await expect(add.locator('option', { hasText: 'Linked sockets' })).toHaveCount(0)
  // A box with suggestions: a combobox to the browser.
  const cls = own.locator('input[aria-label="Add Item class"]')
  await cls.fill('Waystones')
  await cls.press('Enter')
  await add.selectOption({ label: 'Waystone tier' })
  await expect(own.locator('[data-loot2-rule-row]')).toContainText('Waystone tier >= 1')
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('1 change of yours')
  await overlay.snap('poe2 loot filter, your rules')

  // History: newest first, Undo and Redo.
  await editor.locator('[data-loot2-class="history"]').click()
  const rows = editor.locator('[data-loot2-history-row]')
  await expect(rows.first()).toContainText('Rule “My rule 1”')
  const before = await rows.count()
  expect(before).toBeGreaterThan(0)
  await overlay.snap('poe2 loot filter, history')
  await editor.locator('[data-loot2-undo]').click()
  await expect(editor.locator('[data-loot2-redo]')).toBeEnabled()
  // Undo back to before the rule: no changes of yours.
  for (let i = 1; i < before; i++) await editor.locator('[data-loot2-undo]').click()
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('NeverSink as is')
  await editor.locator('[data-loot2-redo]').click()
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('1 change of yours')

  // Share: a friend's code, read and used; a PoE 1 code is refused.
  await editor.locator('[data-loot2-class="share"]').click()
  const share = editor.locator('[data-loot2-share]')
  await expect(share.locator('[data-loot2-share-part="rules"]')).toBeChecked()
  await share.getByRole('textbox', { name: 'Share code' }).fill('WOKEF1.abc')
  await share.locator('[data-loot2-read]').click()
  await expect(page.getByText('That is a PoE 1 loot filter code: import it in PoE 1')).toBeVisible()
  await share.getByRole('textbox', { name: 'Share code' }).fill(code({ vis: { 'currency|a': 'Hide' } }))
  await share.locator('[data-loot2-read]').click()
  await expect(share.locator('[data-loot2-code-says]')).toHaveText('This code holds 1 step change.')
  await overlay.snap('poe2 loot filter, share')
  await share.locator('[data-loot2-use]').click()
  // The step change joins your rule (rules weren't in the code: yours stay).
  await expect(editor.locator('[data-loot2-changes]')).toHaveText('2 changes of yours')
})

test('PoE 2 strictness follows your waystone tier, switching in the hideout', async ({ overlay, fakeApp }) => {
  seedNeverSink2(fakeApp.opts.userData)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [widget()] })
  await openEditor(overlay, fakeApp)
  const editor = overlay.page.locator('[data-loot2-editor]')
  const level = (short: string) => editor.locator('[data-loot2-level]').getByRole('button', { name: short, exact: true })
  await expect(level('R')).toHaveAttribute('aria-pressed', 'true')
  await editor.locator('[data-loot2-strict-tiers]').click()
  const ladder = editor.locator('[data-loot2-strict-ladder]')
  await expect(ladder.locator('[data-loot2-ladder-step="0"]')).toContainText('T1-T10')
  await expect(ladder.locator('[data-loot2-ladder-step="2"]')).toContainText('T16+')
  await overlay.snap('poe2 loot filter, tier ladder')
  // A saved filter first: the ladder's switch writes it.
  await editor.locator('[data-loot2-save]').click()
  await expect(editor.getByText('Saved to NeverSink 2 (woke).filter')).toBeVisible()
  const out = findFile(fakeApp.opts.userData, 'NeverSink 2 (woke).filter')
  expect(out).toContain('Path of Exile 2')

  // A tier 16 waystone, then the hideout: Very strict.
  await overlay.log([area('MapAlpineRidge', 80)])
  await expect(level('R')).toHaveAttribute('aria-pressed', 'true')
  await overlay.log([area('HideoutFelled', 1)])
  await expect(level('VS')).toHaveAttribute('aria-pressed', 'true', { timeout: 15_000 })
  await expect.poll(() => fs.readFileSync(out, 'utf8')).toContain('4-VERY-STRICT')

  // Your own press pauses it.
  await level('S').click()
  await expect(ladder).toContainText('Paused after a manual change')
  await overlay.log([area('MapAlpineRidge', 80), area('HideoutFelled', 1)])
  await overlay.page.waitForTimeout(5000)
  await expect(level('S')).toHaveAttribute('aria-pressed', 'true')
  await ladder.locator('[data-loot2-strict-resume]').click()
  await expect(level('VS')).toHaveAttribute('aria-pressed', 'true', { timeout: 15_000 })
})
