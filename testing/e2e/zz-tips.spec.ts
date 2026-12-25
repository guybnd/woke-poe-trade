import fs from 'fs'
import { test } from './harness'
import { dump } from './zz-lib'
import { routePoe2, poe2League } from './poe2-world'
const OUT = '/home/user/cmp/today-tips'; fs.mkdirSync(OUT, { recursive: true })
const N: Record<string, string[]> = JSON.parse(fs.readFileSync('/home/user/cmp/tipnames.json', 'utf8'))
test.use({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 2 }); test.setTimeout(240000)
for (const g of ['poe1', 'poe2'] as const) test(g, async ({ overlay }) => {
  const page = overlay.page
  if (g === 'poe2') await routePoe2(overlay)
  else await page.route(/dense\/overviews/, r => r.fulfill({ contentType: 'application/json', body: fs.readFileSync('/home/user/fx/dense-search.json') }))
  await overlay.boot({ game: g, widgets: [{ wmType: 'woke-market-tracker', wmTitle: 'Market' }], patch: g === 'poe2' ? poe2League : undefined })
  await overlay.pressHotkey('Ctrl + Space')
  const p = overlay.widget('woke-search'), box = p.getByRole('textbox', { name: 'Search', exact: true })
  await page.waitForTimeout(4000)
  await box.fill('mageblood'); await p.getByText('Prices loading').waitFor({ state: 'hidden', timeout: 40000 }).catch(() => console.log('still loading'))
  for (const [i, q] of N[g].entries()) { try { await box.fill(q, { timeout: 5000 }); await page.waitForTimeout(500)
    await page.mouse.move(5, 5); await p.getByText(q, { exact: true }).first().hover({ timeout: 3000 }); await page.waitForTimeout(600)
    const n = `${OUT}/${g}-${String(i).padStart(2, '0')}`; const bb = await page.getByRole('tooltip').boundingBox({ timeout: 1500 }); await page.screenshot({ path: n + '.png', clip: bb! }); fs.writeFileSync(n + '.json', JSON.stringify(await dump(page))); console.log(i, q)
  } catch (e) { console.log('MISS', q, String(e).slice(0, 80)) } }
})
