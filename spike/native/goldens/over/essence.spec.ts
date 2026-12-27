// Today's essence card and pins over the test screenshots, for `over` to be
// held against. run.sh puts this beside the other page tests and runs it.
import fs from 'fs'
import path from 'path'
import { ALL_ESSENCES, ESSENCE_TIERS } from '../../renderer/src/web/woke/essence-scan/essences'
import { test, expect, FIXTURES } from './harness'

const out = process.env.WOKE_OVER_OUT!
const shots = fs.readdirSync(path.join(FIXTURES, 'screens')).filter(f => /^essence-real-.*\.png$/.test(f)).map(f => f.slice(0, -4))
test.setTimeout(600_000)

test('essence', async ({ overlay }) => {
  if (process.env.WOKE_LOOK) await overlay.page.addInitScript(l => { const [text, solid] = l.split(','); try { localStorage.setItem('woke.textScale', text); localStorage.setItem('woke.panelOpacity', solid) } catch {} }, process.env.WOKE_LOOK)
  fs.mkdirSync(out, { recursive: true })
  await overlay.page.route('https://web.poecdn.com/**', (route) => {
    const file = path.join(FIXTURES, 'icons', decodeURIComponent(new URL(route.request().url()).pathname))
    return fs.existsSync(file) ? route.fulfill({ body: fs.readFileSync(file), contentType: 'image/webp' }) : route.abort()
  })
  // Every essence priced: up to some hundreds of chaos, and a few with a jump that looks fake.
  await overlay.page.route('**/dense/overviews*', (route) => {
    const data = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'http/poe.ninja/poe1/api/economy/current/dense/overviews.json'), 'utf8'))
    let n = 0
    const lines = ALL_ESSENCES.map((e, i) => {
      n = (n * 73 + 41) % 997
      const tier = e.tier ? ESSENCE_TIERS.indexOf(e.tier as never) : 7
      const chaos = [0.2, 0.4, 1.3, 2, 5, 14, 40, 190][tier] * (0.5 + n / 500)
      return i % 13 === 5 ? { name: e.name, chaos: +(chaos * 30).toFixed(2), graph: [0, 1, 0, 2, 1, 0, 2900] } : { name: e.name, chaos: +chaos.toFixed(2), graph: [0, 1, 0, 2, 1, 0, 3] }
    }).filter((_, i) => i % 17 !== 3)
    for (const key of ['currencyOverviews', 'itemOverviews']) if (data[key]) data[key] = data[key].filter((o: { type: string }) => o.type !== 'Essence')
    data.itemOverviews.push({ type: 'Essence', lines })
    fs.writeFileSync(path.join(out, 'feed.json'), JSON.stringify(data))
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify(data) })
  })
  await overlay.boot({ widgets: [{ wmType: 'woke-essence-scan', wmWants: 'show', wmFlags: ['invisible-on-blur'], hotkey: 'Alt + V', onceHotkey: 'Ctrl + Alt + V' }] })
  const { page } = overlay
  // The prices the page saved are what its cards count with.
  const market = path.join(overlay.app.opts.userData, 'woke-market')
  const saved = () => fs.existsSync(market) ? fs.readdirSync(market, { recursive: true }).map(String).filter(f => /snapshots.\d+\.json$/.test(f)) : []
  await expect.poll(() => saved().length, { timeout: 30_000 }).toBeGreaterThan(0)
  const snap = JSON.parse(fs.readFileSync(path.join(market, saved()[0]), 'utf8'))
  snap.items = snap.items.filter((i: { type: string, name: string }) => i.type === 'Essence' || ['Vaal Orb', 'Divine Orb'].includes(i.name))
  const boxes = async (sel: string) => await page.evaluate(sel => [...document.querySelectorAll(sel)].map(el => {
    const top = el.getBoundingClientRect()
    return { text: (el as HTMLElement).innerText, at: [top.x, top.y, top.width, top.height], parts: [...el.querySelectorAll('*')].map(e => { const r = e.getBoundingClientRect(); return [e.tagName, e.children.length ? '' : (e as HTMLElement).innerText ?? '', r.x - top.x, r.y - top.y, r.width, r.height] }) }
  }), sel)
  const done: unknown[] = []
  for (const name of shots) {
    const file = path.join(FIXTURES, `screens/${name}.json`)
    const { cursor } = JSON.parse(fs.readFileSync(file, 'utf8'))
    const png = fs.readFileSync(path.join(FIXTURES, `screens/${name}.png`))
    await page.setViewportSize({ width: png.readUInt32BE(16), height: png.readUInt32BE(20) })
    await overlay.showScreen(`screens/${name}.png`)
    for (const [kind, key, sel] of [['card', 'Alt + V', '[class*="_layer_"] > [class*="_card_"]'], ['pins', 'Ctrl + Alt + V', '[class*="_layer_"] > [class*="_pin_"]']]) {
      if (cursor) await overlay.moveMouse(cursor.x, cursor.y)
      await overlay.pressHotkey(key)
      const there = await page.locator(sel).first().waitFor({ state: 'visible', timeout: 6_000 }).then(() => true, () => false)
      await page.waitForFunction(sel => [...document.querySelectorAll(sel + ' img')].every(i => (i as HTMLImageElement).complete), sel, { timeout: 4000 }).catch(() => {})
      await page.waitForTimeout(300)
      done.push({ name, kind, cursor, there, boxes: await boxes(sel) })
      await page.screenshot({ path: path.join(out, `${name}-${kind}.png`) })
      if (kind === 'card') await overlay.pressHotkey(key)
      else await page.locator(sel).first().waitFor({ state: 'detached', timeout: 15_000 }).catch(() => {})
    }
  }
  // The same prices, for crates/over/tests: poe.ninja's answer and what the page made of it.
  fs.writeFileSync(path.join(process.env.WOKE_OVER_SAVE!, 'prices.json'), JSON.stringify({ feed: JSON.parse(fs.readFileSync(path.join(out, 'feed.json'), 'utf8')), saved: snap }))
  fs.writeFileSync(path.join(out, 'essence.json'), JSON.stringify({ prices: snap, shots: done }))
})
