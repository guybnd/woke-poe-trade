// Pictures for the website that no other spec takes: the loot filter editor
// page by page on the app's own filter, Quick search query by query, and a few
// windows in PoE 2. Only runs for the pictures (WOKE_SITE_SHOTS, see
// site-snap.ts), never with the checks.
import fs from 'node:fs'
import path from 'node:path'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { openEditor } from './loot-filter-kit'
import { DIVINE, POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'
import { siteDir } from './site-snap'

test.skip(!siteDir, 'Takes the website\'s pictures')
test.describe.configure({ mode: 'parallel' })

// Where poe2/ninja.ts keeps the app's own week of PoE 2 prices, by league.
const STORE_KEY = 'woke.poe2.priceDays.'

type Game = 'poe1' | 'poe2'
const GAMES: Game[] = ['poe1', 'poe2']
const away = (overlay: Overlay) => overlay.page.mouse.move(1900, 1070)

const FILTER = { wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', tourSeen: true }

async function editor (overlay: Overlay, fakeApp: Parameters<typeof openEditor>[1], game: Game) {
  if (game === 'poe1') await livePoe1(overlay)
  await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [game === 'poe1' ? { ...FILTER, ownBase: true, lootFresh: true } : FILTER] })
  await openEditor(overlay, fakeApp)
  const { page } = overlay
  await expect(page.locator('[data-loot-class]').first()).toBeVisible({ timeout: 30_000 })
  const tour = page.getByRole('button', { name: /^(Skip|Got it|Close tour|End tour)/ })
  if (await tour.count()) await tour.first().click()
  return page
}

for (const game of GAMES) {
  test(`${game}: the loot filter editor, page by page`, async ({ overlay, fakeApp }) => {
    test.setTimeout(400_000)
    const page = await editor(overlay, fakeApp, game)
    // The Strictness that follows your maps, opened out.
    const maps = page.locator('[data-loot-strict-maps]')
    if (await maps.count()) {
      await maps.click()
      const follow = page.locator('[data-loot-strict-ladder]').getByRole('switch').first()
      const off = await follow.getAttribute('aria-checked') !== 'true'
      if (off) await follow.click()
      await page.waitForTimeout(400)
      await away(overlay)
      await overlay.snap(`${game} filter follows maps`)
      if (off) await follow.click()
      await maps.click()
    }
    const loot = await page.locator('[data-loot-class]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.lootClass!))
    for (const id of loot) {
      await page.locator(`[data-loot-class="${id}"]`).click()
      if (id === 'own') {
        await page.getByRole('button', { name: 'New rule' }).click()
        const add = page.getByLabel('Add Item class')
        await add.fill('Rings')
        await add.press('Enter')
        await page.getByLabel('Add a condition').selectOption('Rarity')
        await page.getByRole('button', { name: /^Beam/ }).last().click()
        await page.getByRole('button', { name: 'Purple beam' }).click()
        await page.waitForTimeout(600)
      }
      await away(overlay)
      await overlay.snap(`${game} loot ${id}`)
    }
    await page.getByRole('tab', { name: /^Gear/ }).click()
    await expect(page.locator('[data-equip-class]').first()).toBeVisible()
    const gear = await page.locator('[data-equip-class]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.equipClass!))
    for (const id of gear) {
      await page.locator(`[data-equip-class="${id}"]`).click()
      await away(overlay)
      await overlay.snap(`${game} gear ${id}`)
    }
    for (const tab of ['Style', 'Preview', 'Legend', 'History', 'Price updates']) {
      // A few changes of different kinds for it to list.
      if (tab === 'History') {
        await page.getByRole('tab', { name: /^Loot/ }).click()
        await page.locator('[data-loot-class="gold"]').click()
        await page.locator('[data-loot-gold-sound]').first().click()
        await page.waitForTimeout(400)
        await page.getByRole('slider', { name: 'Strictness' }).first().fill('3')
        await page.waitForTimeout(600)
      }
      await page.getByRole('tab', { name: new RegExp(`^${tab}`) }).click()
      await page.waitForTimeout(1200)
      await away(overlay)
      await overlay.snap(`${game} filter ${tab}`)
    }
    await page.locator('[data-profile-chip]').click()
    await page.waitForTimeout(600)
    await overlay.snap(`${game} filter profiles`)
    // Its backdrop takes the click, and the menu closes.
    await page.locator('[data-profile-chip]').click({ force: true })
    await page.getByRole('button', { name: 'Offline copy' }).first().click()
    await page.waitForTimeout(600)
    await overlay.snap(`${game} filter offline copy`)
  })

  // Every answer Quick search gives, one query each. With a second part, that
  // result is picked: it isn't the first one.
  const QUERIES: Record<Game, Array<[query: string, pick?: RegExp]>> = {
    poe1: [
      ['mageblood'], ['mageblood vs headhunter'], ['movement speed 30'], ['ring mods', /Mods: ring/], ['onslaught', /keyword|what it means/i], ['anoint life', /Anoints: life/], ['2 div + 30c'],
      ['dps 45-87 1.5 + 10-20'], ['xp 92 t16'], ['headhunter history'], ['unique bow', /Unique bows/i], ['bow under 5 div'], ['lightning arrow', /^Lightning Arrow/], ['bow skills', /Bow skills\s*\d/],
      ['awakened enlighten', /drops from/], ['uber maven', /Uber Maven/], ['life leech', /keystone|notable/i], ['necromancer', /ascendancy/i], ['rustic sash', /Vendor: /], ['life ring', /to maximum Life/], ['cold to fire', /Cold Damage mod/],
      ['aisling'], ['burial chambers', /cards/i], ['strand map', /cards/i], ['quality ring'], ['reload filter'], ['two-toned boots', /^Two-Toned Boots/], ['craicic chimeral'], ['regex movement speed 25'], ['trade ring 70 life 30 fire res'], ['the ledge'], ['lunaris', /Soul of Lunaris/]
    ],
    poe2: [
      ['mageblood'], ['headhunter vs ingenuity'], ['item rarity'], ['ring mods', /Mods: ring/], ['freeze', /keyword|what it means/i], ['anoint life', /Anoints: life/], ['2 div + 30 ex'],
      ['dps 45-87 1.5 + 10-20'], ['xp 92 t15'], ['divine orb history'], ['unique crossbow', /Unique crossbows/i], ['bow under 5 div'], ['fireball', /^Fireball/], ['crossbow skills', /Crossbow skills\s*\d/], ['boots runes'], ['soul cores', /Soul cores\s*\d/],
      ['omens for exalted orb'], ['uncut gems', /Uncut gems/], ['life boots', /essence/i], ['vaal boots'], ['trial of chaos'], ['atlas'], ['flip'], ['the arbiter of ash', /Boss · /], ['unique maps'], ['spirit', /spirit/i], ['charms', /Charms\s*\d/], ['life leech', /keystone|notable/i],
      ['chronomancer', /^Chronomancer/], ['gold ring', /^Gold Ring/], ['juice rarity'], ['reload filter'], ['league'], ['crossbow bases'], ['dangerous waystone mods'], ['afflictions'], ['trade ring 70 life 30 fire res'], ['clearfell']
    ]
  }
  test(`${game}: Quick search, query by query`, async ({ overlay }) => {
    test.setTimeout(600_000)
    if (game === 'poe1') await livePoe1(overlay)
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined })
    const panel = overlay.widget('woke-search')
    const box = panel.getByRole('textbox', { name: 'Search', exact: true })
    await expect(async () => {
      if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
      await expect(box).toBeFocused({ timeout: 1000 })
    }).toPass({ timeout: 15_000 })
    await away(overlay)
    await overlay.snap(`${game} q empty`)
    for (const [q, pick] of QUERIES[game]) {
      await box.fill(q)
      await overlay.page.waitForTimeout(900)
      // Flips reads each currency's pairs first.
      if (q === 'flip') await expect(panel).not.toContainText(/Reading each/, { timeout: 60_000 }).catch(() => {})
      if (pick) {
        const row = panel.locator('[data-search-palette] .w-scroll').first().getByRole('button', { name: pick }).first()
        if (await row.count()) await row.click()
        await away(overlay)
      }
      const rows = await panel.locator('[data-search-palette] .w-scroll').first().getByRole('button').allInnerTexts()
      console.log(`${game} ${q}: ${rows.slice(0, 14).map(r => r.replace(/\s+/g, ' ').slice(0, 60)).join(' | ')}`)
      await overlay.snap(`${game} q ${q}`)
    }
  })
}

// Today's poe.ninja prices: the recording the checks use has only some items.
async function livePoe1 (overlay: Overlay) {
  const reply = await fetch('https://poe.ninja/poe1/api/economy/current/dense/overviews?league=Covens')
  if (!reply.ok) return
  const body = await reply.text()
  await overlay.page.route('**/dense/overviews*', route => route.fulfill({ contentType: 'application/json', body }))
}

test('poe2: windows other specs only show in PoE 1', async ({ overlay, fakeApp }) => {
  test.setTimeout(200_000)
  const now = Date.now()
  const DAY = 86_400_000
  const entry = (id: number, name: string, category: string, extra: Record<string, unknown> = {}) =>
    ({ id, name, url: `https://www.pathofexile.com/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}/${id}${extra.live ? '/live' : ''}`, category, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, ...extra })
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    overlayActive: true,
    widgets: [{
      wmType: 'woke-trade-searches',
      wmWants: 'show',
      wmFlags: [],
      wmTitle: 'Trade searches',
      enableHotkeys: false,
      anchor: { pos: 'tl', x: 14, y: 12 },
      entries: [],
      poe2: { folders: [{ name: 'Rings', icon: 'item:Divine Orb' }, { name: 'Gems', icon: 'item:Exalted Orb' }], entries: [
        entry(1, 'Gold Ring: rarity, life, two resistances', 'Rings', { lastOpened: now - 60_000, openCount: 7 }),
        entry(2, 'Sapphire Ring: Cold Resistance, mana', 'Rings', { lastOpened: now - 3 * DAY, openCount: 4 }),
        entry(3, 'Headhunter live search', 'Uniques', { live: true, pinned: true, lastOpened: now - 2 * 3600_000, openCount: 12 }),
        entry(4, 'Uncut Skill Gem, level 19', 'Gems', { lastOpened: now - DAY, openCount: 1 }),
        entry(5, 'Grenadier crossbow, 400+ DPS', 'Saved from price check', {})
      ] }
    } as never]
  })
  const { page } = overlay
  await expect(overlay.widget('woke-trade-searches').getByRole('navigation', { name: 'Folders' })).toBeVisible({ timeout: 15_000 })
  await away(overlay)
  await overlay.snap('poe2 trade searches')

  const menu = overlay.widget('menu')
  await menu.locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('Look & icon row', { exact: true }).first().click()
  await expect(settings.getByRole('radio', { name: 'Eternal Orb' })).toBeVisible()
  await settings.getByText('Eternal Orb', { exact: true }).last().scrollIntoViewIfNeeded()
  await overlay.snap('poe2 app icon')
  await settings.locator('[data-setting="Own colours for the app"]').getByRole('switch').click()
  await settings.getByLabel('Accent', { exact: true }).fill('#3fa7ff')
  await settings.getByLabel('Background', { exact: true }).fill('#101820')
  await overlay.snap('poe2 app colours')
})

test('poe2: All tools', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true })
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.waitForTimeout(600)
  await overlay.snap('poe2 all tools')
})

test('poe2: a currency\'s own look, from Alt+F', async ({ overlay, fakeApp }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [FILTER] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(DIVINE, 'Alt + F')
  const card = overlay.page.locator('[data-currency-card]')
  await card.locator('[data-currency-card-look]').click()
  await card.locator('[data-look-box] [data-look-box-size]').fill('24')
  await overlay.snap('poe2 look box')
})

// The app keeps a week of PoE 2 prices itself, one per day it ran. These are
// the days before today, worked back from poe.ninja's own week in the fixtures.
function priceWeek () {
  const days = Array.from({ length: 6 }, (_, i) => new Date(Date.now() - (6 - i) * 86_400_000).toISOString().slice(0, 10))
  const prices: Record<string, number[]> = {}
  for (const type of ['Currency', 'Runes']) {
    const { core, items, lines } = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-ninja', `${type}.json`), 'utf8'))
    for (const line of lines) {
      const week: Array<number | null> = line.sparkline?.data ?? []
      const name = items.find((i: { id: string }) => i.id === line.id)?.name
      if (!name || week.length !== 7 || week.some(v => v == null)) continue
      const today = line.primaryValue * core.rates.chaos
      prices[`${type}|${name}|`] = week.slice(0, 6).map(v => today * (1 + v! / 100) / (1 + week[6]! / 100))
    }
  }
  return JSON.stringify({ days, prices })
}

test('poe2: the Market, its map and an item\'s menu', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.page.addInitScript(([key, week]) => {
    // A frame with no address has no storage.
    try { if (!localStorage.getItem(key)) localStorage.setItem(key, week) } catch {}
  }, [STORE_KEY + POE2_LEAGUE, priceWeek()])
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    overlayActive: true,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 15, y: 15 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: 'Orb of Annulment' }).first()
  await expect(row).toBeVisible({ timeout: 30_000 })
  await away(overlay)
  await overlay.snap('poe2 market')
  await panel.getByRole('tab', { name: 'Map' }).click()
  await expect(panel.getByRole('group', { name: 'Market map' }).getByRole('button').first()).toBeVisible({ timeout: 20_000 })
  await away(overlay)
  await overlay.snap('poe2 market map')
  await panel.getByRole('tab', { name: 'Prices' }).click()
  await row.click({ button: 'right' })
  await expect(overlay.page.getByRole('menu').first()).toBeVisible()
  await overlay.snap('poe2 item menu')
})

test('poe2: a waystone\'s mods rated with Alt+M', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-map-mods' }] })
  await overlay.copyItem(poe2Item('RareWaystoneT15Corrupted'), 'Alt + M')
  await expect(overlay.page.locator('body')).toContainText('more Monster Life', { timeout: 20_000 })
  await overlay.snap('poe2 waystone')
})

test('poe2: first start', async ({ overlay, fakeApp }) => {
  await overlay.boot({ game: 'poe2', patch: poe2League, firstRun: true, overlayActive: true })
  const { page } = overlay
  await page.setViewportSize({ width: 1280, height: 720 })
  await page.goto(`${fakeApp.url}#setup`)
  await page.reload()
  await page.getByRole('button', { name: /Tools/ }).click()
  await page.getByRole('radio', { name: 'Mapper' }).click()
  await page.getByText('v0.0.0-test').evaluate(el => { el.style.visibility = 'hidden' })
  await page.waitForTimeout(500)
  await overlay.snap('poe2 setup')
})
