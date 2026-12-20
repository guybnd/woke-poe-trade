// PoE 1 special items on the price check: an Inscribed Ultimatum's deal in
// one line (WOKEPOET-907), and a Chronicle of Atzoatl's open rooms with
// poe.ninja's price for each and a button that opens that room's trade search
// (WOKEPOET-908). Neither adds a trade search to the check's own. PoE 2's Inscribed
// Ultimatum (a real copy) shows no deal.
// The Ultimatum copies are rebuilt from live PoE 1 trade listings in the
// game's wording, not a real Ctrl+C.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { catchOpens, poe2Item, poe2League, routePoe2 } from './poe2-world'

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FLAT = [0, 0, 0, 0, 0, 0, 0]
const row = (name: string, chaos: number, variant?: string) => ({ name, ...(variant ? { variant } : {}), chaos, graph: FLAT })
const EXTRA = [
  { type: 'Currency', lines: [row("Gemcutter's Prism", 1.5)] },
  { type: 'UniqueWeapon', lines: [row("Jorrhast's Blacksteel", 42, 'Steelhead')] },
  { type: 'UniqueArmour', lines: [row('Eclipse Solaris', 9, 'Ezomyte Burgonet')] },
  {
    type: 'IncursionTemple',
    lines: [
      row('Locus of Corruption (Tier 3)', 8391, 'Temple'), row("Doryani's Institute (Tier 3)", 1678, 'Temple'),
      row('Apex of Atzoatl', 106, 'Temple'), row('Breach Containment Chamber (Tier 2)', 92, 'Temple'),
      row('Royal Forge (Tier 2)', 20, 'Temple'), row('Hall of Offerings (Tier 2)', 10, 'Temple'),
      row("Surveyor's Study (Tier 1)", 20, 'Temple'), row('Banquet Hall', 15, 'Temple'),
      row('Wealth of the Vaal (Tier 3)', 20, 'Temple'), row('Tombs', 18, 'Temple'), row('Halls', 20, 'Temple')
    ]
  }
].map(b => JSON.stringify(b)).join(',')
const SLOW = { timeout: 20_000 }

async function setup (overlay: Overlay) {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${EXTRA},{"type":"`)
  }))
  const searches: unknown[] = []
  await overlay.page.route('**/api/trade/search/**', async (route) => {
    searches.push(route.request().postDataJSON())
    await route.fulfill({
      contentType: 'application/json',
      headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
      body: JSON.stringify({ id: 'q', total: 0, result: [] })
    })
  })
  const opened = await catchOpens(overlay)
  await overlay.boot()
  return { searches, opened }
}

test('Inscribed Ultimatum: reward, sacrifice and verdict in one line', async ({ overlay }) => {
  const { searches } = await setup(overlay)
  await overlay.copyItem('items/ultimatum-unique.txt')
  const strip = overlay.widget('price-check').locator('[data-woke-ultimatum]')
  await expect(strip.locator('[data-ultimatum-verdict]')).toHaveText('Worth running', SLOW)
  await expect(strip.locator('[data-ultimatum-net]')).toHaveText('+33 c')
  await expect(strip.locator('[data-ultimatum-reward]')).toContainText("Jorrhast's Blacksteel")
  await expect(strip.locator('[data-ultimatum-reward]')).toContainText('42')
  await expect(strip.locator('[data-ultimatum-sacrifice]')).toContainText('Eclipse Solaris')
  await expect(strip.locator('[data-ultimatum-sacrifice]')).toContainText('9')
  // poe.ninja has no row for the Ultimatum itself here.
  await expect(strip.locator('[data-ultimatum-own]')).toHaveCount(0)
  await overlay.snap('ultimatum unique swap')

  await overlay.copyItem('items/ultimatum-currency.txt')
  await expect(strip.locator('[data-ultimatum-reward]')).toContainText('10×', SLOW)
  await expect(strip.locator('[data-ultimatum-sacrifice]')).toContainText('5×')
  await expect(strip.locator('[data-ultimatum-verdict]')).toHaveText('Worth running')
  await expect(strip.locator('[data-ultimatum-reward]')).toContainText('15')
  await overlay.snap('ultimatum doubled currency')
  // Only the check's own search for the Ultimatum: the panel searches nothing.
  expect(searches.length).toBeLessThanOrEqual(2)
  for (const s of searches as Array<{ query: { type: string } }>) expect(s.query.type).toBe('Inscribed Ultimatum')
  expect(overlay.errors).toEqual([])
})

test('Chronicle of Atzoatl: open rooms priced, a room opens its own trade search', async ({ overlay }) => {
  const { searches, opened } = await setup(overlay)
  await overlay.copyItem('items/chronicle-atzoatl.txt')
  const strip = overlay.widget('price-check').locator('[data-woke-temple]')
  const rooms = strip.locator('[data-temple-room]')
  await expect(rooms).toHaveCount(4, SLOW)
  await expect(rooms.nth(0)).toHaveAttribute('data-temple-room', 'Locus of Corruption (Tier 3)')
  await expect(rooms.nth(1)).toHaveAttribute('data-temple-room', "Doryani's Institute (Tier 3)")
  await expect(rooms.nth(2)).toHaveAttribute('data-temple-room', 'Apex of Atzoatl')
  await expect(rooms.nth(3)).toHaveAttribute('data-temple-room', 'Breach Containment Chamber (Tier 2)')
  // Tier 3 rooms by name alone, as in the mock.
  await expect(rooms.nth(0)).toContainText('Locus of Corruption')
  await expect(rooms.nth(0)).not.toContainText('Tier 3')
  await expect(rooms.nth(3)).toContainText('(Tier 2)')
  // Obstructed and ordinary rooms aren't listed.
  await expect(strip).not.toContainText('Wealth of the Vaal')
  await expect(strip).not.toContainText('Banquet Hall')
  await overlay.snap('chronicle rooms')

  const before = searches.length
  await rooms.nth(1).locator('[data-temple-trade]').click()
  const links = await opened()
  expect(links).toHaveLength(1)
  const q = JSON.parse(decodeURIComponent(links[0].split('?q=')[1]))
  expect(q.query.type).toBe('Chronicle of Atzoatl')
  const stats = q.query.stats.flatMap((g: { filters: unknown[] }) => g.filters)
  expect(stats).toEqual([expect.objectContaining({ id: 'pseudo.pseudo_temple_gem_room_3', value: { option: 1 } })])
  // Each line ends with one icon only (pick A, 2026-12-19): search the room alone, no text button.
  await expect(rooms.nth(1).locator('button')).toHaveCount(1)
  await expect(rooms.nth(1).locator('button')).toHaveText([''])
  await expect(rooms.nth(1).locator('[data-temple-trade] .fa-search')).toHaveCount(1)
  await expect(rooms.nth(1).locator('[data-temple-trade]')).toHaveAttribute('title', /Doryani's Institute open/)
  await expect(strip.locator('[data-temple-bulk]')).toHaveCount(0)
  // Search all ticked, under the list: the ticked rooms (Locus, Doryani's, the Apex) in one link, Breach (unticked) not.
  const all3 = strip.locator('[data-temple-search-ticked]')
  await expect(all3).toHaveText('Search all ticked')
  await expect(all3.locator('.fa-layer-group')).toHaveCount(1)
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveText('3')
  await expect(all3).toHaveAttribute('title', /all 3 ticked rooms/)
  await all3.click()
  const all = await opened()
  expect(all).toHaveLength(2)
  const bq = JSON.parse(decodeURIComponent(all[1].split('?q=')[1]))
  const bulkIds = bq.query.stats.flatMap((g: { filters: Array<{ id: string }> }) => g.filters).map((f: { id: string }) => f.id)
  expect(bulkIds).toHaveLength(3)
  expect(bulkIds.some((id: string) => id.includes('breach'))).toBe(false)
  expect(bulkIds).toEqual(expect.arrayContaining(['pseudo.pseudo_temple_gem_room_3', 'pseudo.pseudo_temple_corruption_room_3']))
  // Opening a link isn't a search in the app.
  expect(searches).toHaveLength(before)
  expect(overlay.errors).toEqual([])
})

test('Chronicle of Atzoatl: tick several rooms on the strip, one search asks for all of them', async ({ overlay }) => {
  const { searches } = await setup(overlay)
  await overlay.copyItem('items/chronicle-atzoatl.txt')
  const panel = overlay.widget('price-check')
  const strip = panel.locator('[data-woke-temple]')
  const room = (name: string) => strip.locator(`[data-temple-room="${name}"]`)
  const tick = (name: string) => room(name).locator('[data-temple-tick]')
  await expect(strip.locator('[data-temple-room]')).toHaveCount(4, SLOW)
  // The search's own defaults: the Tier 3 rooms and the Apex ticked, Breach not.
  await expect(tick('Locus of Corruption (Tier 3)')).toBeChecked()
  await expect(tick("Doryani's Institute (Tier 3)")).toBeChecked()
  await expect(tick('Apex of Atzoatl')).toBeChecked()
  await expect(tick('Breach Containment Chamber (Tier 2)')).not.toBeChecked()
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveText('3')
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveAttribute('title', 'Ticked rooms are searched together: the search asks for a Chronicle with all 3.')
  // The rooms are ticked here only: the stat rows below leave them out.
  await expect(panel.getByText(/Doryani's Institute/)).toHaveCount(1)
  const asked = () => (searches.at(-1) as { query: { stats: Array<{ filters: Array<{ id: string, disabled?: boolean }> }> } })
    .query.stats.flatMap(g => g.filters).filter(f => !f.disabled).map(f => f.id)
  await expect.poll(() => searches.length, SLOW).toBeGreaterThan(0)
  expect(asked()).toEqual(expect.arrayContaining(['pseudo.pseudo_temple_gem_room_3', 'pseudo.pseudo_temple_corruption_room_3']))
  expect(asked().some(id => id.includes('breach'))).toBe(false)

  // My temple: mixed (Breach unticked); one click ticks every important room in one search.
  // (Each step is a query not searched before: a repeat would come from the app's trade cache.)
  const mine = strip.locator('[data-temple-mine-tick]')
  await expect(strip.locator('[data-temple-mine]')).toContainText('My temple')
  // Its rule is in the hover now, the rooms it ticks in the round badge.
  await expect(strip.locator('[data-temple-mine]')).not.toContainText('ticks Tier 3')
  await expect(strip.locator('[data-temple-mine]')).toHaveAttribute('title', /Tier 3 rooms, the Apex/)
  expect(await mine.evaluate(el => (el as HTMLInputElement).indeterminate)).toBe(true)
  let before = searches.length
  await mine.click()
  await expect.poll(() => searches.length, SLOW).toBe(before + 1)
  await expect(mine).toBeChecked()
  for (const name of ['Locus of Corruption (Tier 3)', "Doryani's Institute (Tier 3)", 'Apex of Atzoatl', 'Breach Containment Chamber (Tier 2)']) await expect(tick(name)).toBeChecked()
  await expect(strip.locator('[data-temple-mine-count]')).toHaveText('4')
  expect(asked()).toEqual(expect.arrayContaining(['pseudo.pseudo_temple_gem_room_3', 'pseudo.pseudo_temple_corruption_room_3']))
  expect(asked().some(id => id.includes('breach'))).toBe(true)
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveText('4')
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveAttribute('title', 'Ticked rooms are searched together: the search asks for a Chronicle with all 4.')
  await overlay.snap('chronicle my temple')
  // Again: those rooms cleared.
  before = searches.length
  await mine.click()
  await expect.poll(() => searches.length, SLOW).toBe(before + 1)
  await expect(mine).not.toBeChecked()
  expect(asked().some(id => id.startsWith('pseudo.pseudo_temple'))).toBe(false)
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveText('0')
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveAttribute('title', 'No room ticked: the search asks for any Chronicle at this area level.')

  // Single rooms still tick on their own: Breach, then Doryani's, each a search of exactly those.
  before = searches.length
  await tick('Breach Containment Chamber (Tier 2)').check()
  await expect.poll(() => searches.length, SLOW).toBe(before + 1)
  expect(asked().filter(id => id.startsWith('pseudo.pseudo_temple')).length).toBe(1)
  expect(asked().some(id => id.includes('breach'))).toBe(true)
  before = searches.length
  await tick("Doryani's Institute (Tier 3)").check()
  await expect.poll(() => searches.length, SLOW).toBe(before + 1)
  expect(asked()).toContain('pseudo.pseudo_temple_gem_room_3')
  expect(asked().filter(id => id.startsWith('pseudo.pseudo_temple')).length).toBe(2)
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveText('2')
  await expect(strip.locator('[data-temple-ticked-count]')).toHaveAttribute('title', 'Ticked rooms are searched together: the search asks for a Chronicle with all 2.')
  expect(await mine.evaluate(el => (el as HTMLInputElement).indeterminate)).toBe(true)
  await overlay.snap('chronicle rooms ticked')
  // Ticks in a row are one search: Apex on, Breach off, then the search for Doryani's + the Apex.
  before = searches.length
  await tick('Apex of Atzoatl').check()
  await tick('Breach Containment Chamber (Tier 2)').uncheck()
  await expect.poll(() => searches.length, SLOW).toBe(before + 1)
  await overlay.page.waitForTimeout(1200)
  expect(searches.length).toBe(before + 1)
  expect(asked().some(id => id.includes('breach'))).toBe(false)
  expect(asked().filter(id => id.startsWith('pseudo.pseudo_temple')).length).toBe(2)
  // The folded Breach is ticked on the strip only, never again in the stat rows.
  await expect(panel.getByText(/Breach Containment Chamber/)).toHaveCount(1)
  // The rooms strip isn't the map strip: a mod can still be added to a Chronicle's search.
  await expect(panel.getByRole('combobox', { name: 'Add a mod to search for' })).toBeVisible()
  expect(overlay.errors).toEqual([])
})

// Another Chronicle (area level 82, three listed rooms).
const CHRONICLE_2 = `Item Class: Misc Map Items
Rarity: Normal
Chronicle of Atzoatl
--------
Area Level: 82
--------
Item Level: 82
--------
Open Rooms:
Apex of Atzoatl
Doryani's Institute (Tier 3)
Breach Containment Chamber (Tier 2)
Hall of Offerings (Tier 2)
Banquet Hall
Obstructed Rooms:
Tombs
--------
Take this item to Alva Valai in Highgate to access the Temple of Atzoatl.`

test('Chronicle of Atzoatl: a pending strip search stays with its Chronicle', async ({ overlay }) => {
  const { searches } = await setup(overlay)
  await overlay.copyItem('items/chronicle-atzoatl.txt')
  const panel = overlay.widget('price-check')
  const strip = panel.locator('[data-woke-temple]')
  const mine = strip.locator('[data-temple-mine-tick]')
  await expect(strip.locator('[data-temple-room]')).toHaveCount(4, SLOW)
  await expect.poll(() => searches.length, SLOW).toBeGreaterThan(0)
  let before = searches.length
  await mine.click()
  await expect.poll(() => searches.length, SLOW).toBe(before + 1)
  await expect(mine).toBeChecked()
  // Off and on again, then the next Chronicle before that search is due: it never runs there.
  await mine.click()
  await mine.click()
  await expect(mine).toBeChecked()
  await overlay.copyItem(CHRONICLE_2)
  await expect(strip.locator('[data-temple-room]')).toHaveCount(3, SLOW)
  before = searches.length
  await overlay.page.waitForTimeout(1500)
  expect(searches.length).toBe(before)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: an Inscribed Ultimatum shows no deal', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('InscribedUltimatum'))
  const panel = overlay.widget('price-check')
  await expect(panel.getByText('Inscribed Ultimatum').first()).toBeVisible(SLOW)
  await expect(panel.locator('[data-woke-ultimatum]')).toHaveCount(0)
  await expect(panel.locator('[data-woke-temple]')).toHaveCount(0)
  await overlay.snap('poe2 inscribed ultimatum')
  expect(overlay.errors).toEqual([])
})
