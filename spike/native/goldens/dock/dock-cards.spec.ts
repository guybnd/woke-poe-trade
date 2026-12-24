// Each scene twice: today's dock with every card opened (out/today), and the
// same page inside the native app, whose icons and cards go to out/page as
// JSON for examples/play.rs to draw.
//   sh run.sh  (needs `npx vite build` in renderer/ first)
import fs from 'fs'
import path from 'path'
import { test, logFixture } from './harness'
import type { Overlay } from './harness'

const out = (dir: string) => { const d = path.join(process.env.WOKE_DOCK_OUT!, dir); fs.mkdirSync(d, { recursive: true }); return d }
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
// Every tool that has an icon, in both games.
const TOOLS = ['trade', 'campaign', 'run-timer', 'lab', 'lab-gems', 'mechanics', 'stacked-decks', 'boss-runs', 'session-analytics', 'essence-scan', 'runeshape-scan', 'trade-searches', 'atlas-strategies', 'market-tracker', 'scarab-flip', 'pob-builds']
const start = async (overlay: Overlay, s: typeof SCENES[number]) => {
  await overlay.boot({ game: s.game, widgets: [...TOOLS.map(t => ({ wmType: `woke-${t}`, dockIcon: true, ping: false })), ...s.widgets ?? []], whatsNew: s.news === true })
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
    // The mouse on every part that has something to say: the tooltips the page lays out for them.
    const tips = await page.evaluate(async () => {
      const w = window as any
      const rest = () => new Promise(resolve => setTimeout(resolve, 400))
      const out: any[] = []
      for (const i of w.__dock.icons) {
        for (const p of (i.card?.parts ?? []).filter((p: any) => p.over).slice(0, 4)) {
          w.__say({ id: i.id, do: 'hover', arg: String(p.n) })
          await rest()
          out.push({ id: i.id, n: p.n, tip: w.__dock.tip, card: w.__dock.icons.find((o: any) => o.id === i.id)?.card })
          w.__say({ id: i.id, do: 'hover', arg: '' })
          await rest()
          if (w.__dock.tip) out.push({ id: i.id, n: p.n, stuck: true })
        }
      }
      return out
    })
    const config = overlay.config
    fs.writeFileSync(path.join(out('page'), `${name}.json`), JSON.stringify({ game: s.game, now: Date.now(), lines: s.lines, config, said, tips }, null, 1))
  })
}
