import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
import { PNG } from 'pngjs'

// The slot art behind every icon (icon row, toolbar, item cards: --art-slot) is
// drawn stretched over the icon's box, so its frame must reach all four edges.
// PoE 2's slot once had a 5 px see-through margin on the right and bottom: every
// PoE 2 icon sat low and right of its frame, and a readout strip's edges missed it.
const IMAGES = path.join(__dirname, '../../renderer/public/images')

function edgeAlpha (png: PNG) {
  const a = (x: number, y: number) => png.data[(y * png.width + x) * 4 + 3]
  const mid = Math.floor(png.width / 2)
  const last = png.width - 1
  return { top: a(mid, 0), left: a(0, mid), bottom: a(mid, last), right: a(last, mid) }
}

describe('slot art fills its box', () => {
  for (const game of ['poe-ui', 'poe2-ui']) {
    it(`${game}: square, with the frame at every edge`, () => {
      const png = PNG.sync.read(fs.readFileSync(path.join(IMAGES, game, 'slot.png')))
      expect(png.width).toBe(png.height)
      const e = edgeAlpha(png)
      for (const [side, alpha] of Object.entries(e)) expect(alpha, side).toBeGreaterThan(100)
    })
  }
})
