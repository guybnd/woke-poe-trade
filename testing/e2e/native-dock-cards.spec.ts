// The native app draws an open icon's card from what the page sends, and says
// what was typed and pressed in it.
import fs from 'fs'
import path from 'path'
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, FIXTURES } from './harness'
import type { FakeApp } from '../fake-host/app'
import { enter, poe2League, routePoe2 } from './poe2-world'
import { clearDocs, firstRead, localIcons, reload, seedWeek, showcaseSite } from './profit-showcase'

const DECKS = 'stacked-decks'
let tick = 6725546
const card = (name: string) => `${tick++} 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{${name}}`
const native = (page: Page) => page.addInitScript(() => { Object.assign((window as unknown as { chrome: object }).chrome ??= {}, { webview: {} }) })

interface Part { k: string, t?: string, u?: number, n?: number, v?: string, tip?: string, over?: true, still?: true, move?: true, r: number[] }
const partsOf = (fakeApp: FakeApp): Part[] => {
  const said = fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').at(-1) as { payload: { icons?: Array<{ id: string, card?: { parts: Part[] } }> } } | undefined
  return said?.payload.icons?.find(i => i.id === DECKS)?.card?.parts ?? []
}
const tell = (fakeApp: FakeApp, payload: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: DECKS, ...payload } } as never) }

test('a price typed in a card: Escape leaves it alone, Enter keeps it', async ({ overlay, fakeApp, page }) => {
  await native(page)
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  await overlay.page.route('**/poe.ninja/poe1/api/economy/current/dense/overviews*', route => route.fulfill({ json: dense }))
  await overlay.boot({
    patch: (config: { widgets: Array<{ wmType: string }> }) => {
      Object.assign(config.widgets.find(w => w.wmType === 'woke-stacked-decks')!, { session: null, seenUntil: 0, hitPopup: false, hitSound: false })
    }
  })
  await overlay.log([card('Rain of Chaos'), card('The Doctor')])
  await expect.poll(() => { tell(fakeApp, { do: 'open', on: true }); return partsOf(fakeApp).some(p => p.t === 'The Doctor') }).toBe(true)
  const price = page.locator('[data-native-card] [data-deck-price]').first()
  const before = await price.textContent()
  const field = () => partsOf(fakeApp).find(p => p.k === 'field')
  const type = async (key: string) => {
    const hit = partsOf(fakeApp).find(p => p.k === 'hit' && /^(Set|Change) your price|Your price/i.test(p.tip ?? '')) ?? partsOf(fakeApp).filter(p => p.k === 'hit' && p.r[0] > 200)[0]
    tell(fakeApp, { do: 'click', arg: String(hit.n) })
    await expect.poll(() => field() != null).toBe(true)
    const box = String(field()!.u)
    for (const v of ['7', '77', '777']) tell(fakeApp, { do: 'type', arg: box, key: v })
    tell(fakeApp, { do: 'press', arg: box, key })
    tell(fakeApp, { do: 'blur', arg: box, key: '' })
    await expect.poll(() => field() == null).toBe(true)
  }
  await type('Escape')
  await page.waitForTimeout(300)
  expect(await price.textContent()).toBe(before)
  await type('Enter')
  await expect(price).not.toHaveText(before!)
})

// ---- The mouse in a card, both games ----

interface Said {
  heldHeard: number
  icons: Array<{ id: string, held?: string | null, card?: { h: number, parts: Part[] }, menu?: Array<{ label: string }> }>
  menu?: { id: string, card: { parts: Part[] } } | null
  tip?: { id: string, n: number, held?: true, card: { parts: Part[] }, words?: Array<{ r: number[], card: { parts: Part[] } }> } | null
}
const GAMES = {
  poe1: { area: 'MapWorldsShapersRealm', name: "The Shaper's Realm", level: 84, form: /Shaper/ },
  poe2: { area: 'Abyss_Pinnacle', name: 'The Well of Souls', level: 79, form: /Kulemak/ }
}
const BOSS = 'boss-runs'
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: right-click, Alt and Log a kill from a card`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    else {
      const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
      await page.route('**/poe.ninja/poe1/api/economy/current/dense/overviews*', route => route.fulfill({ json: dense }))
    }
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-boss-runs' }] })
    const at = GAMES[game]
    await overlay.log([
      `2026/12/24 10:00:00 ${tick++} 1186a8a3 [DEBUG Client 4567] Generating level ${at.level} area "${at.area}" with seed 99`,
      game === 'poe2' ? `2026/12/24 10:00:01 ${tick++} 1186a8a3 [INFO Client 4567] [SCENE] Set Source [${at.name}]` : `2026/12/24 10:00:01 ${tick++} 1186a8a3 [INFO Client 4567] : You have entered ${at.name}.`
    ])
    const said = () => fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').at(-1)?.payload as unknown as Said | undefined
    const icon = () => said()?.icons.find(i => i.id === BOSS)
    const say = (what: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: BOSS, ...what } } as never) }
    const words = (parts: Part[] | undefined) => (parts ?? []).map(p => p.t ?? '').join(' ')

    // Held by its key, as the app has it: the page's card is held too.
    await expect.poll(() => { say({ do: 'open', on: true }); return icon()?.card?.parts.some(p => p.k === 'hit') ?? false }, { timeout: 15_000 }).toBe(true)
    say({ do: 'held', arg: 'key', n: 1 })
    await expect.poll(() => [said()?.heldHeard, icon()?.held]).toEqual([1, 'key'])

    // A drop's right-click: its own menu, off this screen.
    const row = page.locator(`[data-native-card="${BOSS}"] [data-item-tip]`).first()
    const drop = (await row.textContent())!.trim()
    const text = () => icon()!.card!.parts.find(p => p.t === drop)!
    const right = () => { const [x, y] = text().r; say({ do: 'right', at: [500, 400, x + 4, y + 4] }) }
    right()
    await expect.poll(() => said()?.menu?.id).toBe(BOSS)
    expect(words(said()!.menu!.card.parts)).toMatch(/Copy/)
    const box = await page.locator('[data-layer-menu]').boundingBox()
    expect(box!.x + box!.width <= 0 || box!.x >= 1280 || box!.y >= 720 || box!.y + box!.height <= 0, JSON.stringify(box)).toBe(true)
    say({ do: 'menu-shut' })
    await expect.poll(() => said()?.menu ?? null).toBe(null)
    await expect(page.locator('[data-layer-menu]')).toHaveCount(0)

    // The mouse on it: its tooltip. Alt keeps it there while the mouse goes on.
    const hit = icon()!.card!.parts.find(p => { const t = text().r; return p.k === 'hit' && p.r[0] <= t[0] + 2 && p.r[0] + p.r[2] >= t[0] + 2 && p.r[1] <= t[1] + 4 && p.r[1] + p.r[3] >= t[1] + 4 })!
    await overlay.pressHotkey(overlay.config!.overlayKey)
    say({ do: 'hover', arg: String(hit.n) })
    await expect.poll(() => said()?.tip?.n, { timeout: 15_000 }).toBe(hit.n)
    say({ do: 'alt', on: true })
    await expect.poll(() => said()?.tip?.held).toBe(true)
    say({ do: 'hover' })
    await page.waitForTimeout(400)
    expect(said()?.tip).toMatchObject({ n: hit.n, held: true })
    say({ do: 'alt', on: false })
    await expect.poll(() => said()?.tip?.held ?? null).toBe(null)

    // Its menu's Log a kill opens the window on the form.
    say({ do: 'menu', arg: 'Log a kill' })
    const panel = overlay.widget('woke-boss-runs')
    await expect(panel.getByText('Tick what this kill dropped.')).toBeVisible()
    await expect(panel).toContainText(at.form)
    await expect(panel.getByRole('button', { name: 'Cancel', exact: true })).toBeVisible()
  })
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the campaign card held by a click has its buttons`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-campaign', wmWants: 'show' }], overlayActive: true })
    if (game === 'poe2') await overlay.log([...enter('G1_1', 'The Riverbank', 1), ...enter('G1_2', 'Clearfell', 2, 7)])
    else await overlay.replayLog('client-logs/campaign-act1.txt')
    const icon = () => (fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').at(-1)?.payload as unknown as Said | undefined)?.icons.find(i => i.id === 'campaign')
    const say = (what: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'campaign', ...what } } as never) }
    const texts = () => (icon()?.card?.parts ?? []).map(p => p.t ?? p.tip ?? '').join(' | ')
    await expect.poll(() => { say({ do: 'open', on: true }); return icon()?.card?.parts.some(p => p.k === 'wheel') ?? false }, { timeout: 20_000 }).toBe(true)
    expect(texts()).not.toContain('Step done')
    say({ do: 'held', arg: 'click', n: 1 })
    await expect.poll(texts).toContain('Step done')
    say({ do: 'held', arg: '', n: 2 })
    await expect.poll(texts).not.toContain('Step done')
  })
}

// The native app starts with every window shut: the Run timer's too, and it times all the same.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the campaign card has the run's time with the Run timer's window shut`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-campaign', wmWants: 'show', timerPlaced: true }, { wmType: 'woke-run-timer', wmWants: 'hide' }], overlayActive: true })
    if (game === 'poe2') await overlay.log([...enter('G1_1', 'The Riverbank', 1), ...enter('G1_2', 'Clearfell', 2, 7)])
    else await overlay.replayLog('client-logs/campaign-act1.txt')
    const icon = () => (fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').at(-1)?.payload as unknown as Said | undefined)?.icons.find(i => i.id === 'campaign')
    const say = (what: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'campaign', ...what } } as never) }
    const tips = () => (icon()?.card?.parts ?? []).map(p => p.tip ?? '')
    await expect.poll(() => { say({ do: 'open', on: true }); return tips() }, { timeout: 20_000 }).toContain('Open your splits')
  })
}

// The app opens and shuts a window by a change of the settings. The campaign card
// has the time, so only the splits are left to open. A strip that was open when
// the campaign began goes, with nothing coming up by itself.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the app's click opens the Run timer's splits, and the campaign takes an open strip over`, async ({ overlay, fakeApp, page }) => {
    test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')
    await native(page)
    await page.addInitScript(() => { (window as unknown as { wokeNative: string[] }).wokeNative = ['menu', 'price-check'] })
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-campaign', wmWants: 'show', timerPlaced: true }, { wmType: 'woke-run-timer', wmWants: 'hide' }], overlayActive: true })
    const timer = overlay.widget('woke-run-timer')
    const config = async () => {
      fakeApp.clearReceived()
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
      await fakeApp.waitForReceived('CLIENT->MAIN::config-flushed')
      const c = JSON.parse(fakeApp.lastSavedContents()!)
      return { c, w: c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-run-timer') }
    }
    const wants = async () => (await config()).w.wmWants
    const set = async (to: 'show' | 'hide') => {
      const { c, w } = await config()
      w.wmWants = to
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } })
    }
    // Past its start, where an open one counts as clicked.
    await page.waitForTimeout(10_500)
    await set('show')
    await expect(timer.locator('[data-w-strip]')).toBeVisible()
    if (game === 'poe2') await overlay.log([...enter('G1_1', 'The Riverbank', 1), ...enter('G1_2', 'Clearfell', 2, 7)])
    else await overlay.replayLog('client-logs/campaign-act1.txt')
    await expect(timer.locator('[data-w-strip]')).toHaveCount(0)
    await expect.poll(wants).toBe('hide')
    await expect(timer.locator('[data-w-panel]')).toHaveCount(0)
    for (let i = 0; i < 2; i++) {
      await set('show')
      await expect(timer.getByRole('tab', { name: 'Splits' })).toBeVisible()
      await set('hide')
      await expect(timer.getByRole('tab', { name: 'Splits' })).toBeHidden()
      expect(await wants()).toBe('hide')
    }
    // It was open before the campaign took it over: back in a hideout, on its own.
    await overlay.log(game === 'poe2' ? enter('HideoutFelled', 'Felled Hideout', 65, 60) : enter('HideoutLuxurious', 'Luxurious Hideout', 60, 60))
    await expect(timer.locator('[data-w-strip]')).toBeVisible()
    await expect(timer.locator('[data-w-panel]')).toHaveCount(0)
    expect(await wants()).toBe('show')
  })
}

// ---- Charts and tiles that show something for the mouse ----

const lastSaid = (fakeApp: FakeApp) => fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').at(-1)?.payload as unknown as Said | undefined
const wordsOf = (parts: Part[] | undefined) => (parts ?? []).map(p => p.t ?? '').join(' ')

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the Sessions card says what is under the mouse`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    clearDocs(fakeApp)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-session-analytics' }] })
    const icon = () => lastSaid(fakeApp)?.icons.find(i => i.id === 'session-analytics')
    const say = (what: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'session-analytics', ...what } } as never) }
    if (game === 'poe2') await overlay.log([...enter('HideoutFelled', 'Felled Hideout', 65), ...enter('MapHiddenGrotto', 'Hidden Grotto', 79, 7)])
    else await overlay.log([...enter('HideoutLuxurious', 'Luxurious Hideout', 60), ...enter('MapWorldsStrand', 'Strand', 83, 7)])
    await expect.poll(() => { say({ do: 'open', on: true }); return wordsOf(icon()?.card?.parts) }, { timeout: 20_000 }).toContain('This session')
    const tiles = () => icon()!.card!.parts.filter(p => p.k === 'hit' && p.over && p.still)
    expect(tiles().length).toBeGreaterThan(5)
    await expect.poll(async () => {
      for (const t of tiles()) {
        say({ do: 'hover', arg: String(t.n) })
        await page.waitForTimeout(60)
        const tip = lastSaid(fakeApp)?.tip
        if (tip?.n === t.n && wordsOf(tip.card.parts).length > 10) return true
      }
      return false
    }, { timeout: 15_000 }).toBe(true)
    say({ do: 'hover' })
    await expect.poll(() => lastSaid(fakeApp)?.tip ?? null).toBe(null)
  })
}

test('the chart on the Net worth card follows the mouse, and a click keeps its point', async ({ overlay, fakeApp, page }) => {
  test.setTimeout(90_000)
  await native(page)
  clearDocs(fakeApp)
  await localIcons(overlay)
  await showcaseSite(fakeApp)
  try {
    await overlay.boot({ overlayActive: true })
    await firstRead(overlay)
    await page.waitForTimeout(1000)
    seedWeek(fakeApp, 'Strand farm')
    await reload(overlay)
    const icon = () => lastSaid(fakeApp)?.icons.find(i => i.id === 'net-worth')
    const say = (what: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'net-worth', ...what } } as never) }
    const chart = () => icon()?.card?.parts.find(p => p.k === 'hit' && p.move)
    await expect.poll(() => { say({ do: 'open', on: true }); return chart() != null }, { timeout: 20_000 }).toBe(true)
    const n = String(chart()!.n)
    const shown = page.locator('[data-native-card="net-worth"] [data-chart-card]')
    say({ do: 'hover', arg: n })
    say({ do: 'move', arg: n, at: [0.02, 0.5] })
    await expect(shown).toBeVisible()
    const first = await shown.innerText()
    // On its picture too, over what lies under it.
    const last = first.trim().split(/\s+/).at(-1)!
    await expect.poll(() => wordsOf(icon()?.card?.parts.slice(-3))).toContain(last)
    say({ do: 'move', arg: n, at: [0.98, 0.5] })
    await expect.poll(() => shown.innerText()).not.toBe(first)
    // Kept by a click, with the mouse gone; a click beside the chart lets it go.
    say({ do: 'click', arg: n })
    say({ do: 'hover' })
    await page.waitForTimeout(300)
    await expect(shown).toBeVisible()
    say({ do: 'click', arg: '0' })
    await expect(shown).toHaveCount(0)
  } finally { fakeApp.site.reply = null }
})

test('letters the app hands over open one search', async ({ overlay, fakeApp, page }) => {
  await native(page)
  await overlay.boot({ overlayActive: true })
  const say = (arg: string) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'rail', do: 'search-typed', arg } } as never) }
  await expect.poll(() => lastSaid(fakeApp) != null).toBe(true)
  for (const text of ['H', 'He', 'Hea']) say(text)
  const box = overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toHaveValue('Hea')
  await expect(box).toBeFocused()
  await page.keyboard.type('d')
  await expect(box).toHaveValue('Head')
})

// Hide all's key is the app's own: the page is told, and what it draws on the game's tree stops.
test('hiding every panel stops the strategy on the atlas tree', async ({ overlay, fakeApp, page }) => {
  await native(page)
  // Held on to: the native app's own page script sets it too.
  await page.addInitScript(() => { Object.defineProperty(window, 'wokeNative', { get: () => ['tree-marks'], set: () => {} }) })
  // The screen reader's part: a tree is open, with nothing of the plan taken.
  await page.routeWebSocket('**/*', (ws) => {
    const server = ws.connectToServer()
    ws.onMessage((text) => {
      // On the native parts the page also tells the app what shows, in lines of its own.
      if (!String(text).startsWith('{')) { server.send(text); return }
      const { name, payload } = JSON.parse(String(text))
      if (name !== 'CLIENT->MAIN::woke-request' || payload.op !== 'atlas-overlay-fit') { server.send(text); return }
      const data = { ok: true, fit: { zoom: 0.2, ox: 900, oy: 500 }, lit: [], width: 1920, height: 1080 }
      ws.send(JSON.stringify({ name: 'MAIN->CLIENT::woke-response', payload: { id: payload.id, ok: true, data } }))
    })
  })
  // A tree of one passive, beside the start.
  const link = Buffer.from([0, 0, 0, 6, 0, 0, 1, 0, 0, 0, 0])
  const { nodes } = JSON.parse(fs.readFileSync(path.join(FIXTURES, '../../renderer/public/spare-tree/data.json'), 'utf8')) as { nodes: Record<string, { out?: string[] }> }
  const first = nodes[nodes.root.out![0]].out![0]
  link.writeUInt16BE(Number(first), 7)
  await overlay.boot({
    overlayActive: false,
    widgets: [{
      wmType: 'woke-atlas-strategies', wmTitle: 'Atlas strategies', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 2, y: 8 }, dataUrl: '', selectedId: 1,
      strategies: [{ id: 1, name: 'Breach threads', folder: '', league: '', tags: [], treeUrl: `https://www.pathofexile.com/fullscreen-atlas-skill-tree/${link.toString('base64url')}`, threads: [], scarabs: '', device: '', regex: '', notes: '' }]
    } as never]
  })
  const drawn = () => (fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock' && (e.payload as { kind?: string }).kind === 'tree-marks').at(-1) as { payload: { marks: unknown } } | undefined)?.payload.marks != null
  await expect.poll(() => lastSaid(fakeApp) != null).toBe(true)
  fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::widget-action', payload: { target: 'woke-pob-tree-overlay' } } as never)
  await expect.poll(drawn, { timeout: 30_000 }).toBe(true)
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'rail', do: 'panels-hidden', arg: '1' } } as never)
  await expect.poll(drawn).toBe(false)
  // The app writes the note about it itself.
  await expect(page.getByText('Toolkit panels hidden')).toHaveCount(0)
})
