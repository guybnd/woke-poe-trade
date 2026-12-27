// Today's build on the passive tree and its atlas strategy on the atlas tree,
// over the test screenshots, and what the native app is told to draw there.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'

const out = process.env.WOKE_OVER_OUT!
// The build and the strategy: trees/make.mjs made them.
const MADE = path.join(process.env.WOKE_OVER_SAVE!, 'trees')
const EXPORT = 'https://raw.githubusercontent.com/grindinggear/atlastree-export/master/'
test.describe.configure({ mode: 'parallel' })
test.setTimeout(150_000)

async function boot (overlay: Overlay, native: boolean) {
  if (native) await overlay.page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check', 'tree-marks'] })
  await overlay.page.route(`${EXPORT}**`, route => route.request().url().endsWith('data.json')
    ? route.fulfill({ contentType: 'application/json', body: fs.readFileSync(path.join(FIXTURES, 'atlas-tree-export.json')) })
    : route.abort())
  await overlay.boot({ widgets: [
    { wmType: 'woke-pob-builds', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir: MADE, pobExe: '', pinned: [], activeBuild: 'Showcase.xml', followChars: {} },
    { wmType: 'woke-atlas-strategies', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, dataUrl: '', selectedId: 1, strategies: [{ id: 1, name: 'Breach threads', folder: '', league: '', tags: [], treeUrl: fs.readFileSync(path.join(MADE, 'atlas.txt'), 'utf8'), threads: [], scarabs: '', device: '', regex: '', notes: '' }] }
  ] as never })
}
const SHOTS = ['passive-tree-real-zoomed-out', 'passive-tree-real-zoomed-in', 'atlas-tree-real-zoomed-out', 'atlas-tree-real-zoomed-in']

for (const native of [false, true]) {
  test(native ? 'told' : 'today', async ({ overlay, fakeApp }) => {
    if (process.env.WOKE_LOOK) await overlay.page.addInitScript(l => { const [text, solid] = l.split(','); try { localStorage.setItem('woke.textScale', text); localStorage.setItem('woke.panelOpacity', solid) } catch {} }, process.env.WOKE_LOOK)
    fs.mkdirSync(out, { recursive: true })
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    await boot(overlay, native)
    const told: Record<string, unknown> = {}
    for (const name of SHOTS) {
      await overlay.showScreen(`screens/${name}.png`)
      const layer = overlay.page.locator(name.startsWith('atlas') ? '[data-atlas-overlay]' : '[data-tree-overlay]')
      await overlay.pressHotkey('Alt + T')
      if (native) {
        const is = await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock', p => p.kind === 'tree-marks' && p.marks != null, 8_000) as { of: string }
        expect(is.of).toBe(name.startsWith('atlas') ? 'atlas' : 'build')
        told[name] = is
        await expect(layer).toHaveCount(0)
      } else {
        await expect(layer).toBeVisible({ timeout: 8_000 })
        await overlay.page.waitForTimeout(300)
        await overlay.page.screenshot({ path: path.join(out, `${name}.png`) })
      }
      await overlay.pressHotkey('Alt + T')
      if (native) await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock', p => p.kind === 'tree-marks' && p.marks == null)
      else await expect(layer).toBeHidden()
      fakeApp.clearReceived()
    }
    if (native) fs.writeFileSync(path.join(out, 'trees.json'), JSON.stringify(told))
  })
}
