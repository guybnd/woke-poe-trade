// How long today's builds window takes on forty real builds: when the window has
// it, when it stops changing, and the longest it stood still.
// spike/native/crates/builds/examples/builds_speed.rs times the native one, with
// the same steps on the same builds.
import fs from 'fs'
import path from 'path'
import { gunzipSync } from 'zlib'
import { test, expect, FIXTURES, tempDir } from '../e2e/harness'

const QUIET = 300
// As the native one is drawn off screen: two points for each of the window's.
test.use({ deviceScaleFactor: 2 })

for (const game of ['poe1', 'poe2'] as const) {
  test(game, async ({ overlay }) => {
    test.setTimeout(120_000)
    const { page } = overlay
    const folder = tempDir('builds-speed-')
    const { xmls } = JSON.parse(gunzipSync(fs.readFileSync(path.join(FIXTURES, `../../spike/native/goldens/loot/build-${game}.json.gz`))).toString()) as { xmls: string[] }
    xmls.slice(0, 40).forEach((xml, i) => {
      const file = path.join(folder, `Build ${String(i).padStart(2, '0')}.xml`)
      fs.writeFileSync(file, xml)
      fs.utimesSync(file, 1_760_000_000 + i * 100_000, 1_760_000_000 + i * 100_000)
    })
    await page.setViewportSize({ width: 1920, height: 1080 })
    const widget = { wmType: 'woke-pob-builds', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir: folder, pobExe: '', pinned: [], activeBuild: null, followChars: {}, fieldsGame: game }
    await overlay.boot({ ...(game === 'poe2' ? { game } : {}), widgets: [widget], overlayActive: true })
    await page.waitForTimeout(4000)
    await page.evaluate(() => {
      const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
      w.__last = 0; w.__gap = 0
      new MutationObserver(() => { w.__last = performance.now() }).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true })
      let t = performance.now()
      const beat = () => { const now = performance.now(); w.__gap = Math.max(w.__gap, now - t - 1); t = now; setTimeout(beat, 1) }
      beat()
    })
    // `click`: what is pressed. `there`: what shows that it's done, with these words in it.
    const time = async (name: string, click: string, there: string, words = '', gone = false) => {
      await page.waitForTimeout(150)
      const r = await page.evaluate(async ({ click, there, words, gone, QUIET }) => {
        const w = window as any // eslint-disable-line @typescript-eslint/no-explicit-any
        const seen = (at: string, words: string) => [...document.querySelectorAll<HTMLElement>(at)].find(e => e.getClientRects().length && e.textContent!.includes(words))
        const frame = () => new Promise<void>(resolve => requestAnimationFrame(() => resolve()))
        const [at, text] = click.split('|')
        const el = seen(at, text ?? '')
        if (!el) return null
        w.__gap = 0; w.__last = 0
        const t = performance.now()
        el.click()
        while (!seen(there, words) !== gone && performance.now() - t < 20_000) await frame()
        await frame()
        const shown = performance.now() - t
        while (performance.now() - Math.max(w.__last, t) < QUIET) await new Promise(resolve => setTimeout(resolve, 10))
        return { shown, done: Math.max(shown, w.__last - t), gap: w.__gap }
      }, { click, there, words, gone, QUIET })
      expect(r, name).not.toBeNull()
      console.log(`${game} ${name.padEnd(22)} there ${r!.shown.toFixed(1).padStart(7)}  done ${r!.done.toFixed(1).padStart(7)}  longest stop ${r!.gap.toFixed(1).padStart(6)}`)
    }
    const row = '[data-rows] [data-row]'
    const list = overlay.widget('woke-pob-builds')
    // From All tools, as a tool that isn't on the rail.
    const open = async (name: string) => {
      const tool = '[data-w-popup]:has([data-launcher-foot]) button'
      await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
      await expect(page.locator(tool).filter({ hasText: 'PoB builds' }).last()).toBeVisible()
      await page.waitForTimeout(600)
      await time(name, `${tool}|PoB builds`, row, 'Build 39')
      await page.waitForTimeout(700)
      if (await page.locator('[data-launcher-foot]').isVisible()) await page.mouse.click(1700, 900)
    }
    await open('open, first time')
    await time('a build, first', `${row}|Build 00`, '[role=tab]', 'Gear')
    await time('a build, again', `${row}|Build 11`, '[data-w-panel]:has([role=tab])', 'Build 11')
    await time('a build, back', `${row}|Build 00`, '[data-w-panel]:has([role=tab])', 'Build 00')
    await time('gear', '[role=tab]|Gear', '[class*="gearRow"]')
    const tree = '[aria-label="Passive tree"]'
    await time('tree, first time', tree, 'canvas[role=img]')
    await time('tree closed', '[data-w-panel]:has(canvas[role=img]) button[title="Close"]', 'canvas[role=img]', '', true)
    await time('tree again', tree, 'canvas[role=img]')
    await list.getByRole('button', { name: 'Hide', exact: true }).first().click()
    await expect(page.locator(row).first()).toBeHidden()
    await open('open again')
  })
}
