// Each scene twice: today's dock with every card opened (out/today), and the
// same page inside the native app, whose icons and cards go to out/page as
// JSON for examples/play.rs to draw.
//   cd testing && bwrap --dev-bind / / --unshare-net npx playwright test --config ../spike/native/goldens/dock/playwright.config.ts --trace off
import fs from 'fs'
import path from 'path'
import { test, logFixture } from '../../../../testing/e2e/harness'
import type { Overlay } from '../../../../testing/e2e/harness'

const out = (dir: string) => { const d = path.join(__dirname, 'out', dir); fs.mkdirSync(d, { recursive: true }); return d }
const session = logFixture('client-logs/mapping-session.txt')
const home = session.slice(0, session.findIndex(l => l.includes('You have entered')) + 1)
const at = '2026/12/24 10:00:00 500000000 cff94598'
const whisper = (who: string, item: string, price: string) => `${at} [INFO Client 21088] @From ${who}: Hi, I would like to buy your ${item} listed for ${price} in Standard (stash tab "Sale"; position: left 1, top 1)`
const zone1 = (id: string, level: number, name: string, seed = 7) => [`${at} [DEBUG Client 1] Generating level ${level} area "${id}" with seed ${seed}`, `${at} [INFO Client 1] : You have entered ${name}.`]
const zone2 = (id: string, level: number, name: string, seed = 7) => [`${at} [DEBUG Client 1] Generating level ${level} area "${id}" with seed ${seed}`, `${at} [INFO Client 1] [SCENE] Set Source [${name}]`]
const challenges = { wmType: 'woke-challenges', dockIcon: true, hotkey: null, url: '', lastSynced: Date.now(), summary: { done: 23, total: 40, next: [{ n: 24, name: 'Stacked Scarabs', have: 120, need: 300 }, { n: 25, name: 'Corrupted Crystals' }] } }

const SCENES: Array<{ name: string, game: 'poe1' | 'poe2', widgets?: any[], news?: boolean, lines: string[] }> = [
  { name: 'home', game: 'poe1', widgets: [challenges], news: true, lines: [...home, whisper('Kaltenhalt', 'Tabula Rasa Simple Robe', '10 chaos'), whisper('Sunder', 'Goldrim Leather Cap', '2 divine')] },
  { name: 'campaign', game: 'poe1', lines: logFixture('client-logs/campaign-act1.txt') },
  { name: 'lab', game: 'poe1', lines: logFixture('client-logs/lab-merciless.txt') },
  { name: 'map', game: 'poe1', lines: session },
  { name: 'boss', game: 'poe1', lines: zone1('MapWorldsPrimordialBoss1', 84, 'Seething Chyme') },
  { name: 'wickerman', game: 'poe1', lines: zone1('MapWorldsStrand', 83, 'Strand') },
  { name: 'home', game: 'poe2', news: true, lines: [...zone2('HideoutFelled', 60, 'Felled Hideout'), whisper('Kaltenhalt', 'Tabula Rasa Garment', '10 exalted')] },
  { name: 'campaign', game: 'poe2', lines: logFixture('client-logs/poe2-lines.txt') },
  { name: 'boss', game: 'poe2', lines: zone2('MapUberBoss_Monolith', 82, 'The Burning Monolith') }
]
const start = async (overlay: Overlay, s: typeof SCENES[number]) => {
  await overlay.boot({ game: s.game, widgets: s.widgets, whatsNew: s.news === true })
  await overlay.page.addStyleTag({ content: 'html, body { background: #30363c !important }' })
  await overlay.log(s.lines)
  await overlay.page.waitForTimeout(700)
}

for (const s of SCENES) {
  const name = `${s.game}-${s.name}`
  test(`${name} today`, async ({ overlay }) => {
    const { page } = overlay
    await start(overlay, s)
    await page.screenshot({ path: path.join(out('today'), `${name}.png`) })
    const ids = await page.locator('[data-dock-row] [data-dock]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.dock!))
    for (const id of ids) {
      await overlay.hoverDockIcon(id)
      await page.waitForTimeout(350)
      await page.screenshot({ path: path.join(out('today'), `${name}--${id}.png`) })
      await overlay.moveMouse(300, 300)
      await page.waitForTimeout(350)
    }
  })
  test(`${name} for the native app`, async ({ overlay }) => {
    const { page } = overlay
    await page.addInitScript(() => {
      const w = window as any
      w.chrome = { ...w.chrome, webview: { postMessage () {}, addEventListener () {} } }
      const Real = w.WebSocket
      w.WebSocket = class extends Real {
        constructor (...a: any[]) { super(...a); w.__line = this }
        send (t: string) {
          if (t.includes('woke-dock"')) w.__dock = JSON.parse(t).payload
          super.send(t)
        }
      }
      w.__say = (payload: unknown) => { w.__line.dispatchEvent(new MessageEvent('message', { data: JSON.stringify({ name: 'MAIN->OVERLAY::woke-dock', payload }) })) }
    })
    await start(overlay, s)
    const ids: string[] = await page.evaluate(() => (window as any).__dock.icons.filter((i: any) => i.show).map((i: any) => i.id))
    for (const id of ids) await page.evaluate(id => { (window as any).__say({ id, do: 'open', on: true }) }, id)
    await page.waitForTimeout(700)
    const said = await page.evaluate(() => (window as any).__dock)
    const config = overlay.config
    fs.writeFileSync(path.join(out('page'), `${name}.json`), JSON.stringify({ game: s.game, now: Date.now(), lines: s.lines, config, said }, null, 1))
  })
}
