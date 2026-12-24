// The native app draws an open icon's card from what the page sends, and says
// what was typed and pressed in it.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import type { FakeApp } from '../fake-host/app'

const DECKS = 'stacked-decks'
let tick = 6725546
const card = (name: string) => `${tick++} 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{${name}}`
const native = (page: Page) => page.addInitScript(() => { Object.assign((window as unknown as { chrome: object }).chrome ??= {}, { webview: {} }) })

interface Part { k: string, t?: string, u?: number, n?: number, v?: string, tip?: string, r: number[] }
const partsOf = (fakeApp: FakeApp): Part[] => {
  const said = fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').at(-1) as { payload: { icons?: Array<{ id: string, card?: { parts: Part[] } }> } } | undefined
  return said?.payload.icons?.find(i => i.id === DECKS)?.card?.parts ?? []
}
const tell = (fakeApp: FakeApp, payload: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: DECKS, ...payload } } as never) }

test('a price typed in a card: Escape leaves it alone, Enter keeps it', async ({ overlay, fakeApp, page }) => {
  await native(page)
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  await overlay.page.route('**/poe.ninja/poe1/api/economy/current/dense/overviews*', route => route.fulfill({ json: dense }))
  await overlay.boot({
    patch: (config: { widgets: Array<{ wmType: string }> }) => {
      Object.assign(config.widgets.find(w => w.wmType === 'woke-stacked-decks')!, { session: null, seenUntil: 0, hitPopup: false, hitSound: false })
    }
  })
  await overlay.log([card('Rain of Chaos'), card('The Doctor')])
  await expect.poll(() => { tell(fakeApp, { do: 'open', on: true }); return partsOf(fakeApp).some(p => p.t === 'The Doctor') }).toBe(true)
  const price = page.locator('[data-native-card] [data-deck-price]').first()
  const before = await price.textContent()
  const field = () => partsOf(fakeApp).find(p => p.k === 'field')
  const type = async (key: string) => {
    const hit = partsOf(fakeApp).find(p => p.k === 'hit' && /^(Set|Change) your price|Your price/i.test(p.tip ?? '')) ?? partsOf(fakeApp).filter(p => p.k === 'hit' && p.r[0] > 200)[0]
    tell(fakeApp, { do: 'click', arg: String(hit.n) })
    await expect.poll(() => field() != null).toBe(true)
    const box = String(field()!.u)
    for (const v of ['7', '77', '777']) tell(fakeApp, { do: 'type', arg: box, key: v })
    tell(fakeApp, { do: 'press', arg: box, key })
    tell(fakeApp, { do: 'blur', arg: box, key: '' })
    await expect.poll(() => field() == null).toBe(true)
  }
  await type('Escape')
  await page.waitForTimeout(300)
  expect(await price.textContent()).toBe(before)
  await type('Enter')
  await expect(price).not.toHaveText(before!)
})
