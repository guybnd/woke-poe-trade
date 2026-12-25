// How much memory the text reader takes when it loads, which opening Essence
// scan or Expedition Solver does on its own. Its file asks for 256 MB, and
// Windows counts all of it as the app's (main/src/vision/wasm-memory.ts).
// Reads the files the installer packs, so it needs no download.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { PNG } from 'pngjs'
import { unpackOcr } from '../../main/build/unpack-ocr.mjs'
import * as Bindings from '../../main/src/vision/wasm-bindings'
import { ocrLine, scanAllTooltips } from '../../main/src/woke/map-scan-vision'
import { withStartMemory } from '../../main/src/vision/wasm-memory'

const SCREEN = path.resolve(__dirname, '../fixtures/screens/essence-real-17.png')
const MB = 1024 * 1024
const MODEL = path.resolve(__dirname, '../../renderer/public/data/ocr/poe.traineddata')

// Every essence label on a real screenshot, read as the tool's own key does.
// Not through read-line.ts's memory of lines: each is read again.
function labels (): string[] {
  const { width, height, data } = PNG.sync.read(fs.readFileSync(SCREEN))
  const bgra = new Uint8Array(data.length)
  for (let i = 0; i < data.length; i += 4) bgra.set([data[i + 2], data[i + 1], data[i], 255], i)
  return scanAllTooltips({ width, height, data: bgra }, ocrLine).labels.flatMap(l => l.lines)
}

describe('the text reader\'s memory', () => {
  let dir = ''
  let memory: WebAssembly.Memory
  const held = () => memory.buffer.byteLength / MB

  beforeAll(async () => {
    dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-reader-'))
    unpackOcr(dir)
    const real = WebAssembly.instantiate.bind(WebAssembly) as (wasm: BufferSource, imports?: WebAssembly.Imports) => Promise<WebAssembly.WebAssemblyInstantiatedSource>
    const load = vi.spyOn(WebAssembly, 'instantiate').mockImplementation((async (wasm: BufferSource, imports?: WebAssembly.Imports) => {
      const made = await real(wasm, imports)
      memory = Object.values(made.instance.exports).find(e => e instanceof WebAssembly.Memory) as WebAssembly.Memory
      return made
    }) as typeof WebAssembly.instantiate)
    await Bindings.init(dir, true)
    load.mockRestore()
  })
  afterAll(() => { fs.rmSync(dir, { recursive: true, force: true }) })

  it('is small once loaded, with the model for the game\'s font', () => {
    Bindings.loadModelData(new Uint8Array(fs.readFileSync(MODEL)), 'poe')
    expect(held()).toBeLessThanOrEqual(32)
  })

  it('grows for a picture that needs more, and reads the same after', () => {
    const before = labels()
    expect(before.join(' ')).toMatch(/Essence of Anger.*Essence of Doubt/i)
    expect(held()).toBeLessThanOrEqual(32)
    const [w, h] = [12_000, 5_000] // 60 MB, at a byte a pixel
    Bindings.ocrSetImage(new Uint8Array(w * h).fill(255), w, h, 1)
    expect(held()).toBeGreaterThan(60)
    expect(labels()).toEqual(before)
  })
})

describe('withStartMemory', () => {
  // A module with one memory, exported as "m": `limits` as in the file format.
  const wasm = (...limits: number[]) => Uint8Array.from([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
    5, limits.length + 1, 1, ...limits,
    7, 5, 1, 1, 0x6d, 2, 0
  ])
  const start = async (file: Uint8Array) => {
    const { instance } = await WebAssembly.instantiate(file)
    return (instance.exports.m as WebAssembly.Memory).buffer.byteLength / MB
  }

  it('starts with what is asked for and leaves the file handed in alone', async () => {
    const file = Buffer.from(wasm(1, 0x80, 0x20, 0x80, 0x80, 2)) // 256 MB, at most 2 GB
    expect(await start(file)).toBe(256)
    expect(await start(withStartMemory(file, 32 * MB))).toBe(32)
    expect(await start(withStartMemory(file, 1 * MB))).toBe(1) // fewer digits than the old number
    expect(await start(file)).toBe(256)
  })

  it('leaves a file as it is that starts smaller, can\'t grow, or isn\'t one', () => {
    for (const file of [
      wasm(1, 0x80, 2, 0x80, 0x20), // 16 MB already
      wasm(1, 0x80, 0x20, 0x80, 0x20), // 256 MB, and never more
      Uint8Array.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]),
      Uint8Array.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 5]),
      new Uint8Array(0)
    ]) expect(withStartMemory(file, 32 * MB)).toBe(file)
  })
})
