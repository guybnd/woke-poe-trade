// The scans' own image code (main/src/vision/text-masks.ts) against OpenCV,
// which it replaced: the same pixels, to the last bit. The colour ranges and
// the text model were tuned on OpenCV's sums.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { createRequire } from 'module'
import { resizeGrey, textMasks } from '../../main/src/vision/text-masks'
import { hsvToU8 } from '../../main/src/vision/utils'
import { unpackOcr } from '../../main/build/unpack-ocr.mjs'

let seed = 1
const random = (below: number) => {
  seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff
  return (seed >> 8) % below
}

describe('image code against OpenCV', () => {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  let cv: any
  let dir: string
  beforeAll(async () => {
    // The app no longer ships OpenCV; its files are still in main/ocr-files.
    dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-opencv-'))
    unpackOcr(dir, { retired: true })
    const OPENCV = path.join(dir, 'opencv.js')
    // A CommonJS file in an ES module package: run it by hand.
    const module = { exports: {} }
    // eslint-disable-next-line @typescript-eslint/no-implied-eval
    new Function('module', 'exports', 'require', '__dirname', '__filename', fs.readFileSync(OPENCV, 'utf8'))(
      module, module.exports, createRequire(import.meta.url), path.dirname(OPENCV), OPENCV)
    cv = await module.exports
  })
  afterAll(() => { fs.rmSync(dir, { recursive: true, force: true }) })

  function inRange (hsv: unknown, min: number[], max: number[]): Uint8Array {
    const [lo, hi, out] = [cv.matFromArray(1, 3, cv.CV_8UC1, min), cv.matFromArray(1, 3, cv.CV_8UC1, max), new cv.Mat()]
    cv.inRange(hsv, lo, hi, out)
    const mask = Uint8Array.from(out.data as Uint8Array, v => v ? 1 : 0)
    for (const m of [lo, hi, out]) m.delete()
    return mask
  }

  it('finds the same blue, grey and red pixels in every colour there is', () => {
    // Every blue, green and red in steps of 3, plus their neighbours at random.
    const width = 86 * 86
    const height = 86
    const data = new Uint8Array(width * height * 4)
    for (let i = 0; i < width * height; i++) {
      data[i * 4] = Math.min(255, (i % 86) * 3 + random(3))
      data[i * 4 + 1] = Math.min(255, (Math.floor(i / 86) % 86) * 3 + random(3))
      data[i * 4 + 2] = Math.min(255, Math.floor(i / 86 / 86) * 3 + random(3))
      data[i * 4 + 3] = 255
    }
    const full = new cv.Mat(height, width, cv.CV_8UC4)
    full.data.set(data)
    const hsv = new cv.Mat()
    cv.cvtColor(full, hsv, cv.COLOR_BGR2HSV_FULL)
    const blue = inRange(hsv, hsvToU8(222, 25, 55), hsvToU8(258, 72, 100))
    const pale = inRange(hsv, hsvToU8(195, 14, 60), hsvToU8(220, 40, 100))
    const grey = inRange(hsv, hsvToU8(0, 0, 42), hsvToU8(360, 14, 100))
    const red = inRange(hsv, hsvToU8(0, 70, 45), hsvToU8(10, 100, 100))
    const value = Uint8Array.from({ length: width * height }, (_, i) => hsv.data[i * 3 + 2])
    full.delete()
    hsv.delete()

    const same = (a: Uint8Array, b: Uint8Array) => Buffer.compare(a, b) === 0
    const mine = textMasks({ width, height, data })
    const both = blue.map((v, i) => v | pale[i])
    expect(both.reduce((n, v) => n + v, 0)).toBeGreaterThan(1000)
    expect(red.reduce((n, v) => n + v, 0)).toBeGreaterThan(1000)
    expect(mine.blues).toBe(both.reduce((n, v) => n + v, 0))
    expect({ blue: same(mine.blue, both), grey: same(mine.grey, grey), red: same(mine.red, red), value: same(mine.value, value) })
      .toEqual({ blue: true, grey: true, red: true, value: true })
    expect(same(textMasks({ width, height, data }, 0, width, false).blue, blue), 'without the pale blue').toBe(true)
  })

  it('scales line images to the same bytes', () => {
    for (let i = 0; i < 300; i++) {
      const [w, h] = [1 + random(120), 1 + random(40)]
      // As cutLine does, 1 to 4 times, and a few smaller.
      const scale = i % 5 === 0 ? 0.3 + random(70) / 100 : 1 + random(3000) / 1000
      const [W, H] = [Math.max(1, Math.round(w * scale)), Math.max(1, Math.round(h * scale))]
      const data = Uint8Array.from({ length: w * h }, () => random(256))
      const src = cv.matFromArray(h, w, cv.CV_8UC1, data)
      const out = new cv.Mat()
      cv.resize(src, out, new cv.Size(W, H), 0, 0, cv.INTER_LINEAR)
      const same = Buffer.compare(out.data as Uint8Array, resizeGrey(data, w, h, W, H)) === 0
      src.delete()
      out.delete()
      expect(same, `${w}x${h} to ${W}x${H}`).toBe(true)
    }
  })
})
