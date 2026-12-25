import fs from 'fs'
import path from 'path'
import { test, pressSearch } from './harness'
import { poe2League, POE2_LEAGUE } from './poe2-world'
const FX = '/home/user/fx', OUT = '/home/user/cmp/t150/today'
const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const J = (f: string) => { try { return JSON.parse(fs.readFileSync(path.join(FX, f), 'utf8')) } catch { return null } }
const items = (process.env.ITEMS ?? '').split(',').filter(Boolean)
test.use({ deviceScaleFactor: 2, viewport: { width: 1600, height: 900 } })
test.setTimeout(120000)
export const dump = (page: any) => page.evaluate(() => {
  const out: any[] = []; const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
  while (w.nextNode()) { const n = w.currentNode as Text; const t = n.data.replace(/\s+/g, ' ').trim(); if (!t) continue
    const e = n.parentElement!; const cs = getComputedStyle(e); if (cs.visibility === 'hidden' || !(e as any).checkVisibility({ opacityProperty: true })) continue
    const r = document.createRange(); r.selectNodeContents(n); const b = r.getBoundingClientRect(); if (!b.width) continue
    out.push([t, [Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)], cs.color, cs.fontSize, cs.fontFamily.split(',')[0]]) }
  return out })
for (const it of items) {
  const poe2 = it.startsWith('poe2/') || it.includes('/poe2')
  test(it, async ({ overlay }) => {
    await overlay.page.addInitScript(() => localStorage.setItem('woke.textScale', '150')); const page = overlay.page, name = it.replace(/\//g, '_').replace('.txt', '')
    const ex = J('http/www.pathofexile.com/api/trade/exchange/_any.post.json')
    let n = 0
    await page.route(/\/api\/trade2?\//, (route) => {
      const u = new URL(route.request().url()), p = u.pathname
      const api = p.split(/\/api\/trade2?\//)[1], two = p.includes('/trade2/')
      const ok = (json: any) => route.fulfill({ headers: LIMITS, json })
      if (api.startsWith('search/')) { const k = n++; fs.appendFileSync(`${OUT}/${name}--query.txt`, p + ' ' + route.request().postData() + '\n'); return ok({ id: `s${k}`, complexity: 8, result: Array.from({ length: 40 }, (_, i) => `${k}x${i}`), total: 40 }) }
      if (api.startsWith('fetch/')) { const had = J(two ? 'poe2-trade2/fetch-gold-rings.json' : 'http/www.pathofexile.com/api/trade/fetch/_any.json').result
        return ok({ result: decodeURIComponent(api.slice(6)).split(',').map((id, i) => ({ ...structuredClone(had[i % had.length]), id })) }) }
      if (two && api === 'data/leagues') return ok(J('native/leagues-poe2.json'))
      if (api.startsWith('exchange/')) return ok(ex)
      return route.fallback()
    })
    await page.route(/poe\.ninja\//, (route) => {
      const u = new URL(route.request().url())
      if (u.pathname.includes('/dense/overviews')) return route.fulfill({ contentType: 'application/json', body: fs.readFileSync(path.join(FX, 'native/overviews.json')) })
      if (u.pathname.includes('/details')) { const b = J(`ninja-history/${u.pathname.includes('/poe2/') ? 'poe2-forbidden-rites' : 'covens'}-${u.searchParams.get('id')}.json`); return b ? route.fulfill({ json: b }) : route.fulfill({ status: 404, json: {} }) }
      if (u.pathname.includes('/poe2/')) { const b = J(`poe2-ninja/${u.searchParams.get('type')}.json`); return route.fulfill({ json: b ?? { core: J('poe2-ninja/Currency.json').core, items: [], lines: [] } }) }
      return route.fallback()
    })
    await overlay.boot({ game: poe2 ? 'poe2' : 'poe1', patch: (c: any) => { if (poe2) { poe2League(c); c.woke.poe2.leagueId = J('native/leagues-poe2.json').result.find((l: any) => !/Standard|HC|Hard/.test(l.id))?.id ?? POE2_LEAGUE } } })
    overlay.app.setClipboard?.('')
    const text = fs.readFileSync(path.join(FX, it), 'utf8').replace(/\r\n/g, '\n')
    await overlay.copyItem(text, 'Ctrl + Alt + D')
    const step = async (s: string) => { await page.waitForTimeout(500); await page.screenshot({ path: `${OUT}/${name}--${s}.png` }); fs.writeFileSync(`${OUT}/${name}--${s}.json`, JSON.stringify(await dump(page))) }
    await page.waitForTimeout(1200); await step('1open')
    const panel = overlay.widget('price-check')
    try { await pressSearch(panel) } catch {}
    await page.waitForTimeout(700); await step('2listed')
    const rows = panel.locator('.w-pc-table tbody tr')
    if (await rows.count() > 1) { await rows.nth(1).hover(); await page.waitForTimeout(300); await step('3row'); await rows.nth(1).click({ button: 'right' }); await step('4rowmenu'); await page.keyboard.press('Escape') }
  })
}
