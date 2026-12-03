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
  // Opening a link isn't a search in the app.
  expect(searches).toHaveLength(before)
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
