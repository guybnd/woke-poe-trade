import fs from 'fs'
import path from 'path'
import { test } from './harness'
import { poe2League, POE2_LEAGUE } from './poe2-world'
const FX = '/home/user/fx'
const OWN = ['woke-session-analytics', 'woke-net-worth', 'woke-search', 'woke-loot-filter', 'price-check', 'settings']
const J = (f: string) => { try { return JSON.parse(fs.readFileSync(path.join(FX, f), 'utf8')) } catch { return null } }
const tools = (process.env.TOOLS ?? '').split(',').filter(Boolean)
const games = (process.env.GAMES ?? 'poe1,poe2').split(',')
test.use({ viewport: { width: 1920, height: 1080 } })
test.setTimeout(60000)
for (const game of games) for (const t of tools) {
  test(`all ${t} ${game}`, async ({ overlay }) => {
    const page = overlay.page, poe2 = game === 'poe2'
    await page.route(/poe\.ninja\//, (route) => {
      const u = new URL(route.request().url())
      if (u.pathname.includes('/dense/overviews')) return route.fulfill({ contentType: 'application/json', body: fs.readFileSync(path.join(FX, 'native/overviews.json')) })
      if (u.pathname.includes('/poe2/')) { const b = J(`poe2-ninja/${u.searchParams.get('type')}.json`); return route.fulfill({ json: b ?? { core: J('poe2-ninja/Currency.json').core, items: [], lines: [] } }) }
      return route.fallback()
    })
    await overlay.boot({ game: game as any, overlayActive: true, widgets: OWN.includes(t) ? [] : [{ wmType: t, wmWants: 'show', anchor: { pos: 'tl', x: 5, y: 3 }, posChecked: true }] as any, patch: (c: any) => {
      if (poe2) { poe2League(c); c.woke.poe2.leagueId = J('native/leagues-poe2.json').result.find((l: any) => !/Standard|HC|Hard/.test(l.id))?.id ?? POE2_LEAGUE }
      const w = c.widgets.find((w: any) => w.wmType === t); if (w) { w.wmWants = 'show'; w.anchor = { pos: 'tl', x: 5, y: 3 }; w.posChecked = true }
    } })
    await page.waitForTimeout(3500)
    await overlay.snap(`all ${t} ${game}`)
    const tabs = overlay.widget(t).getByRole('tab'); const n = Math.min(await tabs.count(), 9)
    for (let i = 1; i < n; i++) { try { await tabs.nth(i).click({ timeout: 1500 }); await page.waitForTimeout(700); await overlay.snap(`all ${t} ${game} tab${i}`) } catch {} }
  })
}
