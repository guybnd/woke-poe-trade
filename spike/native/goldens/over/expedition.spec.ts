// Today's Expedition marks, prices and rumours over the test screenshots, for
// `over` to be held against. run.sh puts this beside the other page tests and runs it.
import fs from 'fs'
import path from 'path'
import { test, FIXTURES } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const out = process.env.WOKE_OVER_OUT!
test.setTimeout(600_000)
const SCENES: Array<[string, string, [number, number], string | null]> = [
  ['combos-1080p', 'runeshape-combos-1080p', [1400, 900], 'marks'],
  ['combos-1440p', 'runeshape-combos-1440p-orbs', [1900, 1200], 'marks'],
  ['rumours', 'runeshape-rumours', [1400, 900], 'rumours'],
  ['map', 'runeshape-map-tooltip', [1010, 250], 'map-tip'],
  ['island', 'runeshape-island-panel-1440p', [684, 961], 'map-tip']
]

for (const set of ['plain', 'carried']) {
  test(`expedition ${set}`, async ({ overlay }) => {
    if (process.env.WOKE_LOOK) await overlay.page.addInitScript(l => { const [text, solid] = l.split(','); try { localStorage.setItem('woke.textScale', text); localStorage.setItem('woke.panelOpacity', solid) } catch {} }, process.env.WOKE_LOOK)
    fs.mkdirSync(out, { recursive: true })
    await routePoe2(overlay)
    const mine = set === 'plain' ? {} : { carried: ['power', 'tidal'], weights: { moon: 6, stone: 5, earth: 0.5 } }
    await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-runeshape-scan', wmWants: 'show', wmFlags: ['invisible-on-blur'], hotkey: 'Ctrl + Alt + Q', scanHotkey: 'Alt + Q', keysQV: true, keysQ1: true, carryHotkey: 'Alt + G', resetHotkey: 'Ctrl + Alt + G', ...mine }] })
    const { page } = overlay
    const done: unknown[] = []
    for (const [name, file, [x, y], what] of SCENES.filter(s => set === 'plain' || s[3] === 'marks')) {
      const png = fs.readFileSync(path.join(FIXTURES, `screens/${file}.png`))
      await page.setViewportSize({ width: png.readUInt32BE(16), height: png.readUInt32BE(20) })
      await overlay.showScreen(`screens/${file}.png`)
      await overlay.moveMouse(x, y)
      await overlay.pressHotkey('Ctrl + Alt + Q')
      const sel = `[data-testid="runeshape-${what}"]`
      await page.locator(sel).waitFor({ state: 'visible', timeout: 20_000 }).catch(() => {})
      await page.waitForTimeout(1500)
      const boxes = await page.evaluate(sel => [...document.querySelectorAll(`${sel} > *`)].map(el => {
        const r = el.getBoundingClientRect()
        return { text: (el as HTMLElement).innerText, mark: (el as HTMLElement).dataset.mark ?? null, rune: (el as HTMLElement).dataset.rune ?? null, at: [r.x, r.y, r.width, r.height] }
      }), sel)
      done.push({ name: `${name}-${set}`, file, set: mine, boxes })
      await page.screenshot({ path: path.join(out, `${name}-${set}.png`) })
      await overlay.pressHotkey('Ctrl + Alt + Q')
      await page.waitForTimeout(600)
    }
    fs.writeFileSync(path.join(out, `expedition-${set}.json`), JSON.stringify(done))
  })
}
