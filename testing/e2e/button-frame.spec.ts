// Framed buttons show their whole frame in both games (WOKEPOET-1116). The
// menu-button art is a border-image, so each end is drawn from the art's outer
// columns; PoE 2's art once had a see-through stripe there and every PoE 2
// button's left cap looked cut off. testing/main/button-art.test.ts checks the
// art itself; this spec shows the buttons in the Loot filter editor, with a
// close-up of each, for the before/after.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Page } from '@playwright/test'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

// Walks the editor's tabs both games share and takes a close-up of up to six
// framed buttons (each label once).
async function closeUps (page: Page, game: string) {
  await expect(page.locator('html')).toHaveAttribute('data-woke-art', game)
  const seen = new Set<string>()
  for (const tab of ['Loot', 'Style', 'Prices', 'Preview', 'History']) {
    if (seen.size >= 6) break
    await page.getByRole('tab', { name: new RegExp(`^${tab}`) }).click()
    await page.waitForTimeout(400)
    const buttons = page.locator('.w-btn:not(.w-btn--ghost):visible, .w-plates > button:visible')
    const n = await buttons.count()
    for (let i = 0; i < n && seen.size < 6; i++) {
      const b = buttons.nth(i)
      const label = ((await b.innerText()).replace(/\s+/g, ' ').trim() || 'icon').slice(0, 30)
      if (seen.has(label)) continue
      // Every framed button wears the menu-button art, the same width at both ends.
      const look = await b.evaluate(e => { const s = getComputedStyle(e); return { src: s.borderImageSource, left: s.borderLeftWidth, right: s.borderRightWidth } })
      expect(look.src, label).toContain(`${game === 'poe2' ? 'poe2-ui' : 'poe-ui'}/button`)
      expect(look.left, label).toBe(look.right)
      const box = await b.boundingBox()
      if (!box || box.width < 8) continue
      seen.add(label)
      const body = await page.screenshot({ clip: { x: Math.max(0, box.x - 6), y: Math.max(0, box.y - 6), width: box.width + 12, height: box.height + 12 } })
      await test.info().attach(`${game} button ${seen.size}: ${tab}, ${label}`, { body, contentType: 'image/png' })
    }
  }
  expect([...seen].length, [...seen].join(' | ')).toBeGreaterThan(1)
  await page.getByRole('tab', { name: /^Loot/ }).click()
}

test('PoE 1 framed buttons: the whole frame at both ends', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/5-UBER-STRICT.filter.gz'))))
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  await overlay.page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(overlay.page.locator('[data-currency-cat]').first()).toBeVisible({ timeout: 20_000 })
  await closeUps(overlay.page, 'poe1')
  await overlay.snap('poe1 framed buttons')
})

test('PoE 2 framed buttons: the whole frame at both ends', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await openEditor(overlay, fakeApp)
  await overlay.page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(overlay.page.locator('[data-currency-cat]').first()).toBeVisible({ timeout: 20_000 })
  await closeUps(overlay.page, 'poe2')
  await overlay.snap('poe2 framed buttons')
})
