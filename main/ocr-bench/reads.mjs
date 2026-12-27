// How long the app takes to read the screen, tool by tool, and what it reads.
// Runs the app's own scan code (src/woke/map-scan.ts and its vision worker) on
// Electron's Node, with a stand-in game window showing the test screenshots.
//
//   npm run ocr-reads -- [--runs 15] [--first 8] [--only poe2] [--root <another checkout>] [--out answers.json]
//
// --root: times that checkout's code instead of this one's, for a before/after.
// --ocr: a folder of plain OCR files, instead of the ones --root's checkout packs.
// --out: what each screen read as, to compare two runs.
// What it can't time: taking the screenshot (Windows only).
import { spawnSync } from 'child_process'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { fileURLToPath, pathToFileURL } from 'url'
import esbuild from 'esbuild'

const here = path.dirname(fileURLToPath(import.meta.url))
const arg = (name, def) => { const i = process.argv.indexOf(`--${name}`); return i < 0 ? def : process.argv[i + 1] }
const root = path.resolve(arg('root', path.join(here, '../..')))
const repo = path.resolve(here, '../..')
const ocr = arg('ocr')
const electron = (await import('electron')).default

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-reads-'))
try {
  const ocrTo = path.join(dir, 'user/apt-data/cv-ocr')
  if (ocr) fs.cpSync(path.resolve(ocr), ocrTo, { recursive: true })
  else (await import(pathToFileURL(path.join(root, 'main/build/unpack-ocr.mjs')).href)).unpackOcr(ocrTo)
  fs.cpSync(path.join(root, 'renderer/public/data/ocr'), path.join(dir, 'data/ocr'), { recursive: true })
  const stub = (contents) => () => ({ contents, loader: 'js' })
  const common = {
    bundle: true,
    platform: 'node',
    logLevel: 'error',
    nodePaths: [path.join(repo, 'main/node_modules')],
    alias: { '@app': path.join(root, 'main/src') },
    // The scans only run on Windows.
    define: { 'process.platform': '"win32"' },
    plugins: [{
      name: 'stand-ins',
      setup (b) {
        b.onResolve({ filter: /^electron$/ }, () => ({ path: 'electron', namespace: 'stub' }))
        b.onLoad({ filter: /.*/, namespace: 'stub' }, stub(`
          export const app = { getPath: () => ${JSON.stringify(path.join(dir, 'user'))}, getVersion: () => '0', isPackaged: false }
          export const net = {}`))
        b.onLoad({ filter: /woke[\\/]perf\.ts$/ }, stub(`
          export const perfRecord = (name, ms) => { globalThis.wokePerf?.(name, ms) }
          export const perfTime = async (name, p) => { const t = performance.now(); try { return await p } finally { perfRecord(name, performance.now() - t) } }`))
        b.onLoad({ filter: /woke[\\/]unid-art\.ts$/ }, stub('export const cursorInScreenPixels = () => ({ ...globalThis.wokeCursor })'))
        b.onLoad({ filter: /native[\\/]uiohook[^\\/]*[\\/]?(index)?\.ts$/ }, stub('export const uIOhook = { on () {}, removeListener () {} }; export const UiohookKey = {}'))
      }
    }]
  }
  // forgetful: line images it has read before are read again, so that screens
  // sharing a line are each timed in full.
  const buildWorker = async (forgetful) => await esbuild.build({
    ...common,
    plugins: [...common.plugins, {
      name: 'forgetful',
      setup (b) {
        if (forgetful) b.onLoad({ filter: /woke[\\/]read-line\.ts$/ }, () => ({ contents: "export { ocrLine as readLine } from './map-scan-vision'", resolveDir: path.join(root, 'main/src/woke'), loader: 'ts' }))
      }
    }],
    entryPoints: [path.join(root, 'main/src/vision/link-worker.ts')],
    outfile: path.join(dir, 'vision.js')
  })
  await esbuild.build({ ...common, entryPoints: [path.join(here, 'reads.ts')], outfile: path.join(dir, 'reads.js') })
  const run = (...args) => {
    const r = spawnSync(String(electron), [path.join(dir, 'reads.js'), ...args], { stdio: 'inherit', env: { ...process.env, ELECTRON_RUN_AS_NODE: '1', WOKE_FIXTURES: path.join(repo, 'testing/fixtures') } })
    if (r.status) throw new Error(`reads.js ${args.join(' ')}: exit ${r.status ?? r.signal}`)
  }
  const only = arg('only', '')
  const out = path.resolve(arg('out', path.join(dir, 'answers.json')))
  if (Number(arg('runs', 15))) {
    await buildWorker(true)
    run('later', arg('runs', '15'), only, out)
    await buildWorker(false)
    run('again', '3', only, out)
  }
  // Each first read in a process of its own: nothing loaded, nothing warm.
  const first = Number(arg('first', 8))
  await buildWorker(false)
  if (first) {
    const log = path.join(dir, 'first.ndjson')
    for (const tool of ['poe1 essence', 'poe1 labels', 'poe1 area mods', 'poe2 combos', 'poe2 map tooltip', 'poe2 rumours']) {
      if (!tool.includes(only)) continue
      for (let i = 0; i < first; i++) run('first', tool, log)
    }
    if (fs.existsSync(log)) run('sum', log)
  }
} finally {
  fs.rmSync(dir, { recursive: true, force: true })
}
