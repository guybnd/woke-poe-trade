// Settings saved while a tool had only its kind (the native app once wrote
// them that way): each tool the dock can add fills itself in at the next start,
// draws, and is saved whole.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'
import type { FakeApp } from '../fake-host/app'
import { poe2League, routePoe2 } from './poe2-world'
import { filterFolder, lootFilter } from './loot-filter-kit'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Config = any
const DATA = fileURLToPath(new URL('../../spike/native/crates/settings/data', import.meta.url))
// The dock's own list. The loot filter is the native app's own window.
function offered (game: string): string[] {
  const d = JSON.parse(fs.readFileSync(path.join(DATA, `${game}.json`), 'utf8'))
  return d.tools.filter((t: Config) => t.offered && !d.removed.includes(t.type)).map((t: Config) => t.type)
}

async function flush (app: FakeApp): Promise<Config> {
  app.clearReceived()
  app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
  await app.waitForReceived('CLIENT->MAIN::config-flushed')
  return JSON.parse(app.lastSavedContents()!)
}
/** The same once the page has saved all it filled in. The app joins a save on its way with its own change; the fake one hands it back, and the change is gone. */
async function settled (app: FakeApp): Promise<Config> {
  let now = ''
  await expect.poll(async () => {
    const was = now
    now = JSON.stringify(await flush(app))
    return now === was
  }, { timeout: 25_000, intervals: [700] }).toBe(true)
  return JSON.parse(now)
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`every tool saved bare fills in at the next start (${game})`, async ({ overlay, fakeApp, page }) => {
    test.setTimeout(90_000)
    await page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check'] })
    if (game === 'poe2') await routePoe2(overlay)
    const ids = new Map<string, number>()
    await overlay.boot({
      overlayActive: true,
      game,
      patch: (c: Config) => {
        if (game === 'poe2') poe2League(c)
        const kinds = offered(game)
        c.widgets = c.widgets.filter((w: Config) => !kinds.includes(w.wmType))
        let id = Math.max(...c.widgets.map((w: Config) => w.wmId))
        for (const wmType of kinds) {
          ids.set(wmType, ++id)
          c.widgets.push({ wmId: id, wmType, wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: ['uninitialized'] })
        }
      }
    })
    expect(ids.size).toBeGreaterThan(8)
    // Some load in two steps; the campaign guide is an icon and its card, no window.
    await expect.poll(async () => {
      const saved = await flush(fakeApp)
      const bad: string[] = []
      for (const [type, id] of ids) {
        const text = await page.locator(`#widget-${id}`).innerText({ timeout: 1000 }).catch(() => '')
        const w = saved.widgets.find((w: Config) => w.wmId === id)
        const why = [
          ...text.trim().length < 10 && type !== 'woke-campaign' ? ['draws nothing'] : [],
          ...w.wmFlags.includes('uninitialized') ? ['saved bare'] : [],
          ...!w.anchor ? ['no place saved'] : [],
          ...w.wmWants !== 'show' ? ['shut'] : []
        ]
        if (why.length) bad.push(`${type}: ${why.join(', ')}`)
      }
      return bad
    }, { timeout: 20_000 }).toEqual([])
  })

  // The dock adds a tool with nothing but its kind; the page fills it in. A
  // change sent before the app heard of that has the bare one again.
  test(`a tool opened from the dock for the first time keeps drawing (${game})`, async ({ overlay, fakeApp, page }) => {
    await page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check'] })
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ overlayActive: true, game, patch: (c: Config) => { if (game === 'poe2') poe2League(c) } })
    const type = game === 'poe1' ? 'woke-atlas-strategies' : 'woke-pob-builds'
    // Not flush alone: a save of the page still on its way came back after the new tool and took it off again.
    const c = await settled(fakeApp)
    const wmId = Math.max(...c.widgets.map((w: Config) => w.wmId)) + 1
    c.widgets.push({ wmId, wmType: type, wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: ['uninitialized'] })
    const send = () => { fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } }) }
    send()
    const panel = page.locator(`#widget-${wmId} [data-w-panel]`).first()
    await expect(panel).toBeVisible()
    c.fontSize = 17
    send()
    await page.waitForTimeout(600)
    await expect(panel).toBeVisible()
    const saved = (await flush(fakeApp)).widgets.find((w: Config) => w.wmId === wmId)
    expect(saved).toMatchObject({ wmWants: 'show', wmFlags: ['invisible-on-blur'] })
    expect(saved.anchor).toBeTruthy()
  })

  // The app reads, steps and saves the loot filter itself. A second one on the
  // page held 10 MB, and could have saved over it.
  test(`the page keeps the loot filter's settings and no filter (${game})`, async ({ overlay, fakeApp, page }) => {
    await page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check', 'woke-loot-filter'] })
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({
      overlayActive: true,
      game,
      widgets: [{ ...lootFilter(filterFolder()), ownBase: false, reloadWhenSafe: undefined }],
      patch: (c: Config) => { if (game === 'poe2') poe2League(c) }
    })
    const filter = (c: Config) => c.widgets.find((w: Config) => w.wmType === 'woke-loot-filter')
    // What the saved settings lacked is filled in.
    await expect.poll(async () => filter(await flush(fakeApp)).reloadWhenSafe, { timeout: 20_000 }).toBe(true)
    const c = await flush(fakeApp)
    const w = filter(c)
    w.ownBase = true
    const level = w.neversink.level
    fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } })
    fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::widget-action', payload: { target: `woke-loot-filter:${w.wmId}:stricter` } })
    await page.waitForTimeout(1500)
    const now = filter(await flush(fakeApp))
    expect({ ownBase: now.ownBase, level: now.neversink.level }).toEqual({ ownBase: true, level })
    const asked = fakeApp.received.map(e => JSON.stringify([e.name, e.payload])).filter(t => /"(filter|game-filter)[a-z-]*"/.test(t)).map(t => t.slice(0, 120))
    expect(asked).toEqual([])
    const code = await page.evaluate(() => performance.getEntriesByType('resource').map(r => r.name).filter(n => /WidgetLootFilter/.test(n)))
    expect(code).toEqual([])
  })

  // Campaign has no window: the native dock adds it and opens its page in
  // Settings with one click. Outside a campaign zone that page is all there is to see.
  for (const timer of [false, true]) {
    test(`the first click on Campaign opens its settings, and they stay (${game}, run timer ${timer ? 'there' : 'not there'})`, async ({ overlay, fakeApp, page }) => {
      await page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check'] })
      if (game === 'poe2') await routePoe2(overlay)
      await overlay.boot({
        overlayActive: true,
        game,
        widgets: timer ? [{ wmType: 'woke-run-timer', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 1 }, autoStart: false, expanded: false, run: null, history: [] }] : [],
        patch: (c: Config) => {
          if (game === 'poe2') poe2League(c)
          c.widgets = c.widgets.filter((w: Config) => w.wmType !== 'woke-campaign' && (timer || w.wmType !== 'woke-run-timer'))
        }
      })
      const c = await settled(fakeApp)
      const wmId = Math.max(...c.widgets.map((w: Config) => w.wmId)) + 1
      // As Settings::place and Overlay::open_tool leave them.
      c.widgets.push({ wmId, wmType: 'woke-campaign', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
      const settings = c.widgets.find((w: Config) => w.wmType === 'settings')
      settings.wmWants = 'show'
      settings.wmFlags = [...settings.wmFlags.filter((f: string) => !f.startsWith('settings::page=')), 'settings::page=campaign']
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } })
      const heading = overlay.widget('settings').getByText('Campaign & run timer').first()
      await expect(heading).toBeVisible()
      // The icon's own code comes in after it, PoE 2's route later still.
      await expect.poll(async () => (await flush(fakeApp)).widgets.find((w: Config) => w.wmId === wmId).wmFlags).toEqual(['invisible-on-blur', 'menu::skip'])
      await page.waitForTimeout(1000)
      await expect(heading).toBeVisible()
      const saved = await flush(fakeApp)
      expect(saved.widgets.find((w: Config) => w.wmId === wmId).wmWants).toBe('show')
      // The run timer comes along once, as in today's app: its strip is there after Settings.
      expect(saved.widgets.filter((w: Config) => w.wmType === 'woke-run-timer').map((w: Config) => w.wmWants)).toEqual([timer ? 'hide' : 'show'])
      saved.widgets.find((w: Config) => w.wmType === 'settings').wmWants = 'hide'
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(saved) } })
      await expect(heading).toBeHidden()
      const strip = page.locator('[data-wm-type="woke-run-timer"]').getByText(game === 'poe1' ? 'The Twilight Strand' : 'The Riverbank')
      await (timer ? expect(strip).toBeHidden() : expect(strip).toBeVisible())
    })
  }
}
