// Pictures for the website where a spec's own snapshot shows the feature badly
// (one row, a price of nothing, the wrong item): the same windows, set up the
// way a player would have them. Only runs for the pictures (WOKE_SITE_SHOTS,
// see site-snap.ts), never with the checks.
import fs from 'node:fs'
import path from 'node:path'
import type { Page } from '@playwright/test'
import { test, expect, FIXTURES, tempDir } from './harness'
import type { Overlay } from './harness'
import { CATALYSED_RING, POE2_LEAGUE, enter, info, poe2Item, poe2League, routePoe2 as recordedPoe2 } from './poe2-world'
import { liveDense, liveExchange } from './site-dress'
import { liveNinjaPoe2, siteDir } from './site-snap'
import { clearDocs, firstRead, localIcons, showcaseSite } from './profit-showcase'

test.skip(!siteDir, 'Takes the website\'s pictures')
test.describe.configure({ mode: 'parallel' })
test.setTimeout(200_000)
// Stash sync's state stays in main: a worker of its own.
test.use({ ownApp: true })

/* eslint-disable @typescript-eslint/no-explicit-any */
type Game = 'poe1' | 'poe2'
const GAMES: Game[] = ['poe1', 'poe2']
const SLOW = { timeout: 30_000 }
const away = (overlay: Overlay) => overlay.page.mouse.move(1900, 1070)

// The specs' PoE 2 world with today's prices: poe.ninja's recorded lists come
// off, so every scene has one divine rate and `worth` below agrees with it.
async function routePoe2 (overlay: Overlay, opts?: Parameters<typeof recordedPoe2>[1]) {
  const trade = await recordedPoe2(overlay, opts)
  await overlay.page.unroute('**/poe.ninja/poe2/api/economy/exchange/current/overview*')
  await overlay.page.unroute('**/poe.ninja/poe2/api/economy/stash/current/item/overview*')
  return trade
}
const livePoe1 = (page: Page) => page.route('**/dense/overviews*', async route => route.fulfill({ json: await liveDense() }))

async function backdrop (overlay: Overlay, file: string) {
  const data = fs.readFileSync(path.join(FIXTURES, 'screens', 'frames', file)).toString('base64')
  await overlay.page.evaluate(url => {
    document.documentElement.style.minHeight = '100vh'
    document.documentElement.style.background = `#000 url(${url}) center / cover no-repeat`
  }, `data:image/jpeg;base64,${data}`)
}

// Today's price of a unique in divines, by poe.ninja.
async function worth (game: Game, type: string, name: string): Promise<number> {
  if (game === 'poe2') {
    const body = JSON.parse(await liveNinjaPoe2(`https://poe.ninja/poe2/api/economy/stash/current/item/overview?league=x&type=${type}`))
    return body.lines.find((l: any) => l.name === name)?.primaryValue ?? 1
  }
  const dense = await liveDense()
  const div = dense.currencyOverviews[0].lines.find((l: any) => l.name === 'Divine Orb').chaos
  const rows = [...dense.currencyOverviews, ...dense.itemOverviews].flatMap((o: any) => o.type === type ? o.lines : [])
  // Its plain version: a six-link's price is not what the lists show.
  const own = rows.filter((l: any) => l.name === name).map((l: any) => l.chaos)
  return (own.length ? Math.min(...own) : div) / div
}
const round = (n: number) => n >= 10 ? Math.round(n) : Number(n.toPrecision(2))
// Chaos to a divine in PoE 1, exalts in PoE 2.
async function small (game: Game): Promise<number> {
  if (game === 'poe1') return (await liveDense()).currencyOverviews[0].lines.find((l: any) => l.name === 'Divine Orb').chaos
  return JSON.parse(await liveNinjaPoe2('https://poe.ninja/poe2/api/economy/exchange/current/overview?league=x&type=Currency')).core.rates.exalted
}

const gameFocus = { name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } }
for (const game of GAMES) {
  test(`${game}: a pinned price check over the game`, async ({ overlay, fakeApp }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    if (game === 'poe1') await backdrop(overlay, 'submerged-passage.jpg')
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt')
    const { page } = overlay
    const pin = page.getByTestId('price-window-pin')
    await expect(pin).toBeVisible(SLOW)
    await page.locator('#price-window').getByRole('button', { name: /^Search$/ }).first().click()
    await page.waitForTimeout(3000)
    await pin.click()
    await page.mouse.move(2, 2)
    await overlay.moveMouse(2, 2)
    fakeApp.sendToOverlay(gameFocus as never)
    fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined } as never)
    // Set to 80% in Settings; its default is lighter than a small picture can show.
    await page.locator('[data-price-pinned]').evaluate(el => { (el as HTMLElement).style.opacity = '0.8' })
    await overlay.snap(`${game} pinned check in game`)
  })
}

test('poe1: a map\'s mods rated for a build', async ({ overlay }) => {
  await overlay.boot({
    widgets: [{
      wmType: 'woke-map-mods',
      activeProfile: 1,
      profiles: [{
        id: 1,
        name: 'Lightning Arrow',
        mins: {},
        highlight: 'good',
        ratings: {
          'Players cannot Regenerate Life, Mana or Energy Shield': 'bad',
          'Players have #% to all maximum Resistances': 'warn',
          'Area contains two Unique Bosses': 'good'
        }
      }]
    } as never]
  })
  await overlay.copyItem('items/map-rare-t16-deadly.txt', 'Alt + M')
  await expect(overlay.widget('woke-map-check')).toContainText('Cemetery', SLOW)
  await away(overlay)
  await overlay.snap('poe1 map check rated')
})

test('poe1: Blight and Harvest in the League mechanics window', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-mechanics' }] })
  const w = overlay.widget('woke-mechanics')
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.getByRole('button', { name: /League mechanics/ }).first().click()
  for (const tab of ['Blight', 'Harvest']) {
    await w.getByRole('tab', { name: new RegExp(tab, 'i') }).first().click()
    await overlay.page.waitForTimeout(1200)
    await away(overlay)
    await overlay.snap(`poe1 mechanics ${tab}`)
  }
})

// Seven acts into a run, a bit ahead of the best one.
for (const game of GAMES) {
  test(`${game}: the run timer in the middle of a run`, async ({ overlay }) => {
    const MIN = 60_000
    const best = game === 'poe1' ? [31, 34, 38, 29, 33, 27, 36, 30, 28, 35] : [52, 58, 63, 66, 41, 47]
    const now = game === 'poe1' ? [29, 35, 34, 28, 31, 28] : [48, 60, 57]
    const levels = game === 'poe1' ? [13, 22, 32, 39, 45, 49, 54, 59, 63, 67] : [16, 29, 41, 50, 58, 64]
    const splits = (mins: number[]) => mins.map((_, i) => ({ act: i + 1, totalMs: mins.slice(0, i + 1).reduce((a, b) => a + b, 0) * MIN + (i * 17 % 60) * 1000, level: levels[i], townMs: (i + 1) * 4 * MIN, afkMs: 0, bothMs: 0 }))
    const sum = (mins: number[]) => mins.reduce((a, b) => a + b, 0) * MIN
    const T0 = Date.now() - 3 * 86_400_000
    const base = { charName: 'Tarnhollow', className: game === 'poe1' ? 'Slayer' : 'Titan', marks: [], townMs: 0, townSinceMs: null }
    const old = { ...base, id: T0, startedAt: T0, elapsedMs: sum(best) + 41_000, runningSince: null, act: best.length, zone: '', zoneSinceMs: 0, level: levels.at(-1), splits: splits(best), finished: true, endedAt: T0 + sum(best) }
    const run = { ...base, id: T0 + 1, startedAt: Date.now() - sum(now) - 11 * MIN, elapsedMs: sum(now) + 11 * MIN + 24_000, runningSince: null, act: now.length + 1, zone: game === 'poe1' ? 'The Dread Thicket' : 'Kriar Village', zoneSinceMs: sum(now) + 6 * MIN, level: levels[now.length], splits: splits(now), finished: false, endedAt: null }
    const runs = { run, history: [old], compareTo: null, lastLogAt: Date.now(), timelineTrash: [] }
    await overlay.boot({
      game,
      patch: game === 'poe2' ? poe2League : undefined,
      overlayActive: true,
      widgets: [{ wmType: 'woke-campaign', wmWants: 'show' } as never, { wmType: 'woke-run-timer', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 6 }, autoStart: false, charName: '', expanded: true, compareTo: null, subSplits: true, run: null, history: [], ...(game === 'poe1' ? runs : { poe2: runs }) } as never]
    })
    await expect(overlay.widget('woke-run-timer')).toContainText('PB', SLOW)
    await away(overlay)
    await overlay.page.waitForTimeout(600)
    await overlay.snap(`${game} run timer mid run`)
  })
}

test('poe2: an evening of maps in Map history', async ({ overlay }) => {
  const MIN = 60_000
  // Area, name, area level (79 is tier 15), minutes in it, deaths.
  const maps: Array<[string, string, number, number, number]> = [
    ['MapVaalFactory', 'Vaal Factory', 79, 6, 0], ['MapSteppe', 'Steppe', 78, 5, 0], ['MapRiverhold', 'Riverhold', 79, 7, 1], ['MapGrimhaven', 'Grimhaven', 79, 4, 0],
    ['MapRazedFields', 'Razed Fields', 80, 5, 0], ['MapVaalCity', 'Vaal City', 79, 8, 2], ['MapRugosa', 'Rugosa', 79, 5, 0], ['MapCrypt', 'Crypt', 80, 6, 0]
  ]
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-session-analytics', wmWants: 'show' as const }], overlayActive: true })
  let t = Date.now() - (maps.reduce((n, m) => n + m[3] + 1.5, 0) + 3) * MIN
  const hideout = () => enter('HideoutFelled', 'Felled Hideout', 65, 1, new Date(t))
  const lines = [...hideout(), info(': Tarnhollow (Titan) is now level 92', new Date(t + 1000))]
  for (const [i, [id, name, level, mins, deaths]] of maps.entries()) {
    t += 1.5 * MIN
    lines.push(...enter(id, name, level, 20 + i, new Date(t)))
    for (let d = 0; d < deaths; d++) lines.push(info(': Tarnhollow has been slain.', new Date(t + (d + 2) * MIN)))
    t += mins * MIN + i * 7000
    lines.push(...hideout())
  }
  await overlay.log(lines)
  const panel = overlay.widget('woke-session-analytics')
  await panel.getByRole('tab', { name: 'Map history' }).click()
  await expect(panel.locator('[data-map-row]').nth(5)).toBeVisible(SLOW)
  await away(overlay)
  await overlay.page.waitForTimeout(600)
  await overlay.snap('poe2 maps this evening')
})

test('poe2: the campaign guide a few zones in', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-campaign', wmWants: 'show' }], overlayActive: true })
  const t = Date.now() - 40 * 60_000
  const at = (min: number) => new Date(t + min * 60_000)
  await overlay.log([
    ...enter('G1_1', 'The Riverbank', 1, 1, at(0)), info(': Tarnhollow (Warrior) is now level 2', at(4)),
    ...enter('G1_town', 'Clearfell Encampment', 15, 1, at(6)), ...enter('G1_2', 'Clearfell', 2, 2, at(9)), info(': Tarnhollow (Warrior) is now level 5', at(18)),
    ...enter('G1_4', 'The Grelwood', 4, 3, at(22))
  ])
  const icon = overlay.dockIcon('campaign')
  await expect(icon).toBeVisible(SLOW)
  await overlay.hoverDockIcon('campaign')
  await expect(icon).toContainText('The Grelwood')
  await overlay.page.waitForTimeout(600)
  await overlay.snap('poe2 campaign in the Grelwood')
})

test('poe1: an unidentified jewel, one of many', async ({ overlay, fakeApp }) => {
  const saved = fakeApp.game.cursor
  try {
    await overlay.boot()
    // No art to read: the mouse is off the game window.
    fakeApp.game.cursor = { x: fakeApp.game.bounds.x + fakeApp.game.bounds.width + 50, y: 600 }
    await overlay.copyItem(['Item Class: Jewels', 'Rarity: Unique', 'Crimson Jewel', '--------', 'Item Level: 84', '--------', 'Unidentified', '--------', 'Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.'].join('\n'))
    await expect(overlay.widget('price-check').getByTestId('unid-picker').locator('button').nth(5)).toBeVisible(SLOW)
    await overlay.page.waitForTimeout(1500)
    await away(overlay)
    await overlay.snap('poe1 unidentified jewel')
  } finally { fakeApp.game.cursor = saved }
})

// Ten instant buyouts of a rare ring, cheapest first.
const ASKS: Record<Game, Array<[amount: number, currency: string]>> = {
  poe1: [[60, 'chaos'], [65, 'chaos'], [75, 'chaos'], [80, 'chaos'], [80, 'chaos'], [100, 'chaos'], [120, 'chaos'], [150, 'chaos'], [1, 'divine'], [1.5, 'divine']],
  poe2: [[45, 'exalted'], [50, 'exalted'], [50, 'exalted'], [60, 'exalted'], [75, 'exalted'], [80, 'exalted'], [100, 'exalted'], [150, 'exalted'], [1, 'divine'], [1.5, 'divine']]
}
async function buyouts (page: Page) {
  const headers = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
  const token = (i: number) => {
    const b64 = (o: object) => Buffer.from(JSON.stringify(o)).toString('base64url')
    return `${b64({ alg: 'none' })}.${b64({ exp: Math.floor(Date.now() / 1000) + 3600, n: i })}.x`
  }
  await page.route('**/api/trade/search/**', route => route.fulfill({ headers, json: { id: 'q', total: ASKS.poe1.length, result: ASKS.poe1.map((_, i) => `r${i}`) } }))
  await page.route('**/api/trade/fetch/**', route => {
    const ids = decodeURIComponent(new URL(route.request().url()).pathname.split('/').pop()!).split(',')
    return route.fulfill({
      headers,
      json: {
        result: ids.map(id => {
          const i = Number(id.slice(1))
          const [amount, currency] = ASKS.poe1[i]
          return { id, item: { ilvl: 84 }, listing: { indexed: new Date().toISOString(), fee: 900 + i * 130, hideout_token: token(i), price: { amount, currency }, account: { name: `seller${i}`, lastCharacterName: `seller${i}c` } } }
        })
      }
    })
  })
}
for (const game of GAMES) {
  test(`${game}: the Travel button on a listing`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay, { listings: ASKS.poe2.map(([amount, currency], i) => ({ amount, currency, seller: `seller${i}`, fee: 900 + i * 130 })) })
    else await buyouts(overlay.page)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt')
    const panel = overlay.widget('price-check')
    await panel.getByRole('button', { name: /^Search$/ }).first().click(SLOW)
    const row = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)').nth(2)
    await expect(row).toBeVisible(SLOW)
    await overlay.page.waitForTimeout(1500)
    await row.locator('.w-pc-price').hover()
    await expect(row.locator('.w-pc-travel-label')).toBeVisible()
    await overlay.snap(`${game} travel to seller`)
  })
}

// A few evenings of trades: name, how many, price, and whether you bought it.
const TRADES: Record<Game, Array<[hours: number, who: string, item: string, qty: number, amount: number, currency: string, buy?: true]>> = {
  poe1: [
    [0.6, 'Tarnhollow', 'The Taming Prismatic Ring', 1, 45, 'Chaos Orb'], [1.4, 'NettleKing', 'Orb of Annulment', 12, 140, 'Chaos Orb'], [2.1, 'Vexmoor', "Kaom's Heart Glorious Plate", 1, 60, 'Chaos Orb', true],
    [22, 'OldBrass', 'Ashes of the Stars Onyx Amulet', 1, 30, 'Chaos Orb'], [23, 'SableFinch', 'Divine Orb', 3, 690, 'Chaos Orb', true], [24.5, 'Hexwright', "Precursor's Emblem Prismatic Ring", 1, 1, 'Divine Orb'],
    [46, 'CinderJack', 'Vaal Orb', 60, 75, 'Chaos Orb'], [47, 'Mossgrave', 'Stacked Deck', 100, 190, 'Chaos Orb'], [49, 'BriarStag', "Zana's Ingenuity Prismatic Ring", 1, 180, 'Chaos Orb']
  ],
  poe2: [
    [0.5, 'QuietMire', 'Astramentis Stellar Amulet', 1, 200, 'Exalted Orb'], [1.2, 'PaleHarrow', 'Orb of Annulment', 6, 2.5, 'Divine Orb'], [2.4, 'DuneCartographer', "Xoph's Blood Amber Amulet", 1, 68, 'Exalted Orb', true],
    [21, 'KettleWitch', 'Vaal Orb', 40, 180, 'Exalted Orb'], [22.5, 'Holloway', "Safrin's Resolve Ring", 1, 5, 'Divine Orb'], [25, 'IronQuill', 'Chaos Orb', 60, 2.4, 'Divine Orb', true],
    [45, 'Thornapple', 'Original Sin Amethyst Ring', 1, 100, 'Exalted Orb'], [48, 'Copperfield', "Gemcutter's Prism", 30, 80, 'Exalted Orb']
  ]
}
for (const game of GAMES) {
  test(`${game}: the trade log after a few evenings`, async ({ overlay, fakeApp }) => {
    const league = game === 'poe1' ? 'Testleague' : POE2_LEAGUE
    const perDiv = await small(game)
    const divine = game === 'poe1' ? perDiv : JSON.parse(await liveNinjaPoe2('https://poe.ninja/poe2/api/economy/exchange/current/overview?league=x&type=Currency')).core.rates.chaos
    const dir = path.join(fakeApp.opts.userData, game === 'poe1' ? 'woke-trades' : 'woke-trades-poe2')
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, `${league}.json`), JSON.stringify(TRADES[game].map(([hours, who, item, qty, amount, currency, buy], i) => ({
      id: `t-${i}`,
      dir: buy ? 'buy' : 'sell',
      who,
      item,
      qty,
      price: { amount, currency },
      chaos: Math.round(currency === 'Divine Orb' ? amount * divine : currency === 'Exalted Orb' ? amount / perDiv * divine : amount),
      divine,
      league,
      at: Date.now() - hours * 3_600_000
    }))))
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, overlayActive: true, widgets: [{ wmType: 'woke-trade', ping: false, wmWants: 'show', tab: 'log' } as never] })
    const trade = overlay.widget('woke-trade')
    await expect(trade.locator('[data-log-row]')).toHaveCount(TRADES[game].length, SLOW)
    await overlay.page.waitForTimeout(1500)
    await away(overlay)
    await overlay.snap(`${game} trade log`)
  })
}

test('poe2: the drop counter\'s card in a map', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    widgets: [{
      wmType: 'woke-drop-counter',
      wmFlags: ['invisible-on-blur'],
      wmTitle: 'Drop counter',
      anchor: { pos: 'cc', x: 50, y: 50 },
      items: [{ type: '', name: 'Divine Orb', drops: [3, 11, 26] }, { type: '', name: 'Orb of Annulment', drops: [8, 19, 24, 30] }, { type: '', name: 'Perfect Exalted Orb', drops: [21] }],
      maps: 31,
      autoCountMaps: true,
      layout: 'list',
      hotkey: null
    } as never]
  })
  const icon = overlay.dockIcon('drop-counter')
  await overlay.log([...enter('HideoutFelled', 'Felled Hideout', 65), ...enter('MapCrypt', 'Crypt', 79, 11)])
  await expect(icon).toBeVisible(SLOW)
  await overlay.hoverDockIcon('drop-counter')
  await expect(icon.getByRole('button', { name: 'Add one Divine Orb' })).toBeVisible(SLOW)
  await overlay.snap('poe2 drop counter in a map')
})

test('poe2: a death four minutes into a map', async ({ overlay, fakeApp }) => {
  fs.rmSync(path.join(fakeApp.opts.userData, 'woke-death-recap-poe2'), { recursive: true, force: true })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-map-mods' }] })
  const icon = overlay.dockIcon('death-recap')
  await overlay.log(enter('HideoutFelled', 'Felled Hideout', 65))
  await overlay.page.waitForTimeout(4000)
  await overlay.copyItem(poe2Item('RareWaystoneT15Corrupted'), 'Alt + M')
  await expect(overlay.page.locator('body')).toContainText('more Monster Life', SLOW)
  overlay.app.focusGame(true)
  await overlay.page.waitForTimeout(300)
  // As in poe2-tools.spec.ts: a fresh map until the log is followed.
  for (let i = 0; i < 4 && !(await icon.isVisible()); i++) {
    const later = (sec: number) => new Date(Date.now() + (i * 300 + sec) * 1000)
    await overlay.log([...enter('MapCrypt', 'Crypt', 79, 42 + i, later(0)), info(': Exile_one has been slain.', later(247))])
    await icon.waitFor({ state: 'visible', timeout: 4000 }).catch(() => {})
  }
  const card = overlay.page.locator('[data-death-card]')
  await expect(async () => {
    await overlay.hoverDockIcon('death-recap')
    await expect(card).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  await expect(card).toContainText('Crypt')
  await overlay.snap('poe2 death recap in a map')
})

for (const game of GAMES) {
  test(`${game}: the glance bar four minutes into a map`, async ({ overlay }) => {
    const start = Date.now() - 251_000
    const when = (sec: number) => new Date(start + sec * 1000)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({
      ...(game === 'poe2' ? { game } : {}),
      patch: (c: any) => {
        if (game === 'poe2') poe2League(c)
        const w = c.widgets.find((w: any) => w.wmType === 'woke-session-story')
        Object.assign(w, { glance: true, glanceFields: ['map', 'time', 'deaths', 'mechanics', 'maps', 'session'], glanceShow: 'game', glancePos: { x: 0.5, y: 0.3 } })
      }
    })
    const at = (sec: number) => {
      const d = when(sec)
      const p = (n: number) => String(n).padStart(2, '0')
      return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} 3725546 1186a8a3`
    }
    const log = (t: string, area: string, name: string, level: number) => [`${t} [DEBUG Client 25552] Generating level ${level} area "${area}" with seed ${level}`, `${t} [INFO Client 25552] : You have entered ${name}.`]
    if (game === 'poe1') {
      await backdrop(overlay, 'cave-fight.jpg')
      await overlay.log([...log(at(-60), 'HideoutArenaSearingExarch', 'Searing Hideout', 60), ...log(at(0), 'MapWorldsStrand', 'Strand', 83), `${at(70)} [INFO Client 25552] Einhar, Beastmaster: Hello there.`, `${at(130)} [INFO Client 25552] : Tarnhollow has been slain.`])
    } else {
      await overlay.log([...enter('HideoutFelled', 'Felled Hideout', 65, 1, when(-60)), ...enter('MapCrypt', 'Crypt', 79, 11, when(0)), info(': Exile_one has been slain.', when(130))])
    }
    const bar = overlay.page.locator('[data-glance-bar]')
    await expect(bar.locator('[data-glance-map]')).toContainText(game === 'poe1' ? 'Strand' : 'Crypt', SLOW)
    await overlay.page.waitForTimeout(1500)
    await overlay.snap(`${game} glance bar in a map`)
  })
}

test('poe2: a build\'s loot filter rules, the build in use', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    overlayActive: true,
    widgets: [
      { wmType: 'woke-pob-builds', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir: path.join(FIXTURES, 'pob-poe2'), pobExe: '', pinned: [], activeBuild: null, followChars: {}, fieldsGame: 'poe2' } as never,
      { wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'] } as never
    ]
  })
  await overlay.widget('woke-pob-builds').getByText('Flameblast Gemling').first().click(SLOW)
  const detail = overlay.page.locator('[data-w-panel]').filter({ hasText: 'Open in PoB' })
  await detail.locator('[data-build-use]').click()
  await detail.getByRole('tab', { name: 'Filter' }).click()
  await detail.locator('[data-build2-rule="bases"]').getByRole('switch').click()
  await overlay.page.waitForTimeout(800)
  await away(overlay)
  await overlay.snap('poe2 build filter in use')
})

test('poe2: Boss runs, a boss opened', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-boss-runs', wmWants: 'show' } as never] })
  const panel = overlay.widget('woke-boss-runs')
  await expect(panel.getByText('Needs data')).toBeVisible(SLOW)
  await overlay.page.waitForTimeout(2000)
  await panel.getByText('The King in the Mists', { exact: true }).first().click()
  await overlay.page.waitForTimeout(800)
  await away(overlay)
  await overlay.snap('poe2 boss runs, a boss')
})

test('poe2: a normal amulet lists its uniques', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(['Item Class: Amulets', 'Rarity: Normal', 'Stellar Amulet', '--------', 'Requires: Level 25', '--------', 'Item Level: 80', '--------', '{ Implicit Modifier — Attribute }', '+6(5-7) to all Attributes'].join('\n'))
  await expect(overlay.page.getByRole('button', { name: /Uniques on Stellar Amulet/ })).toBeVisible(SLOW)
  await overlay.page.waitForTimeout(2500)
  await away(overlay)
  await overlay.snap('poe2 uniques on an amulet')
})

// A stash's public tabs in PoE 2 as the trade site sends them: [kind, name,
// base, how many, tab, your ask in divines (0: just stored), days up].
type Held = [kind: 'Currency' | 'UniqueAccessories' | 'UniqueJewels', name: string, n: number, tab: string, by?: number, days?: number]
const HELD: Held[] = [
  ['Currency', 'Divine Orb', 14, 'cur'], ['Currency', 'Exalted Orb', 412, 'cur'], ['Currency', 'Chaos Orb', 96, 'cur'], ['Currency', 'Orb of Annulment', 9, 'cur'], ['Currency', 'Vaal Orb', 71, 'cur'],
  ['Currency', 'Perfect Chaos Orb', 2, 'cur'], ['Currency', 'Greater Exalted Orb', 38, 'cur'], ['Currency', "Gemcutter's Prism", 44, 'cur'], ['Currency', 'Orb of Chance', 12, 'cur'],
  ['UniqueAccessories', "Safrin's Resolve", 1, 'shop', 1.05, 2], ['UniqueAccessories', "Zaida's Longevity", 1, 'shop', 0.95, 1], ['UniqueAccessories', 'Astramentis', 1, 'shop', 1.1, 5], ['UniqueAccessories', 'Original Sin', 1, 'shop', 1.4, 16],
  ['UniqueAccessories', "Xoph's Blood", 1, 'shop', 1, 0.3], ['UniqueAccessories', 'Yoke of Suffering', 1, 'shop', 1.3, 9], ['UniqueJewels', 'Heart of the Well', 1, 'shop', 0.95, 3], ['UniqueJewels', 'Megalomaniac', 1, 'shop', 1.15, 0.8]
]
// The last sales: list, name, times today's price, hours ago.
const SOLD2: Array<[kind: 'UniqueAccessories' | 'UniqueJewels', name: string, by: number, hours: number]> = [
  ['UniqueAccessories', "Xoph's Blood", 0.95, 1.2], ['UniqueJewels', 'Heart of the Well', 1.1, 2.6], ['UniqueAccessories', 'Astramentis', 1, 4], ['UniqueAccessories', "Zaida's Longevity", 1.25, 5.5],
  ['UniqueAccessories', 'Yoke of Suffering', 0.9, 21], ['UniqueJewels', 'Megalomaniac', 1.05, 23], ['UniqueAccessories', "Safrin's Resolve", 1, 26], ['UniqueAccessories', 'Original Sin', 0.92, 47], ['UniqueJewels', 'Heart of the Well', 1, 49]
]
test('poe2: Net worth and Listed from the public tabs', async ({ overlay, fakeApp }) => {
  const now = Date.now()
  const lists: Record<string, any> = {}
  for (const type of ['Currency', 'UniqueAccessories', 'UniqueJewels']) {
    lists[type] = JSON.parse(await liveNinjaPoe2(`https://poe.ninja/poe2/api/economy/${type === 'Currency' ? 'exchange/current' : 'stash/current/item'}/overview?league=x&type=${type}`))
  }
  const { exalted, chaos } = lists.Currency.core.rates
  // What poe.ninja has falling today, by the app's own rule (ledger.ts
  // worthSelling), a stack worth about 1.5 divines of each.
  const move = (g: number[], days: number) => (1 + g[6] / 100) / (1 + g[6 - days] / 100) - 1
  const falling: Held[] = lists.Currency.lines
    .filter((l: any) => l.primaryValue >= 0.01 && l.sparkline?.data?.length === 7 && l.sparkline.data.every((v: any) => v != null) && move(l.sparkline.data, 1) <= -0.055 && move(l.sparkline.data, 6) <= -0.17)
    .sort((a: any, b: any) => b.primaryValue - a.primaryValue)
    .map((l: any): Held => ['Currency', lists.Currency.items.find((x: any) => x.id === l.id)?.name, Math.ceil(1.5 / l.primaryValue), 'cur'])
    .filter((h: Held) => h[1]).slice(0, 5)
  const held = [...HELD.filter(h => !falling.some(f => f[1] === h[1])), ...falling]
  let total = 0
  const counts: Record<string, number> = {}
  const LISTINGS = held.map(([kind, name, n, tab, by, days], i) => {
    const list = lists[kind]
    const cur = kind === 'Currency' ? [...list.items, ...list.core.items].find((x: any) => x.name === name) : null
    const row = kind === 'Currency' ? list.lines.find((l: any) => l.id === cur?.id) : list.lines.find((l: any) => l.name === name)
    const each: number = name === 'Divine Orb' ? 1 : row?.primaryValue ?? 0
    total += each * n
    const id = `held${i}`
    counts[kind === 'Currency' ? `5||${name}` : `id|${id}`] = n
    const ask = by ? each * by : 0
    const price = ask ? ask >= 1 ? { type: '~b/o', amount: Math.round(ask * 10) / 10, currency: 'divine' } : { type: '~b/o', amount: Math.round(ask * exalted), currency: 'exalted' } : null
    return {
      id,
      category: kind === 'Currency' ? 'currency' : kind === 'UniqueJewels' ? 'jewel' : 'accessory',
      listing: { method: 'psapi', indexed: new Date(now - (days ?? 6) * 86_400_000).toISOString(), stash: { name: tab, x: i % 12, y: Math.floor(i / 12) }, price, fee: 2400, account: { name: 'Tester#1234', online: null, realm: 'poe2' } },
      item: { realm: 'poe2', verified: true, w: 1, h: 1, league: POE2_LEAGUE, id, icon: kind === 'Currency' ? cur?.image : row?.icon, name: kind === 'Currency' ? '' : name, typeLine: kind === 'Currency' ? name : row?.baseType, baseType: kind === 'Currency' ? name : row?.baseType, ilvl: 80, identified: true, ...(price ? { note: `~b/o ${price.amount} ${price.currency}` } : {}), ...(kind === 'Currency' ? { stackSize: n, frameType: 5 } : { rarity: 'Unique', frameType: 3 }) }
    }
  })
  const RATE = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '300:1:1', 'x-rate-limit-ip-state': '0:1:0' }
  fakeApp.site.reply = (url, body) => {
    const u = new URL(url)
    if (u.pathname === '/my-account') return { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    if (u.pathname.startsWith('/api/trade2/search/poe2/')) {
      const category = JSON.parse(body ?? '{}').query?.filters?.type_filters?.filters?.category?.option
      const hits = LISTINGS.filter(l => !category || l.category === category)
      return { status: 200, headers: RATE, body: JSON.stringify({ id: `q-${category ?? 'all'}`, total: hits.length, result: hits.map(l => l.id) }) }
    }
    if (u.pathname.startsWith('/api/trade2/history/')) return { status: 200, headers: RATE, body: JSON.stringify({ result: SOLD }) }
    if (u.pathname.startsWith('/api/trade2/fetch/')) {
      const ids = decodeURIComponent(u.pathname.split('/fetch/')[1]).split(',')
      return { status: 200, headers: RATE, body: JSON.stringify({ result: LISTINGS.filter(l => ids.includes(l.id)).map(({ category: _c, ...l }) => l) }) }
    }
    return null
  }
  // What sold over the last three days, near today's prices.
  const SOLD = SOLD2.map(([kind, name, by, hours], i) => {
    const row = lists[kind].lines.find((l: any) => l.name === name)
    const ask = (row?.primaryValue ?? 0.2) * by
    return {
      time: new Date(now - hours * 3_600_000).toISOString(),
      item_id: `sold${i}`,
      price: ask >= 1 ? { amount: Math.round(ask * 10) / 10, currency: 'divine' } : { amount: Math.max(1, Math.round(ask * exalted)), currency: 'exalted' },
      item: { id: `sold${i}`, name, typeLine: row?.baseType ?? '', baseType: row?.baseType ?? '', frameType: 3, rarity: 'Unique', icon: row?.icon ?? '', ilvl: 80, identified: true }
    }
  })
  // Two evenings of play before this sync, a little more in the stash each hour.
  counts['5||Divine Orb'] -= 2
  counts['5||Exalted Orb'] -= 65
  counts['5||Orb of Annulment'] -= 1
  const dir = path.join(fakeApp.opts.userData, 'woke-personal-poe2', 'poe2-stash')
  fs.mkdirSync(dir, { recursive: true })
  const hours = [50, 49, 48, 47, 46, 45, 27, 26, 25, 24, 23, 22, 5, 4, 3, 2, 1]
  const last = total - 2 - 65 / exalted - 0.43
  fs.writeFileSync(path.join(dir, `${POE2_LEAGUE}.history.json`), JSON.stringify({
    version: 1,
    league: POE2_LEAGUE,
    points: hours.map((h, i) => {
      const div = last * (0.42 + 0.58 * i / (hours.length - 1)) + (i % 3 === 1 && i < hours.length - 1 ? 0.6 : 0)
      return { at: now - h * 3_600_000, chaos: div * chaos, divine: chaos, exalt: chaos / exalted, byKind: { Currency: div * chaos * 0.68, Uniques: div * chaos * 0.32 }, ...(h === 1 ? { counts } : {}) }
    })
  }))
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })
  try {
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    await settings.getByText('All modules', { exact: true }).first().click()
    await settings.getByRole('switch', { name: 'Net worth' }).click()
    await settings.getByRole('button', { name: 'Turn on' }).click()
    await expect(settings.getByText('Signed in as Tester#1234')).toBeVisible(SLOW)
    await settings.getByRole('switch', { name: 'PoE 2 stash sync' }).click()
    await settings.locator('[data-poe2-stash-confirm-on]').click()
    const chips = settings.locator('[data-poe2-stash-exclude]')
    for (const key of ['weapon', 'armour', 'flask', 'card', 'sanctum.relic', 'gem', 'map']) {
      const chip = chips.locator(`[data-exclude="${key}"]`)
      if (await chip.getAttribute('aria-pressed') !== 'true') await chip.click()
      await expect(chip).toHaveAttribute('aria-pressed', 'true')
    }
    await settings.getByTitle('Close').first().click()
    await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
    await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
    const panel = overlay.page.locator('[data-poe2-stash]')
    await expect(panel).toBeVisible()
    await overlay.page.locator('[data-poe2-stash-sync]').click()
    await expect(panel.locator('[data-poe2-stash-tab]').filter({ hasText: 'shop' })).toHaveCount(1, { timeout: 60_000 })
    await expect(panel.locator('[data-nw-row]').nth(9)).toBeVisible({ timeout: 60_000 })
    await overlay.page.waitForTimeout(3000)
    await overlay.page.mouse.move(2500, 1400)
    await overlay.snap('poe2 net worth')
    const fallingChip = overlay.page.locator('[data-poe2-falling]')
    await expect(fallingChip).toBeVisible(SLOW)
    await fallingChip.click()
    await overlay.page.waitForTimeout(800)
    await overlay.page.mouse.move(2500, 1400)
    await overlay.snap('poe2 worth selling')
    await fallingChip.click()
    await overlay.page.locator('[data-poe2-view]').getByText('Listed', { exact: true }).click()
    await expect(overlay.page.locator('[data-listed-row]').nth(5)).toBeVisible(SLOW)
    await overlay.page.waitForTimeout(1500)
    await overlay.page.mouse.move(2500, 1400)
    await overlay.snap('poe2 your listings')
    await overlay.page.locator('[data-poe2-view]').getByText('Sales', { exact: true }).click()
    await overlay.page.getByRole('button', { name: 'Refresh', exact: true }).first().click()
    await expect(overlay.page.locator('#app tbody tr').nth(6)).toBeVisible(SLOW)
    await overlay.page.waitForTimeout(1500)
    await overlay.page.mouse.move(2500, 1400)
    await overlay.snap('poe2 sales')
  } finally { fakeApp.site.reply = null }
})

test('poe2: the Genesis Tree\'s mods for a ring', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'), 'Alt + C')
  const win = overlay.widget('woke-craft')
  const pools = win.locator('[data-craft-side="prefix"] [data-craft-pool^="Genesis"]')
  await expect(pools).toHaveCount(2, SLOW)
  for (const pool of await pools.all()) {
    const row = pool.locator('[data-craft-pool-row]').first()
    if (!await row.isVisible()) await pool.locator('[data-craft-fold]').first().click()
    await expect(row).toBeVisible()
  }
  // The list scrolls on its own: its Genesis mods at the top.
  await pools.first().evaluate(el => el.scrollIntoView({ block: 'start' }))
  await away(overlay)
  await overlay.page.waitForTimeout(600)
  await overlay.snap('poe2 genesis tree mods')
})

test('poe2: an omen beside the others for its craft', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const omen = ['Item Class: Omen', 'Rarity: Currency', 'Omen of Sinistral Exaltation', '--------', 'Stack Size: 1/10', '--------', 'While this item is active in your inventory your next Exalted Orb will add only prefix modifiers', '--------', 'Right click this item to set it to be active. Right click again to set it to be inactive. This item is consumed when triggered.'].join('\n')
  const side = overlay.page.locator('.w-pc-side')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(async () => {
    await overlay.copyItem(omen)
    await expect(side.or(card).first()).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  if (!await side.isVisible()) await overlay.page.keyboard.press('Space')
  await expect(side.getByText('Omens for Exalted Orb')).toBeVisible(SLOW)
  await overlay.page.waitForTimeout(1500)
  await away(overlay)
  await overlay.snap('poe2 omens for a craft')
})

test('poe2: Ritual and Expedition in the League mechanics window', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-mechanics' }] })
  const w = overlay.widget('woke-mechanics')
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.getByRole('button', { name: /League mechanics/ }).first().click()
  for (const tab of ['Ritual', 'Expedition']) {
    await w.getByRole('tab', { name: tab }).first().click()
    await overlay.page.waitForTimeout(2500)
    await away(overlay)
    await overlay.snap(`poe2 mechanics ${tab}`)
  }
})

const LOOT = { wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', tourSeen: true }

test('poe2: Strictness on the dock card', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [LOOT] })
  const { page } = overlay
  fakeApp.focusGame(true)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(overlay.dockIcon('loot-filter')).toBeVisible(SLOW)
  const level = page.getByRole('button', { name: 'Strict', exact: true })
  await expect(async () => {
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(level).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await level.click()
  await expect(level).toHaveAttribute('aria-pressed', 'true')
  await page.waitForTimeout(800)
  await overlay.snap('poe2 strictness on the dock card')
})

test('poe2: why a rare base shows, from Alt+F', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [LOOT] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(['Item Class: Rings', 'Rarity: Rare', 'Sapphire Ring', '--------', 'Requires: Level 12', '--------', 'Item Level: 82', '--------', 'Unidentified'].join('\n'), 'Alt + F')
  await expect(overlay.page.locator('[data-score-card]')).toBeVisible(SLOW)
  await overlay.page.waitForTimeout(1500)
  await away(overlay)
  await overlay.snap('poe2 score card')
})

// The PoE 2 build with an earlier gear set, and a sturdier copy to compare it with.
function poe2Builds (): string {
  const xml = fs.readFileSync(path.join(FIXTURES, 'pob-poe2', 'Flameblast Gemling.xml'), 'utf8')
  const dir = tempDir('woke-landing-pob2-')
  const set = /<ItemSet [\s\S]*?<\/ItemSet>/.exec(xml)![0]
  const slot = (from: string, name: string, id: number) => from.replace(new RegExp(`(<Slot name="${name}" itemPbURL="" itemId=")\\d+`), `$1${id}`)
  const early = ['Belt', 'Helmet', 'Body Armour'].reduce((x, name) => slot(x, name, 0), set).replace('title="Default"', 'title="Early maps"').replace('id="1"', 'id="2"')
  const both = xml.replace(set, () => `${early}\n${set.replace('title="Default"', 'title="Endgame"')}`)
  const stat = (x: string, name: string, by: number) => x.replace(new RegExp(`(<PlayerStat stat="${name}" value=")([\\d.]+)`), (_m, head: string, n: string) => head + Math.round(Number(n) * by))
  fs.writeFileSync(path.join(dir, 'Flameblast Gemling.xml'), both)
  let safer = slot(xml, 'Ring 1', 16)
  safer = safer.replace(/nodes="([\d,]+)"/, (_m, ids: string) => `nodes="${ids.split(',').slice(0, -5).join(',')}"`)
  for (const [name, by] of [['CombinedDPS', 0.81], ['Life', 1.24], ['TotalEHP', 1.37], ['FireResistOverCap', 0.6], ['LightningResistOverCap', 0.5]] as const) safer = stat(safer, name, by)
  fs.writeFileSync(path.join(dir, 'Flameblast Gemling safer.xml'), safer)
  return dir
}
const pob2 = (buildsDir: string, activeBuild: string | null, wmWants: 'show' | 'hide' = 'show') =>
  ({ wmType: 'woke-pob-builds', wmWants, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir, pobExe: '', pinned: [], activeBuild, followChars: {}, loadouts: {}, fieldsGame: 'poe2' }) as never

test('poe2: a build\'s cost, and two versions of it compared', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [pob2(poe2Builds(), 'Flameblast Gemling.xml')] })
  const { page } = overlay
  const detail = page.locator('[data-w-panel]').filter({ hasText: 'Open in PoB' })
  if (!await detail.isVisible()) await overlay.widget('woke-pob-builds').getByText('Flameblast Gemling').first().click(SLOW)
  await detail.getByRole('tab', { name: 'Gear' }).click(SLOW)
  const stage = detail.locator('button[class*="stage"]').filter({ hasText: 'Endgame' })
  await expect(stage).toBeVisible(SLOW)
  await page.waitForTimeout(3000)
  await stage.click()
  await stage.evaluate(el => el.parentElement!.scrollIntoView({ block: 'end' }))
  await stage.evaluate(el => el.previousElementSibling?.previousElementSibling?.scrollIntoView({ block: 'start' }))
  await page.waitForTimeout(800)
  await away(overlay)
  await overlay.snap('poe2 what a build costs')
  await detail.getByTitle('More').first().click()
  await page.getByText('Compare with another build').click()
  const panel = page.locator('[data-w-panel]').filter({ hasText: 'Compare builds' })
  await panel.getByRole('combobox', { name: 'Second build' }).selectOption('Flameblast Gemling safer.xml')
  await expect(panel).toContainText("Gear that's different", SLOW)
  await detail.evaluate(el => { (el as HTMLElement).style.visibility = 'hidden' })
  await page.waitForTimeout(800)
  await away(overlay)
  await overlay.snap('poe2 two builds compared')
})

test('poe1: a build\'s loot filter rules, the build in use', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({
    overlayActive: true,
    widgets: [
      { wmType: 'woke-pob-builds', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir: path.join(FIXTURES, 'pob'), pobExe: '', pinned: [], activeBuild: null, followChars: {} } as never,
      LOOT as never
    ]
  })
  await overlay.widget('woke-pob-builds').getByText('Showcase', { exact: false }).first().click(SLOW)
  const detail = overlay.page.locator('[data-w-panel]').filter({ hasText: 'Open in PoB' })
  await detail.locator('[data-build-use]').click()
  await detail.getByRole('tab', { name: 'Filter' }).click()
  await overlay.page.waitForTimeout(1200)
  await away(overlay)
  await overlay.snap('poe1 build filter in use')
})

// A seller's Faustus tab: list, name, base, times today's price, days up.
const FAUSTUS: Array<[type: string, name: string, base: string, by: number, days: number]> = [
  ['UniqueAccessory', 'Headhunter', 'Leather Belt', 1.04, 0.2], ['UniqueAccessory', "The Taming", 'Prismatic Ring', 1.1, 1.3], ['UniqueArmour', "Shavronne's Wrappings", "Occultist's Vestment", 0.95, 2.1],
  ['UniqueAccessory', 'Ventor\'s Gamble', 'Gold Ring', 1.45, 9], ['UniqueArmour', 'Kaom\'s Heart', 'Glorious Plate', 1.3, 12], ['UniqueJewel', 'Thread of Hope', 'Crimson Jewel', 1.02, 4], ['UniqueAccessory', 'Badge of the Brotherhood', 'Turquoise Amulet', 1.6, 16]
]
test('poe1: Your listings at Faustus, the ones that sat too long marked', async ({ overlay, fakeApp }) => {
  const { page } = overlay
  clearDocs(fakeApp)
  await localIcons(overlay)
  await showcaseSite(fakeApp)
  await livePoe1(page)
  const perDiv = await small('poe1')
  const icons = new Map(fs.readFileSync(path.join(FIXTURES, '../../renderer/public/data/en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).map((i: any) => [i.name, i.icon]))
  const mine = await Promise.all(FAUSTUS.map(async ([type, name, base, by, days], i) => {
    const ask = await worth('poe1', type, name) * by
    return {
      id: `f${i}`,
      item: { name, typeLine: base, baseType: base, frameType: 3, icon: icons.get(name) ?? '', identified: true, ilvl: 84 },
      listing: { indexed: new Date(Date.now() - days * 86_400_000).toISOString(), fee: 1200, stash: { name: 'Sell', x: i, y: 0 }, price: { type: '~price', ...(ask >= 1 ? { amount: Math.round(ask * 10) / 10, currency: 'divine' } : { amount: Math.max(1, Math.round(ask * perDiv)), currency: 'chaos' }) }, account: { name: 'Tester#1234', lastCharacterName: 'Tester' } }
    }
  }))
  const headers = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
  await page.route('**/api/trade/search/**', route => route.fulfill({ headers, json: { id: 'faustus', total: mine.length, result: mine.map(m => m.id) } }))
  await page.route('**/api/trade/fetch/**', route => {
    const ids = route.request().url().split('/fetch/')[1].split('?')[0].split(',')
    return route.fulfill({ headers, json: { result: mine.filter(m => ids.includes(m.id)) } })
  })
  await page.setViewportSize({ width: 2560, height: 1440 })
  try {
    await overlay.boot({ overlayActive: true })
    const panel = page.locator(`#${await firstRead(overlay)}`)
    await panel.getByRole('tab', { name: 'Listed' }).click()
    await panel.locator('[data-listed]').getByRole('button', { name: /^Read now/ }).or(panel.getByRole('button', { name: 'Refresh', exact: true })).first().click()
    await expect(panel.locator('[data-listed-row]')).toHaveCount(mine.length, SLOW)
    await expect(panel.locator('[data-goto-spot="stale"]')).toBeVisible()
    await page.waitForTimeout(1500)
    await page.mouse.move(2500, 1400)
    await overlay.snap('poe1 your listings')
  } finally { fakeApp.site.reply = null }
})

// A build's gems where the campaign (PoE 1) or an uncut gem (PoE 2) gives
// each: the Leveling tab's second view, the ones you have ticked off.
const ARC_BUILD: Array<[slot: string, gems: string[]]> = [
  ['Body Armour', ['Arc', 'Added Lightning Damage', 'Controlled Destruction', 'Elemental Focus', 'Lightning Penetration', 'Spell Echo']],
  ['Helmet', ['Orb of Storms', 'Arcane Surge']], ['Gloves', ['Wave of Conviction', 'Conductivity']], ['Boots', ['Flame Dash', 'Faster Casting']], ['Weapon 1', ['Summon Skitterbots', 'Wrath', 'Clarity']]
]
for (const game of GAMES) {
  test(`${game}: a build's gems, by where each comes from`, async ({ overlay }) => {
    const { page } = overlay
    await page.setViewportSize({ width: 1920, height: 1080 })
    if (game === 'poe2') await routePoe2(overlay)
    let dir = path.join(FIXTURES, 'pob-poe2')
    if (game === 'poe1') {
      dir = tempDir('woke-landing-gems-')
      const skills = ARC_BUILD.map(([slot, gems]) => `<Skill enabled="true" label="" slot="${slot}">${gems.map(g => `<Gem nameSpec="${g}" level="20" quality="0" enabled="true"/>`).join('')}</Skill>`).join('')
      fs.writeFileSync(path.join(dir, 'Arc Elementalist.xml'), fs.readFileSync(path.join(FIXTURES, 'pob', 'Showcase.xml'), 'utf8')
        .replace(/<SkillSet [\s\S]*<\/SkillSet>/, () => `<SkillSet id="1" title="Default">${skills}</SkillSet>`))
    }
    const build = game === 'poe1' ? 'Arc Elementalist' : 'Flameblast Gemling'
    await overlay.boot({
      ...(game === 'poe2' ? { game, patch: poe2League } : {}),
      overlayActive: true,
      widgets: [{ ...pob2(dir, `${build}.xml`) as object, ...(game === 'poe1' ? { fieldsGame: undefined } : {}) } as never, { wmType: 'woke-campaign', wmWants: 'hide' }]
    })
    await overlay.log(game === 'poe1'
      ? ['2026/12/20 19:02:11 3725546 1186a8a3 [DEBUG Client 25552] Generating level 16 area "1_2_4" with seed 7', '2026/12/20 19:02:12 3725600 cffb065b [INFO Client 25552] : You have entered The Broken Bridge.', '2026/12/20 19:04:40 3727812 cffb065b [INFO Client 25552] : Tarnhollow (Witch) is now level 18']
      : [...enter('G1_4', 'The Grelwood', 4, 3), info(': Tarnhollow (Mercenary) is now level 6')])
    const detail = page.locator('[data-w-panel]').filter({ hasText: 'Open in PoB' })
    if (!await detail.isVisible()) await overlay.widget('woke-pob-builds').getByText(build).first().click(SLOW)
    await expect(detail).not.toContainText('Level unknown', SLOW)
    const views = detail.locator('[data-goto-spot="gem-view"]')
    await views.getByRole('button').nth(1).click()
    const rows = detail.locator('button[class*="gemRow"]')
    await expect(rows.nth(8)).toBeVisible(SLOW)
    for (let i = 0; i < (game === 'poe1' ? 4 : 2); i++) await rows.nth(i).click()
    await views.evaluate(el => el.scrollIntoView({ block: 'start' }))
    await page.waitForTimeout(1200)
    await away(overlay)
    await overlay.snap(`${game} gems by where they come from`)
  })
}

// A total opened into the mods it is made of (PoE 1's is in price-check-poe-mode).
test('poe2: a total opened into its mods', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const win = overlay.page.locator('#price-window')
  const tag = win.locator('.w-poe-tier-open').first()
  await expect(tag).toContainText('▾', SLOW)
  await tag.click()
  await expect(win.locator('.w-poe-child').first()).toBeVisible()
  await away(overlay)
  await overlay.snap('poe2 total opened')
})

// The catalysed Mana's slider, the ring's Q tag picked.
test('poe2: a catalyst in a roll', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(CATALYSED_RING)
  const win = overlay.page.locator('#price-window')
  const line = win.locator('.w-poe-line', { hasText: 'maximum Mana' })
  await line.locator('.w-poe-line-text').first().click(SLOW)
  await expect(win.locator('[data-catalyst-band]')).toHaveCount(1)
  await win.locator('[data-catalyst-tag]').first().click()
  await away(overlay)
  await overlay.snap('poe2 catalyst slider')
})

// A white item taken to a rare, one orb at a time, the log open.
for (const game of GAMES) {
  test(`${game}: the Craft log of a few steps`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    else await livePoe1(overlay.page)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
    await overlay.copyItem(game === 'poe2' ? poe2Item('NormalShield') : 'items/normal-glorious-plate.txt', 'Alt + C')
    const win = overlay.widget('woke-craft')
    await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
    let steps = 1
    for (const orb of ['transmute', 'aug', 'regal', 'exalt', 'exalt']) {
      const use = win.locator('[data-craft-use]').first()
      const pick = win.locator(`[data-craft-action="${orb}"]`)
      await pick.click()
      // A click on the orb already held lets it go.
      await overlay.page.waitForTimeout(300)
      if (!await use.isVisible()) await pick.click()
      // A Transmutation can give both mods: nothing left to augment.
      if (orb === 'aug' && await use.isDisabled()) continue
      await use.click()
      await expect(win.locator('[data-craft-step]')).toHaveCount(++steps)
    }
    if (!await win.locator('[data-craft-log-row]').first().isVisible()) await win.locator('[data-craft-log-fold]').click()
    await expect(win.locator('[data-craft-log-row]')).toHaveCount(steps)
    await away(overlay)
    await overlay.snap(`${game} craft log`)
  })
}

test('poe1: the Market map with a day of trade', async ({ overlay }) => {
  const { page } = overlay
  await livePoe1(page)
  await page.route('**/poe.ninja/poe1/api/economy/exchange/current/overview*', async route => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    await route.fulfill({ json: await liveExchange(type).catch(() => ({ core: { items: [], rates: {} }, items: [], lines: [] })) })
  })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 15, y: 15 } }] })
  const panel = overlay.widget('woke-market-tracker')
  await panel.getByRole('tab', { name: 'Map' }).click()
  const tiles = panel.getByRole('group', { name: 'Market map' }).getByRole('button')
  await expect(tiles.nth(12)).toBeVisible(SLOW)
  await page.waitForTimeout(1500)
  await away(overlay)
  await overlay.snap('poe1 market map')
})

// An atlas tree as a player would take it: every Breach passive, then Ritual's,
// each by the shortest way from what is taken already.
async function mechanicTree (words: RegExp[], max: number): Promise<string> {
  const res = await fetch('https://raw.githubusercontent.com/grindinggear/atlastree-export/master/data.json')
  if (!res.ok) throw new Error(`Atlas data answered ${res.status}`)
  const { nodes } = await res.json() as { nodes: Record<string, { name?: string, stats?: string[], out?: string[], in?: string[], isMastery?: boolean }> }
  const links = (id: string) => [...(nodes[id]?.out ?? []), ...(nodes[id]?.in ?? [])].filter(x => nodes[x] && x !== 'root' && !nodes[x].isMastery)
  const start = nodes.root.out![0]
  const taken = new Set([start])
  for (const word of words) {
    const wanted = (id: string) => !taken.has(id) && word.test(`${nodes[id].name} ${(nodes[id].stats ?? []).join(' ')}`)
    for (;;) {
      const from = new Map<string, string | null>([...taken].map(id => [id, null]))
      let goal: string | undefined
      for (const id of from.keys()) {
        if (wanted(id)) { goal = id; break }
        for (const next of links(id)) if (!from.has(next)) from.set(next, id)
      }
      const way: string[] = []
      for (let id: string | null | undefined = goal; id && !taken.has(id); id = from.get(id)) way.push(id)
      if (!way.length || taken.size - 1 + way.length > max) break
      way.forEach(id => taken.add(id))
    }
  }
  const ids = [...taken].filter(id => id !== start)
  const bytes = Buffer.alloc(9 + ids.length * 2)
  bytes.writeUInt32BE(6, 0)
  bytes.writeUInt8(ids.length, 6)
  ids.forEach((id, i) => bytes.writeUInt16BE(Number(id), 7 + i * 2))
  return `https://www.pathofexile.com/fullscreen-atlas-skill-tree/${bytes.toString('base64url')}`
}
test('poe1: an atlas strategy, its tree, setup and what its runs earned', async ({ overlay, fakeApp }) => {
  await livePoe1(overlay.page)
  const perDiv = await small('poe1')
  const dir = path.join(fakeApp.opts.userData, 'woke-docs', 'net-worth')
  fs.mkdirSync(dir, { recursive: true })
  const board = path.join(dir, 'Testleague-run-board.json')
  fs.writeFileSync(board, JSON.stringify({
    league: 'Testleague',
    rows: [{ name: 'Breach farm', count: 4, maps: 52, fights: 0, profitChaos: 41.6 * perDiv, perMapChaos: 0.8 * perDiv, perHour: { play: 7.4 * perDiv, hub: 6.1 * perDiv, all: 5.8 * perDiv }, costPerMapChaos: 0.2 * perDiv, perMapNoTopChaos: 0.6 * perDiv, small: false }]
  }))
  try {
    const treeUrl = await mechanicTree([/Breach/, /Ritual/, /Maps? found|chance to drop/i], 118)
    await overlay.boot({
      overlayActive: true,
      widgets: [{
        wmType: 'woke-atlas-strategies',
        wmTitle: 'Atlas strategies',
        wmWants: 'show',
        wmFlags: ['invisible-on-blur'],
        anchor: { pos: 'tl', x: 2, y: 8 },
        dataUrl: '',
        selectedId: 1,
        strategies: [
          { id: 1, name: 'Breach farm', folder: 'Juicing', league: '', tags: [], treeUrl, threads: [{ type: 'Breach', count: 8 }, { type: 'Ritual', count: 4 }], scarabs: '1x Vaal Orb\n1x Orb of Alchemy', device: '', regex: '', notes: 'Clear the Breaches first, the altar last.' },
          { id: 2, name: 'Alch and go', folder: 'Leaguestart', league: '', tags: [], treeUrl: '', threads: [], scarabs: '', device: '', regex: '', notes: '' }
        ]
      } as never]
    })
    const atlas = overlay.widget('woke-atlas-strategies')
    await expect(atlas.getByTitle(/^Breach: \d+ of/)).toBeVisible({ timeout: 60_000 })
    await atlas.getByTitle(/^Breach: \d+ of/).click()
    await expect(atlas.locator('[data-result="hour"]')).toContainText('/h')
    await overlay.page.waitForTimeout(2500)
    await away(overlay)
    await overlay.snap('poe1 atlas strategy')
  } finally { fs.rmSync(board, { force: true }) }
})
