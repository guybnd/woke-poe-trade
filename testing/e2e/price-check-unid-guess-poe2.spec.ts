// PoE 2's unidentified uniques: the price check lists what one can be, the one
// its art shows first (a two-cell belt too, main/src/woke/unid-art.ts), leaves out uniques that can't
// drop (a Linen Wraps is Killjoy), and Ctrl+Space's "unid <base>" lists them.
import fs from 'fs'
import path from 'path'
import { PNG } from 'pngjs'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const unidText = (cls: string, base: string) => [
  `Item Class: ${cls}`,
  'Rarity: Unique',
  base,
  '--------',
  'Item Level: 80',
  '--------',
  'Unidentified'
].join('\n')

const ITEMS = fs.readFileSync(path.join(FIXTURES, '../../renderer/public/data/poe2/en/items.ndjson'), 'utf8').split('\n')
const onBase = (base: string): Array<{ name: string, icon: string }> => ITEMS
  .filter(l => l.includes(`"base":"${base}"`) && l.includes('"UNIQUE"'))
  .map(l => JSON.parse(l)).map(d => ({ name: d.name, icon: d.icon }))

const BELT = 'Heavy Belt'
const BELTS = onBase(BELT)
const CELLS = { w: 2, h: 1 }

// Stand-in art: coloured blobs over the item's cells, different for every icon.
const PX = 47
function art (seed: number): Uint8Array {
  const W = PX * CELLS.w; const H = PX * CELLS.h
  let s = seed * 7919 + 13
  const rnd = () => { s = (s * 16807) % 2147483647; return s / 2147483647 }
  const blobs = Array.from({ length: 8 }, () => ({ x: 8 + rnd() * (W - 16), y: 8 + rnd() * (H - 16), r: 5 + rnd() * 9, c: [rnd() * 255, rnd() * 255, rnd() * 255] }))
  const px = new Uint8Array(W * H * 4)
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const b = blobs.find(b => Math.hypot(x - b.x, y - b.y) < b.r)
      if (!b) continue
      const o = (y * W + x) * 4
      px[o] = b.c[0]; px[o + 1] = b.c[1]; px[o + 2] = b.c[2]; px[o + 3] = 255
    }
  }
  return px
}
const ART = new Map(BELTS.map((c, i) => [c.icon, art(i + 1)]))
function iconPng (url: string): Uint8Array | null {
  const px = ART.get(url)
  if (!px) return null
  const png = new PNG({ width: PX * CELLS.w, height: PX * CELLS.h })
  png.data = Buffer.from(px)
  return PNG.sync.write(png)
}

// The game's screen: dark slots, this belt's art over two cells, the mouse on its right cell.
function screenWith (game: { bounds: { width: number, height: number }, screen: Uint8Array }, name: string | null, at: { x: number, y: number }) {
  const { width, height } = game.bounds
  const cell = height * 0.0488
  const screen = new Uint8Array(width * height * 4)
  const ox = Math.round(at.x - cell * 1.4)
  const oy = Math.round(at.y - cell * 0.5)
  const W = PX * CELLS.w; const H = PX * CELLS.h
  const px = name ? ART.get(BELTS.find(c => c.name === name)!.icon)! : null
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      let col = [20, 22, 30]
      const u = (x - ox) / (cell * CELLS.w); const v = (y - oy) / (cell * CELLS.h)
      if (px && u >= 0 && u < 1 && v >= 0 && v < 1) {
        col = [38, 44, 70]
        const io = (Math.floor(v * H) * W + Math.floor(u * W)) * 4
        const al = px[io + 3] / 255
        col = col.map((k, i) => k * (1 - al) + px[io + i] * al)
      }
      const o = (y * width + x) * 4
      screen[o] = col[2]; screen[o + 1] = col[1]; screen[o + 2] = col[0]; screen[o + 3] = 255
    }
  }
  game.screen = screen
}

async function openUnidSearch (overlay: Overlay, query: string) {
  await overlay.pressHotkey('Ctrl + Space')
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toBeVisible()
  await expect(async () => {
    await box.fill(query)
    await expect(palette.getByText(/unid/i).first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  return palette
}

test('a two-cell belt: the one its art shows is first, highlighted, and not picked', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the price check, and guesses by art itself (crates/panel)')
  expect(BELTS.map(b => b.name).sort()).toEqual(['Headhunter', 'Waistgate', "Zerphi's Genesis"])
  fakeApp.site.reply = (url) => {
    const png = iconPng(url)
    return png ? { status: 200, body: png } : null
  }
  const saved = fakeApp.game.screen
  const savedCursor = fakeApp.game.cursor
  try {
    await overlay.boot({ game: 'poe2' })
    fakeApp.game.cursor = { x: 400, y: 600 }
    screenWith(fakeApp.game, 'Waistgate', { x: 400, y: 600 })
    const panel = overlay.widget('price-check')
    const strip = panel.getByTestId('unid-guess')
    const tiles = panel.getByTestId('unid-picker').locator('button')
    // A slow test machine can answer after the tiles are up (marked in place, not first): check again then.
    await expect(async () => {
      await overlay.copyItem(unidText('Belts', BELT))
      await expect(tiles).toHaveCount(3, { timeout: 5000 })
      await expect(tiles.nth(0)).toContainText('best match', { timeout: 1000 })
    }).toPass({ timeout: 30_000 })
    await expect(tiles.nth(0)).toContainText('Waistgate')
    await expect(tiles.nth(0)).toContainText('best match')
    await expect(panel.getByText('best match')).toHaveCount(1)
    await expect(strip).toHaveCount(0)
    await overlay.snap('poe2 unid belt best match')
    await tiles.nth(0).click()
    await expect(strip).toContainText('Waistgate')
    await expect(strip.getByTestId('unid-guess-why')).toHaveAttribute('title', `Your pick of 3 ${BELT} uniques`)
  } finally {
    fakeApp.game.screen = saved
    fakeApp.game.cursor = savedCursor
  }
})

test('art that shows no belt clearly: the list, no best match', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app draws the price check, and guesses by art itself (crates/panel)')
  fakeApp.site.reply = (url) => {
    const png = iconPng(url)
    return png ? { status: 200, body: png } : null
  }
  const saved = fakeApp.game.screen
  const savedCursor = fakeApp.game.cursor
  try {
    await overlay.boot({ game: 'poe2' })
    fakeApp.game.cursor = { x: 400, y: 600 }
    screenWith(fakeApp.game, null, { x: 400, y: 600 })
    await overlay.copyItem(unidText('Belts', BELT))
    const panel = overlay.widget('price-check')
    const picker = panel.getByTestId('unid-picker')
    await expect(picker.getByTestId('unid-guess-note')).toHaveText('Not clear from the art: pick one.', { timeout: 15_000 })
    await expect(picker.locator('button')).toHaveCount(3)
    await expect(picker).not.toContainText('best match')
    await expect(panel.getByTestId('unid-guess')).toHaveCount(0)
    await overlay.snap('poe2 unid belt no match')
  } finally {
    fakeApp.game.screen = saved
    fakeApp.game.cursor = savedCursor
  }
})

test('a Linen Wraps is Killjoy: the other unique on it is gone from the game', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(unidText('Gloves', 'Linen Wraps'))
  const panel = overlay.widget('price-check')
  const strip = panel.getByTestId('unid-guess')
  await expect(strip).toContainText('Killjoy', { timeout: 15_000 })
  await expect(strip.getByTestId('unid-guess-why')).toHaveAttribute('title', 'The only Linen Wraps unique that can drop')
  // Change still lists the ruled-out one, last.
  await panel.getByTestId('unid-guess-change').click()
  const list = panel.getByTestId('unid-guess-list')
  await expect(list.locator('button').last()).toContainText('Blessed Bonds')
})

test('"unid <base>" lists what an unidentified one can be', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  const palette = await openUnidSearch(overlay, 'unid gold ring')
  await palette.getByText('Unidentified Gold Ring').first().click()
  for (const name of ['Andvarius', 'Perandus Seal', "Ventor's Gamble"]) await expect(palette).toContainText(name)
  await overlay.snap('poe2 unid search base')
})
