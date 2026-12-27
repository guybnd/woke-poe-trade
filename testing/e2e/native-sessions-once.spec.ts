// Sessions as the native app's own window: the app writes down maps, sessions and deaths, so today's page
// inside it writes none, or each would be there twice.
import fs from 'fs'
import path from 'path'
import { test, expect, openWindow } from './harness'
import { enter as poe2Enter, info as poe2Info, poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')
// It looks at what is kept, so none another file's tests ran on the same fake app.
test.use({ ownApp: true })

const TYPE = 'woke-session-analytics'
const stamp = (d: Date) => {
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}
const at = (s: number) => new Date(Date.now() + s * 1000)
const area = (id: string, seed: string, level: number, d: Date) => `${stamp(d)} 18884906 1186a8a3 [DEBUG Client 34092] Generating level ${level} area "${id}" with seed ${seed}`
const info = (text: string, d: Date) => `${stamp(d)} 18887484 cffb065b [INFO Client 34092] ${text}`
const EVENING = {
  poe1: () => [
    area('HideoutArenaSearingExarch', '1', 60, at(0)), info(': You have entered Searing Hideout.', at(0)),
    area('MapWorldsBeach', '43', 83, at(10)), info(': You have entered Beach.', at(11)), info(': luminyahu has been slain.', at(60)),
    area('HideoutArenaSearingExarch', '1', 60, at(200)), info(': You have entered Searing Hideout.', at(200)),
    area('MapWorldsStrand', '44', 83, at(210)), info(': You have entered Strand.', at(211))
  ],
  poe2: () => [
    ...poe2Enter('HideoutFelled', 'Felled Hideout', 65, 1, at(0)),
    ...poe2Enter('MapRiverhold', 'Riverhold', 79, 43, at(10)), poe2Info(': luminyahu has been slain.', at(60)),
    ...poe2Enter('HideoutFelled', 'Felled Hideout', 65, 1, at(200)),
    ...poe2Enter('MapSeepage', 'Seepage', 79, 44, at(210))
  ]
}

for (const game of ['poe1', 'poe2'] as const) {
  // The second run shows that the evening is one the page would write down.
  for (const native of [true, false]) {
    test(`an evening of maps with a death: ${native ? 'nothing of it is written by the page' : 'written by the page, where the window is its own'} (${game})`, async ({ overlay, fakeApp, page }) => {
      const home = fakeApp.opts.userData
      const kept = () => ['woke-death-recap', 'woke-death-recap-poe2', 'woke-docs/session-story', 'woke-docs/session-story-poe2', 'woke-docs/map-history', 'woke-docs/map-history-poe2']
        .filter(d => fs.existsSync(path.join(home, d))).flatMap(d => fs.readdirSync(path.join(home, d)).map(f => `${d}/${f}`))
      for (const f of kept()) fs.rmSync(path.join(home, f))
      await page.addInitScript(own => { (window as unknown as { wokeNative: string[] }).wokeNative = ['menu', 'price-check', ...own] }, native ? [TYPE] : [])
      if (game === 'poe2') await routePoe2(overlay)
      await overlay.boot({ game, overlayActive: true, patch: c => { if (game === 'poe2') poe2League(c); openWindow(TYPE)(c) }, widgets: [{ wmType: 'woke-net-worth' }] })
      const loaded = () => page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetSessionAnalytics')))
      if (!native) await expect.poll(loaded, { timeout: 20_000 }).toBe(true)
      await page.waitForTimeout(800)
      fakeApp.focusGame(true)
      await overlay.log(EVENING[game]())
      if (native) {
        await page.waitForTimeout(3000)
        expect(kept()).toEqual([])
        expect(await loaded()).toBe(false)
      } else {
        await expect.poll(() => kept().length, { timeout: 20_000 }).toBeGreaterThan(1)
      }
    })
  }
}
