// The Jewel searcher's Timeless tab (WOKEPOET-1138): it opens on the jewel in
// your build, lists the best seeds for the stats you want beside the ring they
// change, and looks their prices up in one trade search. PoE 1 only.
import fs from 'fs'
import path from 'path'
import type { Route } from '@playwright/test'
import { test, expect, FIXTURES, tempDir } from './harness'
import type { Overlay } from './harness'
import { catchOpens, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }
const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

// The Showcase build with Lethal Pride 15191 in a socket, taking the notables in its ring.
const SOCKET = 26725
const tree = JSON.parse(fs.readFileSync(path.join(FIXTURES, '../../renderer/public/data/tree/passive-tree.json'), 'utf8')) as { nodes: Array<[number, number, number, string, string]> }
function buildWithJewel (): string {
  const [, sx, sy] = tree.nodes.find(n => n[0] === SOCKET)!
  const ring = tree.nodes.filter(n => n[0] < 0x10000 && ['notable', 'small', 'key'].includes(n[3]) && Math.hypot(n[1] - sx, n[2] - sy) < 1800).map(n => n[0])
  const xml = fs.readFileSync(path.join(FIXTURES, 'pob/Showcase.xml'), 'utf8')
    .replace('<ItemSet id="1"', `<Item id="9">
			Rarity: UNIQUE
Lethal Pride
Timeless Jewel
Radius: Large
Implicits: 0
Commanded leadership over 15191 warriors under Kaom
Passives in radius are Conquered by the Karui
Historic
		</Item>
		<ItemSet id="1"`)
    .replace('<Spec title="Endgame">', `<Spec title="Endgame" nodes="${[SOCKET, ...ring].join(',')}"><Sockets><Socket nodeId="${SOCKET}" itemId="9"/></Sockets>`)
  const dir = tempDir('timeless-build')
  fs.writeFileSync(path.join(dir, 'Juggernaut.xml'), xml)
  return dir
}

// The same build as an Assassin with Reclaimed Malevolence 6696 (Opportunistic
// becomes From Below) and nothing but the way from its socket to the Shadow's start.
const OPPORTUNISTIC = 19083
const ZORATH_SOCKET = 41263
function zorathBuild (): string {
  const file = JSON.parse(fs.readFileSync(path.join(FIXTURES, '../../renderer/public/data/tree/timeless.json'), 'utf8')) as { asc: Array<[string, number, number, number[]]>, nodes: Array<[number, number, number, number[]]> }
  const [, start, , notables] = file.asc.find(a => a[0] === 'Assassin')!
  const links = new Map(file.nodes.map(n => [n[0], n[3]]))
  const all = tree.nodes as unknown as Array<[number, number, number, string, string, string[], number[]]>
  const beside = new Set(all.flatMap(n => n[0] === start ? n[6] : n[6].includes(start) ? [n[0]] : []))
  const onTree = new Set(all.filter(n => ['small', 'notable', 'key', 'jewel'].includes(n[3])).map(n => n[0]))
  const from = new Map([[ZORATH_SOCKET, 0]])
  let end = 0
  for (const id of from.keys()) {
    if (beside.has(id)) { end = id; break }
    for (const n of links.get(id) ?? []) if (onTree.has(n) && !from.has(n)) from.set(n, id)
  }
  const way: number[] = []
  for (let at = end; at; at = from.get(at)!) way.push(at)
  const xml = fs.readFileSync(path.join(FIXTURES, 'pob/Showcase.xml'), 'utf8')
    .replace('className="Witch" ascendClassName="Elementalist"', 'className="Shadow" ascendClassName="Assassin"')
    .replace('<ItemSet id="1"', `<Item id="9">
			Rarity: UNIQUE
Reclaimed Malevolence
Assembled Eye Jewel
Implicits: 0
Binding 6696 souls to phylacteries to sustain Zorath
		</Item>
		<ItemSet id="1"`)
    .replace('<Spec title="Endgame">', `<Spec title="Endgame" nodes="${[...way, start, OPPORTUNISTIC, notables.find(n => n !== OPPORTUNISTIC)].join(',')}"><Sockets><Socket nodeId="${ZORATH_SOCKET}" itemId="9"/></Sockets>`)
  const dir = tempDir('timeless-zorath')
  fs.writeFileSync(path.join(dir, 'Juggernaut.xml'), xml)
  return dir
}

const build = (dir: string) => ({
  wmType: 'woke-pob-builds',
  wmWants: 'hide' as const,
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tl', x: 4, y: 12 },
  buildsDir: dir,
  pobExe: '',
  pinned: [],
  activeBuild: 'Juggernaut.xml',
  followChars: {},
  loadouts: {}
})

// A trade site that sells the 1st and 3rd seed asked for.
async function routeTrade (overlay: Overlay) {
  const searches: any[] = [] // eslint-disable-line @typescript-eslint/no-explicit-any
  let sold: number[] = []
  await overlay.page.route('**/api/trade/search/**', (route: Route) => {
    const body = JSON.parse(route.request().postData() ?? '{}')
    searches.push(body)
    const seeds: number[] = body.query.stats[0].filters.map((f: { value: { min: number } }) => f.value.min)
    sold = [seeds[0], seeds[2]]
    return route.fulfill({ contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'tq', complexity: 4, total: 2, result: ['s0', 's1'] }) })
  })
  await overlay.page.route('**/api/trade/fetch/**', (route: Route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: sold.map((seed, i) => ({
        id: `s${i}`,
        item: { ilvl: 85, name: 'Lethal Pride', typeLine: 'Timeless Jewel', explicitMods: [`Commanded leadership over ${seed} warriors under Kaom\nPassives in radius are Conquered by the Karui`, 'Historic'] },
        listing: { indexed: new Date().toISOString(), price: { type: '~price', amount: i ? 3 : 40, currency: i ? 'divine' : 'chaos' }, account: { name: `exile${i}#1`, lastCharacterName: `Exile${i}`, online: { league: 'Standard' } } }
      }))
    })
  }))
  return searches
}

const windowOf = (overlay: Overlay) => overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })

// Opens one of the tab's dropdowns and clicks a line. Every line has its picture.
async function pick (overlay: Overlay, qa: string, label: string) {
  await windowOf(overlay).locator(`[data-qa="${qa}"]`).click(SLOW)
  await overlay.page.getByRole('menu').getByText(label, { exact: true }).click()
  await expect(overlay.page.getByRole('menu')).toHaveCount(0)
}

test('PoE 1: the Timeless tab lists the best seeds for your jewel and socket, and prices them in one search', async ({ overlay }) => {
  const searches = await routeTrade(overlay)
  const opened = await catchOpens(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }, build(buildWithJewel())] })
  const win = windowOf(overlay)
  await win.getByRole('tab', { name: 'Timeless' }).click()
  const tab = win.locator('[data-qa="timeless"]')
  // Opens on the jewel you have, its conqueror and its socket.
  await expect(tab.locator('[data-qa="timeless-jewel"]')).toHaveAttribute('data-value', 'karui', SLOW)
  await expect(tab.locator('[data-qa="timeless-conqueror"]')).toHaveAttribute('data-value', 'kaom', SLOW)
  await expect(tab.locator('[data-qa="timeless-socket"]')).toHaveAttribute('data-value', String(SOCKET))
  await expect(tab.locator('[data-qa="timeless-ring"] canvas')).toBeVisible()

  // The dropdowns show the game's own art, on the button and in the list.
  for (const [qa, least] of [['timeless-jewel', 10], ['timeless-conqueror', 3], ['timeless-socket', 21]] as const) {
    await expect(tab.locator(`[data-qa="${qa}"] img`)).toBeVisible()
    await tab.locator(`[data-qa="${qa}"]`).click()
    const art = overlay.page.getByRole('menu').locator('img')
    await expect.poll(() => art.count()).toBeGreaterThanOrEqual(least)
    if (qa !== 'timeless-jewel') await expect.poll(() => art.evaluateAll(els => els.filter(e => !(e as HTMLImageElement).naturalWidth).length)).toBe(0)
    await overlay.snap(`${qa} menu`)
    await overlay.page.keyboard.press('Escape')
    await expect(overlay.page.getByRole('menu')).toHaveCount(0)
    await expect(tab.locator(`[data-qa="${qa}"]`)).toBeFocused()
  }

  // By the keys: the list opens on the picked line, Down and Space take the next one.
  const lord = tab.locator('[data-qa="timeless-conqueror"]')
  for (const [key, id] of [['ArrowDown', 'rakiata'], ['ArrowUp', 'kaom']]) {
    await lord.focus()
    await overlay.page.keyboard.press('Enter')
    await expect(overlay.page.getByRole('menu')).toBeFocused()
    await overlay.page.keyboard.press(key)
    await overlay.page.keyboard.press('Space')
    await expect(lord).toHaveAttribute('data-value', id)
    await expect(lord).toBeFocused()
  }

  // A window too short for the sockets scrolls the list, and the keys keep the line in view.
  await overlay.page.setViewportSize({ width: 1920, height: 520 })
  await tab.locator('[data-qa="timeless-socket"]').click()
  const list = overlay.page.getByRole('menu')
  await overlay.page.keyboard.press('ArrowUp')
  await expect(list.getByRole('menuitemcheckbox').last()).toBeInViewport({ ratio: 1 })
  const box = (await list.boundingBox())!
  expect(box.y + box.height).toBeLessThanOrEqual(520)
  await overlay.page.keyboard.press('Escape')
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })

  // Type a stat, Enter adds it.
  const add = tab.locator('[data-qa="timeless-add"] input, input[data-qa="timeless-add"]').first()
  await add.fill('damage')
  await expect(tab.locator('[data-qa="timeless-option"] img').first()).toBeVisible()
  await overlay.snap('timeless stat list')
  await add.fill('double damage')
  await add.press('Enter')
  await add.fill('to strength')
  await add.press('Enter')
  await expect(tab.locator('[data-qa="timeless-want"]')).toHaveCount(2)
  const seeds = tab.locator('[data-qa="timeless-seed"]')
  await expect(seeds).toHaveCount(30, SLOW)
  await expect(tab.locator('[data-qa="timeless-mine"]')).toContainText('15191')
  await expect(tab.locator('[data-qa="timeless-standing"]')).toContainText(/Your 15191 is [\d,]+(st|nd|rd|th) of [\d,]+ seeds/)
  await overlay.snap('timeless seeds')
  // Six or more hits: five dots and the number, never fewer dots than five hits have.
  const cells = await seeds.locator('td [aria-label]').evaluateAll(els => els.map(e => ({ n: Number(e.getAttribute('aria-label')), dots: e.querySelectorAll('i').length, text: e.textContent!.trim() })).filter(c => c.n > 0))
  expect(cells.some(c => c.n > 5)).toBe(true)
  for (const c of cells) expect(c).toEqual({ n: c.n, dots: Math.min(c.n, 5), text: c.n > 5 ? String(c.n) : '' })

  // The ring and its list show the seed under the mouse, and the window keeps its size.
  const before = (await win.boundingBox())!.height
  const first = await tab.locator('[data-qa="timeless-key"]').innerText()
  await seeds.nth(12).hover()
  await expect(tab.locator('[data-qa="timeless-key"]')).not.toHaveText(first)
  expect((await win.boundingBox())!.height).toBe(before)

  // The list of stats goes away with a click elsewhere, and a click on the box brings it back.
  await add.click()
  await expect(tab.locator('[data-qa="timeless-options"]')).toBeVisible()
  await tab.locator('[data-qa="timeless-weight"]').nth(1).click()
  await expect(tab.locator('[data-qa="timeless-options"]')).toHaveCount(0)

  // A lock keeps only seeds that have the stat; a number changes the order.
  await tab.locator('[data-qa="timeless-must"]').nth(1).click()
  await expect(tab.locator('[data-qa="timeless-must"]').nth(1)).toHaveAttribute('aria-checked', 'true')
  const scores = async () => (await seeds.locator('td:nth-child(2)').allInnerTexts()).map(Number)
  const was = await scores()
  await tab.locator('[data-qa="timeless-weight"]').nth(0).fill('300')
  await tab.locator('[data-qa="timeless-weight"]').nth(0).press('Tab')
  await expect.poll(async () => (await scores())[0]).toBeGreaterThan(was[0])
  const now = await scores()
  expect(now).toEqual([...now].sort((a, b) => b - a))

  // One search for the top 30, by Kaom's number alone.
  await tab.locator('[data-qa="timeless-search"]').click()
  await expect(seeds.nth(0).locator('[data-qa="timeless-price"]')).toContainText('40')
  await expect(seeds.nth(1).locator('[data-qa="timeless-price"]')).toHaveText('none')
  await expect(seeds.nth(2).locator('[data-qa="timeless-price"]')).toContainText('3')
  expect(searches).toHaveLength(1)
  expect(searches[0].query.stats[0].filters).toHaveLength(30)
  expect(new Set(searches[0].query.stats[0].filters.map((f: { id: string }) => f.id))).toEqual(new Set(['explicit.pseudo_timeless_jewel_kaom']))
  expect(searches[0].query.name).toBe('Lethal Pride')
  await overlay.snap('timeless seeds priced')

  // A price opens that seed on the trade site.
  const seed = (await seeds.nth(1).locator('td').first().innerText()).trim()
  await seeds.nth(1).locator('[data-qa="timeless-price"]').click()
  await expect.poll(opened).toHaveLength(1)
  expect(decodeURIComponent((await opened())[0])).toContain(`"value":{"min":${seed},"max":${seed}}`)
})

test('PoE 1: an Abyss jewel, no build: every passive its seed reaches counts', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  const win = windowOf(overlay)
  await win.getByRole('tab', { name: 'Timeless' }).click()
  const tab = win.locator('[data-qa="timeless"]')
  await pick(overlay, 'timeless-jewel', 'Destructive Aspiration')
  const add = tab.locator('[data-qa="timeless-add"] input, input[data-qa="timeless-add"]').first()
  await add.fill('maximum life')
  await add.press('Enter')
  await expect(tab.locator('[data-qa="timeless-seed"]')).toHaveCount(30, SLOW)
  await expect(tab.locator('[data-qa="timeless-mine"]')).toHaveCount(0)
  await overlay.snap('timeless seeds abyss')
})

test("PoE 1: Zorath's jewel follows your way to the start, and says which ascendancy notable each seed changes", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show', tab: 'timeless' }, build(zorathBuild())] })
  const tab = windowOf(overlay).locator('[data-qa="timeless"]')
  await expect(tab.locator('[data-qa="timeless-jewel"]')).toHaveAttribute('data-value', 'zorath', SLOW)
  await expect(tab.locator('[data-qa="timeless-socket"]')).toHaveAttribute('data-value', String(ZORATH_SOCKET))
  const add = tab.locator('[data-qa="timeless-add"] input, input[data-qa="timeless-add"]').first()
  await add.fill('from below')
  await add.press('Enter')
  await expect(tab.locator('[data-qa="timeless-want"]')).toHaveCount(1)
  const seeds = tab.locator('[data-qa="timeless-seed"]')
  await expect(seeds).toHaveCount(30, SLOW)
  // Only notables your build takes count, so each of these seeds changes one of yours.
  await expect(seeds.locator('[data-qa="timeless-pick"][data-mine]')).toHaveCount(30)
  const own = tab.locator('[data-qa="timeless-mine"]')
  await expect(own).toContainText('6696')
  await expect(own.locator('[data-qa="timeless-pick"]')).toHaveAttribute('aria-label', 'Opportunistic')
  await expect.poll(() => tab.locator('[data-qa="timeless-pick"] img, [data-qa="timeless-key"] img').evaluateAll(els => els.filter(e => (e as HTMLImageElement).naturalWidth).length)).toBe(32)
  await own.locator('[data-qa="timeless-pick"]').hover()
  await expect(overlay.page.getByText('Opportunistic becomes From Below')).toBeVisible()
  await overlay.snap('timeless seeds zorath')

  // Seeds that leave your ascendancy alone can't give it; a stat for the way there they can.
  await tab.locator('[data-qa="timeless-keep"]').getByText('Keep my ascendancy').click()
  await expect(tab.locator('[data-qa="timeless-empty"]')).toBeVisible()
  await tab.locator('[data-qa="timeless-remove"]').click()
  await add.fill('')
  await add.click()
  await tab.locator('[data-qa="timeless-option"]').first().click()
  await expect(seeds.first()).toBeVisible(SLOW)
  await expect(seeds.locator('[data-qa="timeless-pick"][data-mine]')).toHaveCount(0)
  await overlay.snap('timeless seeds zorath kept')

  // A socket your build doesn't reach says so.
  await tab.locator('[data-qa="timeless-socket"]').click()
  await overlay.page.getByRole('menuitemcheckbox').last().click()
  await expect(tab.locator('[data-qa="timeless-empty"]')).toContainText("doesn't reach this socket")
})

test('PoE 1: picks still save after Settings replaced the whole config', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show', tab: 'timeless' }] })
  const jewel = windowOf(overlay).locator('[data-qa="timeless-jewel"]')
  await pick(overlay, 'timeless-jewel', 'Militant Faith')
  const saved = async () => {
    overlay.app.clearReceived()
    await overlay.page.evaluate(() => window.dispatchEvent(new Event('blur')))
    return (await overlay.app.waitForReceived('CLIENT->MAIN::save-config')).contents as string
  }
  const chosen = (text: string) => JSON.parse(text).widgets.filter((w: { wmType: string, tab: string }) => w.wmType === 'woke-megalo' && w.tab === 'timeless').map((w: { timeless: { jewel: string } }) => w.timeless.jewel)
  const first = await saved()
  expect(chosen(first)).toEqual(['templar'])
  // Another page's save: the same settings, taken in as a new config.
  overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: `${first} ` } } as never)
  await overlay.page.waitForTimeout(500)
  await expect(jewel).toHaveAttribute('data-value', 'templar', SLOW)
  await pick(overlay, 'timeless-jewel', 'Glorious Vanity')
  await expect(jewel).toHaveAttribute('data-value', 'vaal')
  expect(chosen(await saved())).toEqual(['vaal'])
})

test('PoE 2: the Jewel searcher has no Timeless tab, even when PoE 1 left it open', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show', tab: 'timeless' }] })
  const tabs = windowOf(overlay).getByRole('tablist')
  await expect(tabs.getByRole('tab')).toHaveText(['Megalomaniac', 'Pale Sovereign', 'Rare jewels'], SLOW)
  await expect(windowOf(overlay).locator('[data-qa="megalo"]')).toBeVisible(SLOW)
  await expect(windowOf(overlay).locator('[data-qa="timeless"]')).toHaveCount(0)
})
