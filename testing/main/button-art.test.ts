import fs from 'fs'
import path from 'path'
import { describe, it, expect } from 'vitest'
import { PNG } from 'pngjs'

// The menu-button art (--art-button and its hover and pressed states) frames every
// framed button: .w-btn, .w-plates and the Setup chips. A border-image draws each
// end from the outer --w-btn-slice columns, so a see-through column anywhere in
// the art shows as a gap in every button. PoE 2's art once had a clear 5 px stripe
// inside its left end, and every PoE 2 button's left cap looked cut off.
const IMAGES = path.join(__dirname, '../../renderer/public/images')
const ART_SETS = fs.readFileSync(path.join(__dirname, '../../renderer/src/web/woke/ui/art-sets.css'), 'utf8')

function clearColumns (png: PNG): number[] {
  const out: number[] = []
  for (let x = 0; x < png.width; x++) {
    let max = 0
    for (let y = 0; y < png.height; y++) max = Math.max(max, png.data[(y * png.width + x) * 4 + 3])
    if (max < 128) out.push(x)
  }
  return out
}

describe('button art has no gaps', () => {
  for (const [game, folder] of [['poe1', 'poe-ui'], ['poe2', 'poe2-ui']]) {
    const slice = Number(new RegExp(`data-woke-art="${game}"[^}]*--w-btn-slice:\\s*(\\d+)`).exec(ART_SETS)?.[1])
    for (const file of ['button.png', 'button-hover.png', 'button-pressed.png']) {
      it(`${game} ${file}: every column drawn, both ends fit the slice`, () => {
        const png = PNG.sync.read(fs.readFileSync(path.join(IMAGES, folder, file)))
        expect(clearColumns(png), 'see-through columns').toEqual([])
        expect(slice, '--w-btn-slice').toBeGreaterThan(0)
        expect(slice * 2, 'both ends fit in the art').toBeLessThan(png.width)
      })
    }
  }
})
