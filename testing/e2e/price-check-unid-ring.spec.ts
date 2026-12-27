// A real case, in both games: an unidentified Original Sin linked in chat opened
// as Blackflame. With the real icons: hovered in a slot it is first and highlighted,
// in a chat link nothing is, and either way the player picks from the priced list.
import fs from 'fs'
import path from 'path'
import { PNG } from 'pngjs'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

type Game = 'poe1' | 'poe2'
const DIR = path.join(FIXTURES, 'unid-art')
const { icons, shots } = JSON.parse(fs.readFileSync(path.join(DIR, 'shots.json'), 'utf8')) as {
  icons: Record<Game, Array<{ name: string, file: string }>>
  shots: Array<{ file: string, mx: number, my: number }>
}
const art = (game: Game): Map<string, string> => new Map(fs.readFileSync(path.join(FIXTURES, `../../renderer/public/data/${game === 'poe2' ? 'poe2/' : ''}en/items.ndjson`), 'utf8')
  .split('\n').filter(l => l.includes('"base":"Amethyst Ring"')).map(l => JSON.parse(l))
  .map(d => [d.icon, path.join(DIR, icons[game].find(i => i.name === d.refName)!.file)]))

const TEXT = [
  'Item Class: Rings', 'Rarity: Unique', 'Amethyst Ring', '--------', 'Item Level: 85', '--------',
  '+12% to Chaos Resistance (implicit)', '--------', 'Unidentified'
].join('\n')

// Blackflame is the pricier here, so only the art puts Original Sin first.
const PRICES = [['Original Sin', 90], ['Blackflame', 180], ["Ming's Heart", 5]] as const
async function routeNinja (overlay: Overlay, game: Game) {
  if (game === 'poe1') {
    const dense = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'http/poe.ninja/poe1/api/economy/current/dense/overviews.json'), 'utf8'))
    dense.itemOverviews.find((o: { type: string }) => o.type === 'UniqueAccessory').lines
      .push(...PRICES.map(([name, chaos]) => ({ name, variant: 'Amethyst Ring', chaos, graph: [0, 0, 0, 0, 0, 0, 0] })))
    await overlay.page.route('**/dense/overviews*', route => route.fulfill({ json: dense }))
    return
  }
  // PoE 2's league list, or the price check has no prices.
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  const core = { items: [], rates: { exalted: 400, chaos: 50 }, primary: 'divine', secondary: 'chaos' }
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', route => route.fulfill({ json: { core, items: [], lines: [] } }))
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => route.fulfill({
    json: {
      core,
      lines: new URL(route.request().url()).searchParams.get('type') === 'UniqueAccessories'
        ? PRICES.map(([name, chaos]) => ({ name, baseType: 'Amethyst Ring', primaryValue: chaos / 50, listingCount: 40 }))
        : []
    }
  }))
}

for (const game of ['poe1', 'poe2'] as const) {
  for (const where of ['chat', 'slot'] as const) {
    test(`${game}: an unidentified Original Sin in a ${where === 'chat' ? 'chat link: nothing highlighted' : 'slot: first and highlighted'}, not picked`, async ({ overlay, fakeApp }) => {
      test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the price check, and guesses by art itself (crates/panel)')
      const files = art(game)
      expect(files.size).toBe(icons[game].length)
      fakeApp.site.reply = (url) => files.has(url) ? { status: 200, body: fs.readFileSync(files.get(url)!) } : null
      const saved = fakeApp.game.screen
      const savedCursor = fakeApp.game.cursor
      try {
        for (const [url, file] of files) await overlay.page.route(url, route => route.fulfill({ path: file, contentType: 'image/png' }))
        await routeNinja(overlay, game)
        await overlay.boot({ game })
        // The square around the mouse, on a black 1080p screen.
        const shot = shots.find(s => s.file === `${game}-${where}-1080.png`)!
        const px = PNG.sync.read(fs.readFileSync(path.join(DIR, shot.file)))
        const { width, height } = fakeApp.game.bounds
        const screen = new Uint8Array(width * height * 4)
        const at = { x: 300, y: 600 }
        for (let y = 0; y < px.height; y++) {
          for (let x = 0; x < px.width; x++) {
            const from = (y * px.width + x) * 4
            const to = ((at.y - shot.my + y) * width + at.x - shot.mx + x) * 4
            screen[to] = px.data[from + 2]; screen[to + 1] = px.data[from + 1]; screen[to + 2] = px.data[from]; screen[to + 3] = 255
          }
        }
        fakeApp.game.screen = screen
        fakeApp.game.cursor = at
        const panel = overlay.widget('price-check')
        const picker = panel.getByTestId('unid-picker')
        const tiles = picker.locator('button')
        // A slow test machine can answer after the tiles are up (marked in place, not first): check again then.
        await expect(async () => {
          await overlay.copyItem(TEXT)
          await expect(tiles).toHaveCount(files.size, { timeout: 5000 })
          if (where === 'slot') await expect(tiles.nth(0)).toContainText('best match', { timeout: 1000 })
        }).toPass({ timeout: 30_000 })
        if (where === 'slot') {
          await expect(tiles.nth(0)).toContainText('Original Sin')
          await expect(tiles.nth(0)).toContainText('best match')
          await expect(tiles.nth(1)).toContainText('Blackflame')
          await expect(panel.getByText('best match')).toHaveCount(1)
        } else {
          await expect(picker.getByTestId('unid-guess-note')).toHaveText('Not clear from the art: pick one.')
          await expect(panel.getByText('best match')).toHaveCount(0)
          await expect(tiles.nth(0)).toContainText('Blackflame')
          await expect(tiles.nth(1)).toContainText('Original Sin')
        }
        // Prices on the tiles, and nothing named until a click.
        await expect(tiles.nth(0)).toContainText(/\d(c| div| ex)/)
        await expect(panel.getByTestId('unid-guess')).toHaveCount(0)
        await overlay.snap(`${game} unid ring ${where}`)
        await tiles.filter({ hasText: 'Original Sin' }).click()
        await expect(panel.getByTestId('unid-guess')).toContainText('Original Sin')
      } finally {
        fakeApp.site.reply = null
        fakeApp.game.screen = saved
        fakeApp.game.cursor = savedCursor
      }
    })
  }
}
