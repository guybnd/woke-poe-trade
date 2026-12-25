import fs from 'fs'
import { test } from './harness'
import { dump } from './zz-lib'
import { routePoe2, poe2League } from './poe2-world'
const OUT = '/home/user/cmp/today-search'
fs.mkdirSync(OUT, { recursive: true })
const Q: Record<string, string[]> = {
  poe1: ['', '?', 'headhunter', 'mageblood', 'divine', 'leather belt', 'lightning strike', 'vaal grace', "watcher's eye", 'the doctor', 'craiceann', 'fire resistance', 'life gem', '50d/c', 'vendor recipe', 'shaper', 'settings', 'oriath', 'boots', 'zzqx', 'allelopathy'],
  poe2: ['', '?', 'headhunter', 'ingenuity', 'fireball', 'divine', 'heavy belt', 'iron rune', 'waystone', 'arbiter', 'life', 'zzqx', 'corpsewade']
}
test.use({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 2 }); test.setTimeout(240000)
for (const g of ['poe1', 'poe2'] as const) test(g, async ({ overlay }) => {
  const page = overlay.page
  if (g === 'poe2') await routePoe2(overlay)
  else await page.route(/dense\/overviews/, r => r.fulfill({ contentType: 'application/json', body: fs.readFileSync('/home/user/fx/dense-search.json') }))
  await overlay.boot({ game: g, widgets: [{ wmType: 'woke-market-tracker', wmTitle: 'Market' }], patch: g === 'poe2' ? poe2League : undefined })
  await overlay.pressHotkey('Ctrl + Space')
  const p = overlay.widget('woke-search'), box = p.getByRole('textbox', { name: 'Search', exact: true })
  await page.waitForTimeout(4000)
  await box.fill('mageblood'); await p.getByText('Prices loading').waitFor({ state: 'hidden', timeout: 60000 }).catch(() => console.log('still loading')); await page.waitForTimeout(1500)
  for (const q of Q[g]) { await box.fill(q, { timeout: 5000 }); await page.waitForTimeout(700); const n = `${OUT}/${q.replace(/[^a-zA-Z0-9]/g, '_')}-${g}`
    console.log(q); await page.screenshot({ path: n + '.png' }); fs.writeFileSync(n + '.json', JSON.stringify(await dump(page))) }
})
