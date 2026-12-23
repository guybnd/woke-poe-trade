// Nightmare (T17) maps: a Nightmare Map's price check lists all five maps it
// can go into with their boss fragment value, best first, and Boss runs has a
// Nightmare tab with the same numbers. Chances are estimates (no published
// rates), marked ~. Nothing searches trade.
// The item copy is built from the 3.30 map copy format (map-rare-t16-330.txt),
// not a real Nightmare Map copy.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'
import type { Overlay } from './harness'

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FLAT = [0, 0, 0, 0, 0, 0, 0]
// poe.ninja Covens, 2026-11-20.
const FRAGMENTS = JSON.stringify({
  type: 'Fragment',
  lines: [
    ['Reality Fragment', 143], ['Awakening Fragment', 20], ['Decaying Fragment', 79], ['Blazing Fragment', 19],
    ['Devouring Fragment', 177], ['Cosmic Fragment', 131], ['Synthesising Fragment', 13], ['Lonely Fragment', 12],
    ['Traumatic Fragment', 8], ['Reverent Fragment', 126]
  ].map(([name, chaos]) => ({ name, chaos, graph: FLAT }))
})
const UNIQUES = [
  JSON.stringify({ type: 'UniqueWeapon', lines: [{ name: 'The Dark Seer', variant: 'Shadow Sceptre', chaos: 646, graph: FLAT }] }),
  JSON.stringify({ type: 'UniqueArmour', lines: [{ name: 'Wraithlord', variant: 'Bone Circlet', chaos: 6, graph: FLAT }, { name: "Malachai's Mark", variant: 'Murder Mitts', chaos: 30, graph: FLAT }, { name: 'Manastorm', variant: 'Lacewood Spirit Shield', chaos: 30, graph: FLAT }] }),
  JSON.stringify({ type: 'UniqueAccessory', lines: [{ name: 'Yoke of Suffering', variant: 'Onyx Amulet', chaos: 35, graph: FLAT }] })
].join(',')
const MAPS = JSON.stringify({ type: 'Map', lines: [{ name: 'Nightmare Map', variant: 'T0, Gen-24', chaos: 65, graph: FLAT }] })
const SLOW = { timeout: 20_000 }

async function setup (overlay: Overlay, show: boolean, mapMods = false) {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${FRAGMENTS},${MAPS},${UNIQUES},{"type":"`)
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
  await overlay.boot({
    overlayActive: show,
    widgets: mapMods ? [{ wmType: 'woke-boss-runs' }, { wmType: 'woke-map-mods' }] : [{ wmType: 'woke-boss-runs' }],
    patch: c => {
      const w = c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-boss-runs')
      w.wmFlags = ['invisible-on-blur']
      if (show) w.wmWants = 'show'
      w.anchor = { pos: 'cc', x: 50, y: 50 }
      w.selected = 'nightmare-ziggurat'
      w.tier = 'nightmare'
      w.sort = 'hour'
      w.runSeconds = {}
      w.rates = {}
      w.extraDrops = {}
      w.kills = {}
      w.ownEntry = false
    }
  })
  return searches
}

test('Nightmare Map price check: five maps ranked by fragment value', async ({ overlay }) => {
  const searches = await setup(overlay, false)
  await overlay.copyItem('items/map-nightmare-330.txt')
  const strip = overlay.widget('price-check').locator('[data-woke-nightmare]')
  const maps = strip.locator('[data-nightmare-map]')
  // Bars first, best first; the grid is one click further.
  await expect(strip.locator('[data-nightmare-bars]')).toContainText('Zigg', SLOW)
  // Best first once every price is in: before that the bars still change places,
  // and the mouse ended on another map's vault.
  await expect(strip.locator('[data-nightmare-vault]').first()).toHaveText("Scholar's", SLOW)
  // A vault tag's hover card ends at its last reward; how "typical" is worked out
  // is in the (i) beside it, and the card stays while the mouse moves onto it.
  await strip.locator('[data-nightmare-vault]').first().hover()
  const vaultCard = overlay.page.locator('[data-vault-hover]')
  await expect(vaultCard).toContainText("Scholar's Vault")
  await expect(vaultCard.locator('[data-vault-typical-info]')).toBeVisible()
  await expect(vaultCard).not.toContainText('best of four offers')
  await vaultCard.locator('[data-vault-typical-info]').hover()
  await expect(vaultCard).toBeVisible()
  await strip.locator('[data-nightmare-grid]').hover()
  await expect(vaultCard).toHaveCount(0)
  await strip.locator('[data-nightmare-grid]').click()
  await expect(maps).toHaveCount(5, SLOW)
  // The grid takes the bars' place.
  await expect(strip.locator('[data-nightmare-bars]')).toHaveCount(0)
  // Ziggurat (Devouring) pays most, Fortress least, at these prices.
  await expect(maps.first()).toHaveText('Zigg')
  await expect(maps.last()).toHaveText('Fortress')
  // Devouring: ~80% under Ziggurat, which favours it; ~5% elsewhere.
  const devouring = strip.locator('[data-nightmare-frag="Devouring Fragment"] td')
  await expect(devouring.nth(1)).toHaveText('~80%')
  await expect(devouring.nth(2)).toHaveText('~5%')
  // Sanctuary favours three: ~53% each.
  const sanct = await maps.allTextContents()
  const col = sanct.indexOf('Sanct') + 1
  await expect(strip.locator('[data-nightmare-frag="Reverent Fragment"] td').nth(col)).toHaveText('~53%')
  // Each boss's own unique, priced, in its map's column.
  const unique = strip.locator('[data-nightmare-unique] td').nth(col)
  await expect(unique).toHaveAttribute('title', 'The Dark Seer')
  await expect(unique).toContainText('~5%')
  await expect(strip).toContainText('~ is an estimate')
  await overlay.snap('nightmare map price check')
  // Vaults tab: a button per vault, the best map's vault (Ziggurat: Scholar's) shown first.
  const tabs = strip.locator('[data-nightmare-tabs]')
  await tabs.getByRole('button', { name: 'Vaults' }).click()
  const vaults = strip.locator('[data-nightmare-vaults]')
  await expect(vaults.locator('[data-nightmare-vault-pick]')).toHaveCount(4, SLOW)
  await expect(vaults.locator('[data-nightmare-vault-block]')).toContainText("Scholar's Vault")
  await expect(vaults.locator('[data-vault-reward="Reflecting Mist"]')).toBeVisible()
  await overlay.snap('nightmare map vaults tab')
  await vaults.locator('[data-nightmare-vault-pick="MapWorldsMemoryVault2"]').click()
  await expect(vaults.locator('[data-nightmare-vault-block]')).toContainText("Zealot's Vault")
  await expect(vaults.locator('[data-vault-reward="Greater Multistrike Support"]')).toContainText('rare')
  // Worth running covers the vaults, so the side window lists no Arkhon's Vault drops.
  await expect(overlay.page.getByText("Drops from Arkhon's Vault")).toHaveCount(0)
  await tabs.getByRole('button', { name: 'Fragments' }).click()
  await expect(maps).toHaveCount(5)
  // Folds to one line with the best map, and opens again.
  await strip.locator('[data-nightmare-fold]').click()
  await expect(maps).toHaveCount(0)
  await expect(strip.locator('[data-nightmare-fold]')).toContainText('as Ziggurat +')
  await overlay.snap('nightmare map folded')
  await strip.locator('[data-nightmare-fold]').click()
  await expect(maps).toHaveCount(5)
  expect(searches).toEqual([])
  expect(overlay.errors).toEqual([])
})

test('Nightmare Map with Map mods: the map section, then Worth running', async ({ overlay }) => {
  const searches = await setup(overlay, false, true)
  await overlay.copyItem('items/map-nightmare-330.txt')
  const panel = overlay.widget('price-check')
  const strip = panel.locator('[data-map-strip]')
  await expect(strip.locator('[data-woke-nightmare] [data-nightmare-bars]')).toContainText('Zigg', SLOW)
  const order = await strip.evaluate(el => [...el.querySelectorAll('[data-map-run], [data-woke-nightmare], [data-map-trade]')].map(n =>
    n.hasAttribute('data-map-run') ? 'run' : n.hasAttribute('data-woke-nightmare') ? 'worth' : 'trade'))
  // Guy's pick A (2026-11-20): verdict and trade search are one section.
  expect(order).toEqual(['run', 'worth'])
  // Only one Nightmare grid on the page.
  await expect(panel.locator('[data-woke-nightmare]')).toHaveCount(1)
  // One section open at a time: opening the map's mods folds Worth running, and back.
  await strip.locator('[data-map-trade] > button').first().click()
  await expect(strip.locator('[data-nightmare-bars]')).toHaveCount(0)
  await expect(strip.locator('[data-map-trade] > button').first()).toHaveAttribute('aria-expanded', 'true')
  await strip.locator('[data-nightmare-fold]').click()
  await expect(strip.locator('[data-nightmare-bars]')).toBeVisible()
  await expect(strip.locator('[data-map-trade] > button').first()).toHaveAttribute('aria-expanded', 'false')
  await overlay.snap('nightmare map one section')
  // Folded, the mods' place says so and opens them.
  await expect(strip.locator('[data-map-unfold]')).toContainText('Show the map mods')
  // Folding Worth running opens Trade search again (Guy, 2026-11-28).
  await strip.locator('[data-nightmare-fold]').click()
  await expect(strip.locator('[data-map-trade] > button').first()).toHaveAttribute('aria-expanded', 'true')
  await expect(strip.locator('[data-map-unfold]')).toHaveCount(0)
  expect(searches).toEqual([])
  expect(overlay.errors).toEqual([])
})

test('Boss runs: Nightmare tab with estimated fragment chances', async ({ overlay }) => {
  const searches = await setup(overlay, true)
  const panel = overlay.widget('woke-boss-runs')
  await expect(panel.getByText('Ziggurat Map').first()).toBeVisible(SLOW)
  await expect(panel).toContainText('Frags / kill')
  await expect(panel.locator('.w-row').filter({ hasText: 'Devouring Fragment' }).first()).toContainText('~80.0%', SLOW)
  await expect(panel.locator('[data-note="estimate"]')).toHaveAttribute('title', /is an estimated chance/)
  // Fragments a kill is a settable hero cell (pick b4).
  await expect(panel.locator('[data-frags-cell]')).toBeVisible()
  await overlay.snap('boss runs nightmare tab')
  expect(searches).toEqual([])
  expect(overlay.errors).toEqual([])
})
