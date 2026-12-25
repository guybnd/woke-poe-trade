// A card of the icon row has the game's stone all over it, as other pop-ups do,
// and a magic item offered for has its base's picture, in both games.
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const at = '2026/12/24 10:00:00 500000000 cff94598'
for (const [game, item, art] of [['poe1', 'Seething Divine Life Flask of Staunching', 'lifeflask'], ['poe2', 'Honed Engraved Knife of Shocking', 'Dagger06']] as const) {
  test(`${game}: the Trades card has the stone and the magic item's picture`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    // A dot of a picture: the item's own is on a site the tests don't reach.
    await overlay.page.route('https://web.poecdn.com/**', route => route.fulfill({ contentType: 'image/svg+xml', body: '<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>' }))
    await overlay.boot({ game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-trade', dockIcon: true, ping: false }] })
    await overlay.log([`${at} [INFO Client 21088] @From Kaltenhalt: Hi, I would like to buy your ${item} listed for 3 divine in Standard (stash tab "Sale"; position: left 1, top 1)`])
    await overlay.hoverDockIcon('trade')
    const card = overlay.dockIcon('trade').locator('[data-w-popup]')
    await expect(card).toBeVisible()
    await expect(card.locator(`img[src*="${art}"]`)).toBeVisible()
    const ground = await card.evaluate(el => { const c = getComputedStyle(el); return [c.backgroundImage, c.backgroundSize, c.backgroundRepeat] })
    expect(ground).toEqual([expect.stringContaining(game === 'poe1' ? 'poe-ui/stone.png' : 'poe2-ui/stone.png'), 'auto', 'repeat'])
  })
}
