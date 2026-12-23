// Names stay whole where there's room for them: a unique's name beside its
// base in the price check, an item tooltip's name (its sockets were drawn over
// it), and the map check card's title and buttons. Both games.
import { readFileSync } from 'fs'
import type { Locator } from '@playwright/test'
import { test, expect, pressSearch, type Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }
const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

const cut = (el: Locator) => el.evaluate(e => e.scrollWidth - e.clientWidth)

// The name is drawn whole, and the base whole or not at all.
async function wholeName (overlay: Overlay, name: string) {
  const title = overlay.widget('price-check').locator('.filter-name-title')
  const label = title.locator('.filter-name-label')
  await expect(label).toHaveText(name, SLOW)
  expect(await cut(label)).toBeLessThanOrEqual(0)
  const base = title.locator('.filter-name-base')
  // With socket colour tiles on the line there is no base at all.
  const [box, own] = [await title.boundingBox(), await base.boundingBox()]
  const onLine = own != null && own.y < box!.y + box!.height
  if (onLine) expect(await cut(base)).toBeLessThanOrEqual(0)
  // Either way the hover says both.
  await expect(label).toHaveAttribute('title', new RegExp(`^${name}\\n.+`))
}

test('PoE 1: a unique\'s name isn\'t cut for its base', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-skin-of-the-lords.txt')
  await wholeName(overlay, 'Skin of the Lords')
  await overlay.copyItem('items/unique-three-step-assault.txt')
  await wholeName(overlay, 'Three-step Assault')
})

test('PoE 2: a unique\'s name isn\'t cut for its base', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueKeystone'))
  await wholeName(overlay, 'Mask of the Sanguimancer')
  await overlay.snap('readable headers poe2 name')
})

test('PoE 1: a tooltip\'s sockets sit under the item\'s name', async ({ overlay }) => {
  const item = { ...JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))[1], sockets: [{ group: 0, sColour: 'B' }, { group: 0, sColour: 'B' }, { group: 1, sColour: 'G' }] }
  await overlay.page.route('**/api/trade/search/**', route => route.fulfill({ headers: LIMITS, json: { id: 'q', total: 1, result: ['r0'] } }))
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({ headers: LIMITS, json: { result: [{ id: 'r0', item, listing: { indexed: new Date().toISOString(), fee: 1, price: { amount: 30, currency: 'chaos' }, account: { name: 's', lastCharacterName: 'c' } } }] } }))
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await pressSearch(panel)
  await panel.locator('.w-pc-table tbody tr[data-item-tip]').first().hover()
  const tip = overlay.page.getByRole('tooltip')
  await expect(tip).toContainText('Rage Guardian')
  const name = await tip.getByText('Rage Guardian').boundingBox()
  const label = tip.getByText(/^Sockets/).first()
  await expect(label).toBeVisible()
  expect((await label.boundingBox())!.y).toBeGreaterThan(name!.y + name!.height)
  await overlay.snap('readable headers sockets')
})

// The title is whole and the title bar's last button is inside the card.
async function wholeCard (overlay: Overlay, title: string, fact: string) {
  const card = overlay.widget('woke-map-check').locator('[data-w-panel]').first()
  const name = card.locator('[data-widget-drag]').getByText(title, { exact: true })
  await expect(name).toBeVisible(SLOW)
  expect(await name.evaluate(e => { const t = e.closest('.w-trunc') ?? e; return t.scrollWidth - t.clientWidth })).toBeLessThanOrEqual(0)
  await expect(card).toContainText(fact)
  const frame = (await card.boundingBox())!
  for (const b of await card.locator('[data-widget-drag] button').all()) {
    const box = await b.boundingBox()
    if (box) expect(box.x + box.width).toBeLessThanOrEqual(frame.x + frame.width)
  }
}

test('PoE 1: the map check card keeps its title and buttons', async ({ overlay }) => {
  await overlay.boot({ widgets: [{ wmType: 'woke-map-mods' }] })
  await overlay.copyItem('items/map-rare-t16-deadly.txt', 'Alt + M')
  const name = await overlay.widget('woke-map-check').locator('[data-widget-drag] .w-trunc').first().innerText(SLOW)
  await wholeCard(overlay, name, 'T16 · Rare')
  await overlay.snap('readable headers map check')
})

test('PoE 2: the waystone check card keeps its title and buttons', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-map-mods' }] })
  await overlay.copyItem(poe2Item('RareWaystoneT15Corrupted'), 'Alt + M')
  const name = await overlay.widget('woke-map-check').locator('[data-widget-drag] .w-trunc').first().innerText(SLOW)
  await wholeCard(overlay, name, 'Waystone (Tier 15)')
  await overlay.snap('readable headers waystone check')
})
