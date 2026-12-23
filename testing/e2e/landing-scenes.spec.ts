// Pictures for the website where a spec's own snapshot shows the feature badly
// (one row, a price of nothing, the wrong item): the same windows, set up the
// way a player would have them. Only runs for the pictures (WOKE_SITE_SHOTS,
// see site-snap.ts), never with the checks.
import fs from 'node:fs'
import path from 'node:path'
import type { Locator } from '@playwright/test'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'
import { liveExchange } from './ninja-exchange-route'
import { liveDense } from './site-dress'
import { liveNinjaPoe2, siteDir } from './site-snap'

test.skip(!siteDir, 'Takes the website\'s pictures')
test.describe.configure({ mode: 'parallel' })
test.setTimeout(200_000)

/* eslint-disable @typescript-eslint/no-explicit-any */
type Game = 'poe1' | 'poe2'
const GAMES: Game[] = ['poe1', 'poe2']
const SLOW = { timeout: 30_000 }
const away = (overlay: Overlay) => overlay.page.mouse.move(1900, 1070)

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
  return (rows.find((l: any) => l.name === name)?.chaos ?? div) / div
}
const round = (n: number) => n >= 10 ? Math.round(n) : Number(n.toPrecision(2))

test('poe2: a unique\'s versions, from your own searches', async ({ overlay, fakeApp }) => {
  const file = path.join(fakeApp.opts.userData, 'woke-docs', 'unique-premiums', 'reads.json')
  const plain = await worth('poe2', 'UniqueArmours', 'Morior Invictus')
  const perDiv = JSON.parse(await liveNinjaPoe2('https://poe.ninja/poe2/api/economy/exchange/current/overview?league=x&type=Currency')).core.rates.chaos
  const read = (tag: string, by: number, n: number, hours: number, extra = {}) =>
    ({ g: 'poe2', league: POE2_LEAGUE, name: 'Morior Invictus', tag, fair: plain * by * perDiv, n, ts: Date.now() - hours * 3_600_000, ...extra })
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, JSON.stringify([read('plain', 1, 38, 5), read('corrupted', 1.3, 24, 3), read('sockets', 2.4, 12, 2, { s: 4 })]))
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('MoriorInvictus'))
  const line = overlay.widget('price-check').locator('[data-unique-premiums]')
  await expect(line.locator('[data-premium="sockets"]')).toBeVisible(SLOW)
  await line.locator('[data-premium="sockets"]').click()
  await overlay.page.waitForTimeout(1500)
  await away(overlay)
  await overlay.snap('poe2 unique versions')
})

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

  test(`${game}: two belts, their tooltips compared`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 1920, height: 1080 })
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [] })
    const { page } = overlay
    const panel = overlay.widget('woke-search')
    const box = panel.getByRole('textbox', { name: 'Search', exact: true })
    await expect(async () => {
      if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
      await expect(box).toBeFocused({ timeout: 1000 })
    }).toPass(SLOW)
    await overlay.searchReady(game)
    const kept = page.locator('[data-tip-parked]')
    const [a, b] = game === 'poe1' ? ['Headhunter', 'Mageblood'] : ['Headhunter', 'Ingenuity']
    const drag = async (from: Locator, to: { x: number, y: number }) => {
      const h = (await from.locator('header').first().boundingBox())!
      await page.mouse.move(h.x + 20, h.y + h.height / 2)
      await page.mouse.down()
      await page.mouse.move(h.x + 60, h.y + 20, { steps: 3 })
      await page.mouse.move(to.x, to.y, { steps: 6 })
      await page.mouse.up()
    }
    for (const [name, x] of [[a, 60], [b, 1300]] as const) {
      const tip = page.locator('[role="tooltip"]:not([data-keyword-tip]):not([data-tip-parked])').filter({ hasText: name }).first()
      await expect(async () => {
        await box.fill(name.toLowerCase())
        await panel.getByRole('button', { name: new RegExp(`^${name}`) }).first().hover({ timeout: 1000 })
        await expect(tip).toBeVisible({ timeout: 2000 })
      }).toPass(SLOW)
      await page.keyboard.down('Alt')
      await drag(tip, { x, y: 520 })
      await page.keyboard.up('Alt')
    }
    await expect(kept).toHaveCount(2)
    const at = (await kept.filter({ hasText: a }).boundingBox())!
    await drag(kept.filter({ hasText: b }).last(), { x: at.x + at.width / 2, y: at.y + 30 })
    await expect(kept.filter({ has: page.locator('[data-tip-diff]') })).toHaveCount(2)
    await away(overlay)
    await overlay.snap(`${game} belts compared`)
  })

  test(`${game}: a watchlist with alerts`, async ({ overlay }) => {
    // Each alert a little under or over today's price, as you would set it.
    const rows: Array<[type: string, list: string, name: string, side: 'aboveDiv' | 'belowDiv', by: number]> = game === 'poe1'
      ? [['UniqueAccessory', '', 'Mageblood', 'belowDiv', 0.94], ['UniqueAccessory', '', 'Headhunter', 'aboveDiv', 1.1], ['Currency', '', 'Mirror of Kalandra', 'belowDiv', 0.97], ['DivinationCard', '', 'The Apothecary', 'aboveDiv', 0.98], ['UniqueArmour', '', "Kaom's Heart", 'belowDiv', 0.9]]
      : [['UniqueAccessory', 'UniqueAccessories', 'Headhunter', 'belowDiv', 0.94], ['UniqueAccessory', 'UniqueAccessories', 'Ingenuity', 'aboveDiv', 0.98], ['UniqueArmour', 'UniqueArmours', 'Morior Invictus', 'belowDiv', 0.9], ['UniqueJewel', 'UniqueJewels', 'Against the Darkness', 'aboveDiv', 1.15]]
    const watchlist = []
    for (const [type, list, name, side, by] of rows) watchlist.push({ type, name, variant: '', [side]: round(await worth(game, list || type, name) * by) })
    if (game === 'poe2') await routePoe2(overlay)
    const state = { watchlist, minDiv: 0, typeFilter: '' }
    await overlay.boot({
      game,
      patch: game === 'poe2' ? poe2League : undefined,
      overlayActive: true,
      widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 20, y: 12 }, view: 'watchlist', period: '24h', ...(game === 'poe2' ? { watchlist: [], poe2: state } : state) } as never]
    })
    const panel = overlay.widget('woke-market-tracker')
    await expect(panel.locator('[data-alert-chips]').first()).toBeVisible(SLOW)
    await panel.locator('[data-alert-chips]').nth(1).click()
    await expect(panel.locator('[data-alert-editor]')).toBeVisible()
    await away(overlay)
    await overlay.page.waitForTimeout(800)
    await overlay.snap(`${game} watchlist with alerts`)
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
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-mechanics', wmWants: 'show' } as never] })
  const w = overlay.widget('woke-mechanics')
  for (const tab of ['Blight', 'Harvest', 'Betrayal']) {
    await w.getByRole('tab', { name: new RegExp(tab, 'i') }).first().click()
    await overlay.page.waitForTimeout(1200)
    if (tab === 'Betrayal') for (const i of [0, 3, 7]) await w.locator('[title="Star this slot"]').nth(i).click()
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
    const base = { zoneSinceMs: 0, charName: 'Tarnhollow', className: game === 'poe1' ? 'Slayer' : 'Titan', marks: [], townMs: 0, townSinceMs: null }
    const old = { ...base, id: T0, startedAt: T0, elapsedMs: sum(best) + 41_000, runningSince: null, act: best.length, zone: '', level: levels.at(-1), splits: splits(best), finished: true, endedAt: T0 + sum(best) }
    const run = { ...base, id: T0 + 1, startedAt: Date.now() - sum(now) - 11 * MIN, elapsedMs: sum(now) + 11 * MIN + 24_000, runningSince: null, act: now.length + 1, zone: game === 'poe1' ? 'The Dread Thicket' : 'Kriar Village', level: levels[now.length], splits: splits(now), finished: false, endedAt: null }
    const runs = { run, history: [old], compareTo: null, lastLogAt: Date.now(), timelineTrash: [] }
    await overlay.boot({
      game,
      patch: game === 'poe2' ? poe2League : undefined,
      overlayActive: true,
      widgets: [{ wmType: 'woke-run-timer', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 1 }, autoStart: false, charName: '', expanded: true, compareTo: null, subSplits: true, run: null, history: [], ...(game === 'poe1' ? runs : { poe2: runs }) } as never]
    })
    await expect(overlay.widget('woke-run-timer')).toContainText('PB', SLOW)
    await away(overlay)
    await overlay.page.waitForTimeout(600)
    await overlay.snap(`${game} run timer mid run`)
  })

  test(`${game}: Flips, what to sell for, at today's prices`, async ({ overlay }) => {
    await liveExchange(overlay.page, game)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 20, y: 12 }, family: 'sell-for' } as never] })
    const panel = overlay.widget('woke-scarab-flip')
    await expect(panel.locator('[data-sell-row]').nth(3)).toBeVisible({ timeout: 90_000 })
    await overlay.page.waitForTimeout(4000)
    await away(overlay)
    await overlay.snap(`${game} sell for today`)
  })
}
