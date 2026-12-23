// main/src/vision: loading opencv and tesseract, handing them pictures, and the
// worker they run in. The two libraries are small stand-ins here (the real ones
// are read by testing/vision). The worker is a real thread, built as the app
// builds it, so any way of talking to it passes that behaves the same.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import esbuild from 'esbuild'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { createRequire } from 'module'
import { hsvToU8, timeIt } from '../../../main/src/vision/utils'
import * as Bindings from '../../../main/src/vision/wasm-bindings'
import { on, pin } from './pin'

const MAIN = path.resolve(__dirname, '../../../main')
let dir: string

const TESS = `
const log = globalThis.__tess = []
module.exports = async () => ({
  OEM_DEFAULT: 3,
  HEAPU8: { set (d, at) { log.push(['heap', [...d], at]) } },
  _malloc (n) { log.push(['malloc', n]); return 64 },
  _free (p) { log.push(['free', p]) },
  FS: { writeFile (n, d) { log.push(['write', n, String(Buffer.from(d))]) }, unlink (n) { log.push(['unlink', n]) } },
  TessBaseAPI: class {
    Init (p, lang, mode) { log.push(['init', p, lang, mode]); return /^bad/.test(lang) || globalThis.__failInit ? 1 : 0 }
    SetImage (...a) { log.push(['image', ...a]) }
  }
})`
const CV = `
module.exports = Promise.resolve({ CV_8UC4: 24, Mat: class { constructor (r, c, t) { this.made = [r, c, t]; this.data = new Uint8Array(r * c * 4) } } })`

beforeAll(() => {
  // The long name: Windows' short one (GUY-DE~1) can't be imported from here.
  dir = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), 'woke-own-vision-')))
  fs.writeFileSync(path.join(dir, 'tesseract-core-simd.js'), TESS)
  fs.writeFileSync(path.join(dir, 'opencv.js'), CV)
  fs.writeFileSync(path.join(dir, 'eng.traineddata'), 'english')
  fs.writeFileSync(path.join(dir, 'rus.traineddata'), 'russian')
})
afterAll(() => { fs.rmSync(dir, { recursive: true, force: true }) })

describe('the libraries', () => {
  const taken = () => (globalThis as unknown as { __tess: unknown[] }).__tess.splice(0)

  it('colours go from degrees and percent to bytes', () => {
    pin('vision-colours', [[0, 0, 0], [360, 100, 100], [222, 25, 55], [258, 72, 100], [195, 14, 60], [220, 40, 100], [0, 70, 45], [10, 100, 100], [360, 14, 100], [1, 1, 1]].map(([h, s, v]) => [h, s, v, hsvToU8(h, s, v)]))
    const start = performance.now()
    const took = timeIt(() => { while (performance.now() - start < 5); })
    expect(took).toBeGreaterThan(3)
  })

  it('load from the OCR folder, on Windows only unless told otherwise', async () => {
    await expect(on('linux', () => Bindings.init(dir))).rejects.toThrow('Unsupported platform')
    await on('linux', () => Bindings.init(dir, true))
    await on('win32', () => Bindings.init(dir))
    taken()
    const all: Record<string, unknown> = {}
    await Bindings.changeLanguage('en', dir)
    all.english = taken()
    await expect(Bindings.changeLanguage('ko', dir)).rejects.toThrow('Unsupported language')
    all.korean = taken()
    await expect(Bindings.changeLanguage('en', path.join(dir, 'none'))).rejects.toThrow('ENOENT')
    Object.assign(globalThis, { __failInit: true })
    await expect(Bindings.changeLanguage('en', dir)).rejects.toThrow('Could not initialize tesseract.')
    all['english, refused'] = taken()
    Object.assign(globalThis, { __failInit: false })
    Bindings.loadModelData(Buffer.from('ours'), 'poe')
    all.model = taken()
    expect(() => { Bindings.loadModelData(Buffer.from('ours'), 'bad') }).toThrow('Could not load OCR model bad.')
    all['model, refused'] = taken()
    Bindings.ocrSetImage(new Uint8Array([1, 2, 3, 4, 5, 6]), 3, 2, 1)
    all.image = taken()
    const mat = Bindings.cvMatFromImage({ width: 2, height: 1, data: new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8]) })
    all.mat = [mat.made, [...mat.data]]
    pin('vision-libraries', all)
  })
})

describe('the worker', () => {
  // The scans and the libraries, replaced by ones that write down what they get.
  const STUBS: Record<string, string> = {
    'wasm-bindings': `
      const log = []
      const wait = (ms) => new Promise(r => setTimeout(r, ms))
      export const steps = log
      export async function init (dir) { log.push('init start'); await wait(60); log.push('init end'); if (dir.includes('broken')) throw new Error('no files') }
      export async function changeLanguage (l) { log.push('language ' + l + ' start'); await wait(40); log.push('language ' + l + ' end'); if (l === 'xx') throw new Error('Unsupported language') }
      export function loadModelData (d, n) { log.push('model ' + n + ' ' + d.length); if (n === 'bad') throw new Error('Could not load OCR model bad.') }`,
    scan: `
      import { steps } from 'STEPS'
      const got = (name) => (...a) => { steps.push(name); return { name, got: a.map(x => x && x.data ? { ...x, data: [...x.data] } : x), steps: [...steps] } }
      export const scanTooltip = got('scanTooltip'), scanEssenceLabel = got('scanEssenceLabel'), scanAllEssenceLabels = got('scanAllEssenceLabels'), scanRuneshape = got('scanRuneshape'), readTooltipText = got('readTooltipText')
      export const ocrLine = (l) => 'line ' + l.data.join(',')
      export const scanAreaModList = (c, h) => h === 0 ? null : [{ data: [h] }, { data: [...c.data] }]`
  }

  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  let OcrWorker: any
  let out: string
  beforeAll(async () => {
    out = path.join(dir, 'app')
    const build = (entry: string, outfile: string) => esbuild.build({
      entryPoints: [entry], bundle: true, platform: 'node', format: 'cjs', outfile: path.join(out, outfile), logLevel: 'warning', nodePaths: [path.join(MAIN, 'node_modules')],
      plugins: [{
        name: 'stand-ins',
        setup (b) {
          b.onResolve({ filter: /wasm-bindings$|^STEPS$/ }, () => ({ path: 'wasm-bindings', namespace: 'stand-in' }))
          b.onResolve({ filter: /-scan-vision$/ }, () => ({ path: 'scan', namespace: 'stand-in' }))
          b.onResolve({ filter: /woke\/ocr-dir$/ }, () => ({ path: 'ocr-dir', namespace: 'stand-in' }))
          b.onResolve({ filter: /woke\/perf$/ }, () => ({ path: 'perf', namespace: 'stand-in' }))
          b.onLoad({ filter: /.*/, namespace: 'stand-in' }, (a) => ({
            contents: STUBS[a.path] ?? (a.path === 'perf' ? 'export const perfTime = (_n, p) => p' : 'export const ocrDir = () => globalThis.__ocrDir')
          }))
        }
      }]
    })
    fs.mkdirSync(out)
    await build(path.join(MAIN, 'src/vision/link-main.ts'), 'link-main.js')
    await build(path.join(MAIN, 'src/vision/link-worker.ts'), 'vision.js')
    Object.assign(globalThis, { __ocrDir: 'fine' })
    OcrWorker = createRequire(import.meta.url)(path.join(out, 'link-main.js')).OcrWorker
  })
  const image = (...data: number[]) => ({ width: 1, height: 1, data: new Uint8Array(data) })

  it('each scan waits for the files and the language, gets its picture and answers', async () => {
    const w = await OcrWorker.create()
    expect(OcrWorker.live).toBe(1)
    // Asked while the files still load.
    const language = w.updateOptions('en')
    const first = await w.scanMapTooltip(image(1, 2, 3, 4), { cursor: { x: 1, y: 2 } })
    await language
    const sent = image(5, 6, 7, 8)
    const all: Record<string, unknown> = { first }
    all.allEssences = await w.scanAllEssenceLabels(sent)
    // Handed over, not copied: a whole screen is 15 MB.
    expect(sent.data.byteLength).toBe(0)
    all.essence = (await w.scanEssenceLabel(image(1), { a: 1 })).got
    all.runeshape = (await w.scanRuneshape(image(2), { b: 1 })).got
    all.text = (await w.readTooltipText(image(3), { x: 3, y: 4 })).got
    // The same for every scan that takes a picture.
    const moved: Record<string, number> = {}
    for (const [scan, rest] of [['scanMapTooltip', {}], ['scanEssenceLabel', {}], ['scanRuneshape', {}], ['readTooltipText', { x: 1, y: 1 }], ['scanAreaModList', 0]] as const) {
      const picture = image(1, 2, 3)
      await w[scan](picture, rest)
      moved[scan] = picture.data.byteLength
    }
    expect(moved).toEqual({ scanMapTooltip: 0, scanEssenceLabel: 0, scanRuneshape: 0, readTooltipText: 0, scanAreaModList: 0 })
    const lines = [image(1, 2), image(3)]
    all.lines = await w.ocrLines(lines)
    expect(lines.map(l => l.data.byteLength)).toEqual([0, 0])
    all.area = [await w.scanAreaModList(image(9), 1440), await w.scanAreaModList(image(9), 0)]
    // The same language again asks nothing; a model that fails brings it back.
    await w.updateOptions('en')
    await w.loadModel(new Uint8Array([1, 2, 3]), 'poe')
    await expect(w.loadModel(new Uint8Array([1]), 'bad')).rejects.toThrow('Could not load OCR model bad.')
    all.steps = (await w.scanMapTooltip(image(1), {})).steps
    pin('vision-worker', all)
    await w.terminate()
    expect(OcrWorker.live).toBe(0)
  })

  it('files or a language that fail to load do not stop the calls after', async () => {
    Object.assign(globalThis, { __ocrDir: 'broken' })
    const w = await OcrWorker.create()
    Object.assign(globalThis, { __ocrDir: 'fine' })
    await w.updateOptions('en')
    expect((await w.scanMapTooltip(image(1), {})).name).toBe('scanTooltip')
    await w.terminate()
  })
})
