// How long today's Essence scan takes from its key to an answer on the page, for crates/reads/examples/key_to_answer.rs
// to be held against. Copy it to testing/e2e for a run, on a quiet machine: npx playwright test key-to-answer --trace off
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES, haveOcr } from './harness'

test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
test('essence scan, key to answer', async ({ overlay }) => {
  test.setTimeout(120_000)
  await overlay.boot({ widgets: [{ wmType: 'woke-essence-scan', wmWants: 'show', wmFlags: [], hotkey: 'Alt + V', anchor: { pos: 'tl', x: 20, y: 12 } }] })
  const panel = overlay.widget('woke-essence-scan')
  for (const name of ['essence-real-25', 'essence-real-17', 'essence-real-20', 'essence-real-22']) {
    await overlay.showScreen(`screens/${name}.png`)
    const { cursor } = JSON.parse(fs.readFileSync(path.join(FIXTURES, `screens/${name}.json`), 'utf8'))
    await overlay.moveMouse(cursor.x, cursor.y)
    const took: number[] = []
    for (let i = 0; i < 6; i++) {
      await expect(panel).toContainText('0 read')
      await overlay.page.waitForTimeout(300)
      // On the page's own clock, after the frame that shows it.
      await overlay.page.evaluate(() => {
        const w = window as unknown as { answered: Promise<number> }
        w.answered = new Promise(resolve => {
          const look = () => /\b[1-9]\d* read\b/.test(document.body.textContent ?? '') && (seen.disconnect(), requestAnimationFrame(() => setTimeout(() => resolve(Date.now()))))
          const seen = new MutationObserver(look)
          seen.observe(document.body, { subtree: true, childList: true, characterData: true })
        })
      })
      const from = Date.now()
      await overlay.pressHotkey('Alt + V')
      took.push(await overlay.page.evaluate(async () => await (window as unknown as { answered: Promise<number> }).answered) - from)
      await overlay.pressHotkey('Alt + V')
      await panel.getByTitle(/^Clear/).first().dispatchEvent('click')
    }
    console.log(`${name}: first ${took[0]} ms, later ${took.slice(1).join(' ')}`)
  }
})
