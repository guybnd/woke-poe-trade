// The tools that run in PoE 2, each on a fake PoE 2 game: real PoE 2 items
// (fixtures/poe2), PoE 2's own Client.txt lines (fixtures/client-logs/poe2-lines.txt
// shapes: "[SCENE] Set Source", no "You have entered"), its area ids
// (data/poe2/areas.json), poe.ninja's PoE 2 replies and the PoE 2 trade site.
import fs from 'fs'
import path from 'path'
import { test, expect } from './harness'
import { DIVINE, POE2_LEAGUE, catchOpens, enter, info, poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }
const HIDEOUT = () => enter('HideoutFelled', 'Felled Hideout', 65)

test('Drop counter: PoE 2 maps count from the area table, and its items are added by name', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    widgets: [{
      wmType: 'woke-drop-counter',
      wmFlags: ['invisible-on-blur'],
      wmTitle: 'Drop counter',
      anchor: { pos: 'cc', x: 50, y: 50 },
      items: [{ type: '', name: 'Divine Orb', drops: [4] }],
      maps: 10,
      autoCountMaps: true,
      layout: 'list',
      hotkey: null
    }]
  })
  const icon = overlay.dockIcon('drop-counter')
  // A waystone map counts once; a portal back in, the Abyssal Depths and the hideout don't.
  await overlay.log([...HIDEOUT(), ...enter('MapCrypt', 'Crypt', 79, 11)])
  await expect(icon.getByText('11', { exact: true })).toBeVisible(SLOW)
  await overlay.log([...HIDEOUT(), ...enter('MapCrypt', 'Crypt', 79, 11)])
  await overlay.log([...enter('Abyss_Depths1', 'Abyssal Depths', 79, 5), ...enter('MapCrypt', 'Crypt', 79, 11)])
  await expect(icon.getByText('11', { exact: true })).toBeVisible()
  // A claimable hideout is run with a waystone: a map.
  await overlay.log([...HIDEOUT(), ...enter('MapHideoutFelled_Claimable', 'Felled Hideout', 70, 12)])
  await expect(icon.getByText('12', { exact: true })).toBeVisible()
  await overlay.hoverDockIcon('drop-counter')
  await expect(icon.getByRole('button', { name: 'Add one Divine Orb' })).toBeVisible()
  await overlay.snap('poe2 drop counter card')
  // Levelling: the icon stays off in an act zone.
  await overlay.moveMouse(960, 540)
  await overlay.log(enter('G1_1', 'The Riverbank', 1, 9))
  await expect(icon).toBeHidden(SLOW)
})

test('Drop counter panel: the search finds PoE 2 items and adds one', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    overlayActive: true,
    widgets: [{ wmType: 'woke-drop-counter', wmWants: 'show', wmFlags: ['invisible-on-blur'], wmTitle: 'Drop counter', anchor: { pos: 'cc', x: 50, y: 50 }, items: [], maps: 0, autoCountMaps: true, layout: 'list', hotkey: null }]
  })
  const panel = overlay.widget('woke-drop-counter')
  const search = panel.getByPlaceholder('Add an item')
  // Empty: a faint example row, not a sentence.
  await expect(panel.locator('[data-drop-ghost]')).toBeVisible()
  // The PoE 2 item index loads with the widget: type until it answers.
  await expect(async () => {
    await search.fill('')
    await search.fill('Mageblo')
    await expect(panel.getByRole('button', { name: /^Mageblood/ })).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  await panel.getByRole('button', { name: /^Mageblood/ }).click()
  await expect(panel.locator('[data-drop-ghost]')).toHaveCount(0)
  // Remove sits behind the row's hover ⋯.
  await panel.locator('[data-drop-row]', { hasText: 'Mageblood' }).hover()
  await expect(panel.getByRole('button', { name: 'More for Mageblood' })).toBeVisible()
  await overlay.snap('poe2 drop counter panel')
})

test('Boss runs: a PoE 2 pinnacle arena shows its boss, and the panel lists the PoE 2 bosses', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-boss-runs' }] })
  const icon = overlay.dockIcon('boss-runs')
  await overlay.log([...HIDEOUT(), ...enter('Abyss_Pinnacle', 'The Well of Souls', 79, 3)])
  await expect(icon).toBeVisible(SLOW)
  await expect(async () => {
    await overlay.hoverDockIcon('boss-runs')
    await expect(icon.getByText('Vessel of Kulemak')).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  await overlay.snap('poe2 boss runs arena card')
  // Back in the hideout: no arena, no icon.
  await overlay.moveMouse(960, 540)
  await overlay.log(HIDEOUT())
  await expect(icon).toBeHidden(SLOW)
})

test('Boss runs panel: PoE 2\'s pinnacle bosses, unknown entries under Needs data', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-boss-runs', wmWants: 'show' }] })
  const panel = overlay.widget('woke-boss-runs')
  await expect(panel.getByText('Needs data')).toBeVisible(SLOW)
  for (const boss of ['The Arbiter of Ash', 'Xesht, We That Are One', 'The Arbiter of Divinity']) {
    await expect(panel.getByText(boss, { exact: true }).first()).toBeVisible()
  }
  // No PoE 1 boss in PoE 2's list.
  await expect(panel.getByText('The Maven', { exact: true })).toHaveCount(0)
  await overlay.snap('poe2 boss runs panel')
})

test("Boss runs: no card on a temple run (Atziri's arena is unknown); a citadel boss's card", async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-boss-runs' }] })
  const icon = overlay.dockIcon('boss-runs')
  // Atziri's Temple at map level is every temple run (Guy's Client.txt): no boss card.
  await overlay.log([...HIDEOUT(), ...enter('IncursionTemple', "Atziri's Temple", 80, 2)])
  await expect(icon).toBeHidden(SLOW)
  // A citadel: the boss with no drop list yet.
  await overlay.log([...HIDEOUT(), ...enter('MapUberBoss_StoneCitadel', 'The Stone Citadel', 79, 4)])
  await expect(icon).toBeVisible(SLOW)
  await expect(async () => {
    await overlay.hoverDockIcon('boss-runs')
    await expect(icon.getByText('Doryani, Royal Thaumaturge')).toBeVisible({ timeout: 1500 })
    await expect(icon.getByText('No drop list for this boss yet.')).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  await overlay.snap('poe2 boss runs citadel card')
})

test("Boss runs panel: PoE 2's new bosses and the four entries now known", async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-boss-runs', wmWants: 'show' }] })
  const panel = overlay.widget('woke-boss-runs')
  await expect(panel.getByText('Needs data')).toBeVisible(SLOW)
  for (const boss of ['Atziri, the Red Queen', 'Zarokh, the Eternal', 'Olroth, Origin of the Fall', 'The Trialmaster', 'Count Geonor', 'Jamanra, the Abomination', 'Tasgul, Swallower of Light', 'Vandroth, Blackblooded Enslaver']) {
    await expect(panel.getByText(boss, { exact: true }).first()).toBeVisible()
  }
  await overlay.snap('poe2 boss runs panel new bosses')
  await panel.getByText('The Bodach', { exact: true }).first().click()
  await expect(panel.getByText('Call of the Shadows').first()).toBeVisible(SLOW)
  await overlay.snap('poe2 boss runs bodach entry')
})

test('Session story: a PoE 2 waystone map gets the after-map toast with its name and tier', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    overlayActive: true,
    patch: c => {
      poe2League(c)
      const w = c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-session-story')
      w.chipPlace = 'center'
      w.chipSeconds = 0
    }
  })
  const t = (m: number, s = 0) => new Date(2026, 11, 1, 15, m, s)
  await overlay.log(enter('HideoutFelled', 'Felled Hideout', 65, 1, t(0)))
  // The widget follows the log once its saved maps and PoE 2's area table
  // load: each try runs one more map until a leave is read live.
  const toast = overlay.page.locator('[data-map-toast]')
  for (let i = 0; i < 5 && !(await toast.isVisible()); i++) {
    const m = 1 + i * 4
    await overlay.log([
      ...enter('MapCrypt', 'Crypt', 79, 20 + i, t(m)),
      info('Doryani: Ah, the Rhoa. Majestic creatures.', t(m, 30)),
      ...enter('HideoutFelled', 'Felled Hideout', 65, 1, t(m + 3))
    ])
    await toast.waitFor({ state: 'visible', timeout: 3000 }).catch(() => {})
  }
  await expect(toast).toBeVisible({ timeout: 5000 })
  const title = toast.locator('[data-map-toast-handle]')
  await expect(title).toContainText('Crypt')
  // Waystone tiers 1-16 are area levels 65-80: level 79 is T15.
  await expect(title).toContainText('T15')
  await overlay.snap('poe2 map toast')
})

test('Death recap: a death in a PoE 2 map shows the checked waystone\'s mods', async ({ overlay, fakeApp }) => {
  fs.rmSync(path.join(fakeApp.opts.userData, 'woke-death-recap-poe2'), { recursive: true, force: true })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-map-mods' }] })
  const icon = overlay.dockIcon('death-recap')
  await overlay.log(HIDEOUT())
  await expect(icon).toHaveCount(0)
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetDeathRecap'))), SLOW).toBe(true)
  await overlay.page.waitForTimeout(300)

  // PoE 2's area rules (tiers, which areas are maps) load from the area table.
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('poe2/areas.json'))), SLOW).toBe(true)
  await overlay.page.waitForTimeout(300)
  // The waystone checked with Alt+M: tier 15, so a level 79 map.
  await overlay.copyItem(poe2Item('RareWaystoneT15Corrupted'), 'Alt + M')
  // Its card is up, not just in the page: that text is there before it opens.
  await expect(overlay.widget('woke-map-check').getByRole('button', { name: 'Close', exact: true })).toBeVisible(SLOW)
  await expect(overlay.page.locator('body')).toContainText('more Monster Life', SLOW)
  overlay.app.focusGame(true)
  await overlay.page.waitForTimeout(300)
  // The tracker follows the log once its saved history and PoE 2's area
  // table load, later under load: each try dies in one more fresh map.
  for (let i = 0; i < 4 && !(await icon.isVisible()); i++) {
    await overlay.log([...enter('MapCrypt', 'Crypt', 79, 42 + i), info(': Exile_one has been slain.')])
    await icon.waitFor({ state: 'visible', timeout: 4000 }).catch(() => {})
  }
  await expect(icon).toBeVisible(SLOW)
  await expect(async () => {
    await overlay.hoverDockIcon('death-recap')
    await expect(overlay.page.locator('[data-death-card]')).toBeVisible({ timeout: 1500 })
  }).toPass(SLOW)
  const card = overlay.page.locator('[data-death-card]')
  await expect(card).toContainText('Crypt')
  await expect(card).toContainText('1st death')
  // A waystone never names its map: matched by tier, so "Likely".
  await expect(card).toContainText(/likely/i)
  await expect(card.locator('[data-death-mod]', { hasText: 'more Monster Life' })).toBeVisible()
  await overlay.snap('poe2 death recap card')
  // The list: a half pip (likely, by tier) under today's heading.
  await card.locator('[data-death-open]').click()
  const row = overlay.page.locator('[data-death-row]').first()
  await expect(row.locator('[data-death-pip]')).toHaveAttribute('data-death-pip', 'half', SLOW)
  await expect(overlay.page.locator('[data-death-day]').first()).toContainText('Today')

  // Saved in PoE 2's own folder.
  const saved = path.join(fakeApp.opts.userData, 'woke-death-recap-poe2', 'deaths.json')
  await expect.poll(() => fs.existsSync(saved) ? JSON.parse(fs.readFileSync(saved, 'utf8')).deaths.length : 0, SLOW).toBeGreaterThan(0)
  const runs = JSON.parse(fs.readFileSync(saved, 'utf8')).runs as Array<{ key: string, match: string }>
  expect(runs.at(-1)).toMatchObject({ key: expect.stringMatching(/^MapCrypt:4\d$/), match: 'likely' })
})

test('Loot filter: Alt+F on a PoE 2 item opens the same card as PoE 1 on our own PoE 2 filter', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }]
  })
  await expect.poll(() => fakeApp.registeredHotkeys(), SLOW).toContain('Alt+F')
  await overlay.copyItem(DIVINE, 'Alt + F')
  // The same card as PoE 1's: the item's Loot row, on PoE 2's Currency page.
  const card = overlay.page.locator('[data-currency-card="Divine Orb"]')
  await expect(card).toBeVisible({ timeout: 30_000 })
  await expect(card.locator('[data-currency-card-now]')).toContainText('Shows')
  await overlay.snap('poe2 loot filter alt f')
})

test('Megalomaniac: a PoE 2 notable searches the PoE 2 trade site by its Allocates option', async ({ overlay }) => {
  await routePoe2(overlay)
  const opened = await catchOpens(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  const win = overlay.page.locator('[data-qa="megalo"]')
  await expect(win).toBeVisible(SLOW)
  // Some tree notables aren't on trade's "Allocates" list (weapons not out yet).
  await expect(win.locator('[data-qa="megalo-unknown"]')).toContainText('Allocates', SLOW)
  await win.locator('[data-qa="megalo-filter"] input').fill('Sniper')
  const notable = win.locator('[data-qa="megalo-notable"]', { hasText: 'Sniper' }).first()
  await expect(notable).toBeVisible(SLOW)
  await notable.click()
  await expect(notable).toHaveAttribute('data-state', 'want')
  // Group heads draw their tag's icon, round (tag icons; the art itself is checked on Pale Sovereign and Rare jewels).
  const headIcon = win.locator('[data-qa="megalo-group"]').first().locator('[data-tag-icon]').first()
  await expect(headIcon).toBeVisible()
  const hb = await headIcon.boundingBox()
  expect(hb && Math.abs(hb.width - hb.height) < 0.5).toBe(true)
  // Rows with a fixed weight column: editing a weight never changes the row's size (jewel polish 3).
  const box = await notable.boundingBox()
  await notable.locator('[data-qa="megalo-weight"]').fill('40')
  await notable.locator('[data-qa="megalo-weight"]').press('Tab')
  await expect(notable.getByRole('button', { name: /Back to the suggested/ })).toBeVisible()
  const after = await notable.boundingBox()
  expect([after!.width, after!.height]).toEqual([box!.width, box!.height])
  // One build strip (Tags only in PoE 2), the rule chip, and Save search in PoE 2 too (jewel polish 1, 6).
  const panel = overlay.page.locator('[data-w-panel]').filter({ has: win })
  await expect(panel.locator('[data-qa="jewel-build-source"]')).toHaveText('Tags only')
  await expect(win.locator('[data-qa="megalo-rule"]')).toHaveText(/1 of 1/)
  await expect(win.locator('[data-qa="megalo-save-search"]')).toHaveCount(1)
  await win.locator('[data-qa="megalo-search"]').click()
  await expect.poll(opened).toHaveLength(1)
  const url = new URL((await opened())[0])
  expect(url.pathname).toBe(`/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  expect(decodeURIComponent(url.search)).toContain('enchant.stat_2954116742')
  await overlay.snap('poe2 megalomaniac')
})

test('Item lookup: the wiki and poedb keys open PoE 2\'s own sites, and Ctrl+Space searches poe2wiki', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    patch: c => {
      poe2League(c)
      const check = c.widgets.find((w: { wmType: string }) => w.wmType === 'item-check')
      check.wikiKey = 'Alt + W'
      check.poedbKey = 'Alt + Q'
    }
  })
  await overlay.copyItem(poe2Item('UniqueMageblood'), 'Alt + W')
  const view = overlay.page.locator('webview:visible')
  await expect(view).toHaveAttribute('src', 'https://www.poe2wiki.net/wiki/Mageblood', SLOW)
  await overlay.page.getByRole('tab', { name: /poedb/ }).click()
  await expect(overlay.page.locator('webview:visible')).toHaveAttribute('src', 'https://poe2db.tw/us/Mageblood')
  await overlay.snap('poe2 item lookup')

  // An item the data doesn't know yet (new in 1.0) still opens, by its name.
  await overlay.page.keyboard.press('Escape')
  overlay.app.focusGame(true)
  await overlay.copyItem('Item Class: Helmets\r\nRarity: Unique\r\nThe Made Up Crown\r\nGuarded Helm\r\n--------\r\nArmour: 42\r\n--------\r\nItem Level: 80\r\n', 'Alt + W')
  await expect(overlay.page.locator('webview:visible')).toHaveAttribute('src', 'https://www.poe2wiki.net/wiki/The_Made_Up_Crown', SLOW)

  await overlay.page.keyboard.press('Escape')
  overlay.app.focusGame(true)
  await overlay.pressHotkey('Ctrl + Space')
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toBeVisible()
  await box.fill('Mageblood')
  await expect(palette.getByText('Search poe2wiki for "Mageblood"')).toBeVisible(SLOW)
})

test('New item search: a PoE 2 unique the data doesn\'t know is searched by name on the PoE 2 trade site', async ({ overlay }) => {
  const trade = await routePoe2(overlay)
  const opened = await catchOpens(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem([
    'Item Class: Gloves',
    'Rarity: Unique',
    'Hollowmourn Grip',
    'Rope Cuffs',
    '--------',
    'Evasion Rating: 40',
    '--------',
    'Item Level: 81',
    '--------',
    '{ Unique Modifier }',
    '+50 to maximum Life'
  ].join('\n'))
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('new-item-search')).toBeVisible(SLOW)
  await expect(panel).toContainText('Hollowmourn Grip')
  await expect(panel.locator('[data-new-item-count]')).toHaveText('5', SLOW)
  // Listings draw PoE 2's exalted coin with its short word.
  await expect(panel.locator('[data-new-item-row]').filter({ hasText: /^\s*3\s*ex/ }).locator('img[alt="exalted"]').first()).toBeVisible()
  expect(trade.searches[0].url).toContain(`/api/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  expect(trade.searches[0].body.query).toMatchObject({ name: 'Hollowmourn Grip', type: 'Rope Cuffs' })
  // Its trade page is PoE 2's too.
  await panel.getByRole('button', { name: 'Open on trade site' }).click()
  await expect.poll(opened).toHaveLength(1)
  expect(new URL((await opened())[0]).pathname).toBe(`/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
})

test('Claude link: in PoE 2 it offers PoE 2\'s tools, its league and the last PoE 2 item', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true })
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  // The hidden unlock: the Economy heading 5 times.
  const economy = settings.locator('.w-group-label', { hasText: 'Economy' }).first()
  for (let i = 0; i < 5; i++) await economy.click()
  const link = settings.getByRole('switch', { name: 'AI link' })
  await expect(link).toBeVisible(SLOW)
  await link.click()
  await expect(settings.locator('[data-claude-link] code')).toHaveText('http://127.0.0.1:8586/mcp', SLOW)
  try {
    const token = JSON.parse(fs.readFileSync(path.join(fakeApp.opts.userData, 'apt-data', 'woke-claude-link.json'), 'utf8')).token as string
    const rpc = async (method: string, params: object = {}) => {
      const res = await fetch('http://127.0.0.1:8586/mcp', {
        method: 'POST',
        headers: { 'content-type': 'application/json', authorization: `Bearer ${token}` },
        body: JSON.stringify({ jsonrpc: '2.0', id: 1, method, params })
      })
      return (await res.json()).result
    }
    const call = async (name: string) => JSON.parse((await rpc('tools/call', { name, arguments: {} })).content[0].text)
    const names = (await rpc('tools/list')).tools.map((t: { name: string }) => t.name)
    expect(names).toContain('prices')
    expect(names).toContain('last_item')
    // PoE 1 only: no PoE 2 stash, PoB or atlas behind these.
    for (const poe1 of ['stash', 'net_worth', 'pob_builds', 'atlas_strategies', 'suggest_filter_change']) expect(names).not.toContain(poe1)
    expect(await call('status')).toMatchObject({ game: 'Path of Exile 2', league: POE2_LEAGUE })
    // An item copied in game: the last item Claude reads.
    overlay.app.focusGame(true)
    await overlay.copyItem(poe2Item('UniqueMageblood'))
    await expect.poll(async () => JSON.stringify(await call('last_item')), SLOW).toContain('Mageblood')
  } finally {
    // Hide experimental again, which turns the link off: the prefs last the
    // worker. Asked over the overlay's own socket, as its Hide button does
    // (the price check now holds the overlay).
    await overlay.page.evaluate(() => new Promise<void>((resolve) => {
      const ws = new WebSocket(`ws://${location.host}/events`)
      ws.onopen = () => {
        ws.send(JSON.stringify({ name: 'CLIENT->MAIN::woke-request', payload: { id: 'e2e-hide-experimental', op: 'experimental-set', args: { unlocked: false } } }))
        setTimeout(() => { ws.close(); resolve() }, 500)
      }
      ws.onerror = () => resolve()
    }))
  }
  await expect.poll(() => fetch('http://127.0.0.1:8586/mcp', { method: 'POST' }).then(() => 'open', () => 'closed'), SLOW).toBe('closed')
})

// The log line comes while PoE 2's own chunks are still on their way: it's
// kept until they are in, not dropped.
test('Drop counter and League mechanics: a zone entered before their PoE 2 data is in still counts', async ({ overlay }) => {
  await routePoe2(overlay)
  let release = () => {}
  const held = new Promise<void>(resolve => { release = resolve })
  const asked: string[] = []
  await overlay.page.route(/\/assets\/(mechanics|drops)-[^/]*\.js/, async route => {
    asked.push(route.request().url())
    await held
    await route.continue()
  })
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    widgets: [{
      wmType: 'woke-drop-counter',
      wmFlags: ['invisible-on-blur'],
      wmTitle: 'Drop counter',
      anchor: { pos: 'cc', x: 50, y: 50 },
      items: [],
      maps: 0,
      poe2: { items: [{ type: '', name: 'Divine Orb', drops: [0] }], maps: 10 },
      autoCountMaps: true,
      layout: 'list',
      hotkey: null
    }, { wmType: 'woke-mechanics' }]
  })
  await expect.poll(() => new Set(asked).size).toBeGreaterThanOrEqual(2)
  await overlay.log([...enter('MapCrypt', 'Crypt', 79, 11), ...enter('ExpeditionSubArea_Forest', 'Forest', 80, 12)])
  release()
  await expect(overlay.dockIcon('mechanics')).toBeVisible(SLOW)
  await expect(overlay.dockIcon('drop-counter').getByText('11', { exact: true })).toBeVisible(SLOW)
  expect(overlay.errors).toEqual([])
})
