// How long today's app takes to read each test screen, on Electron's own Node:
// its vision worker as the app runs it, and the same code with the text
// reader's share timed apart. From anywhere:
//   ELECTRON_RUN_AS_NODE=1 <electron> goldens/screen/time.mjs [runs] [workers]
// `workers`: also tries that many text readers at once (not what it does now).
import { createRequire } from 'module'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../../../..')
// Another checkout's node_modules can be used: only read.
const mods = process.env.WOKE_MODULES ?? root
const require = createRequire(path.join(mods, 'testing/package.json'))
const esbuild = require('esbuild')
const out = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-screen-time-'))
const ocr = process.env.WOKE_OCR_DIR ?? path.join(root, 'testing/.cache/cv-ocr')
const stub = {
  name: 'stub',
  setup (b) {
    b.onLoad({ filter: /woke[\\/]ocr-dir\.ts$/ }, () => ({ contents: `export const ocrDir = () => ${JSON.stringify(ocr)}` }))
    b.onLoad({ filter: /woke[\\/]perf\.ts$/ }, () => ({ contents: 'export const perfTime = async (n, p) => await p; export const perfRecord = () => {}' }))
  }
}
const common = {
  bundle: true, platform: 'node', format: 'cjs', target: 'node20', logLevel: 'error', plugins: [stub], alias: { '@': path.join(root, 'renderer/src'), electron: path.join(root, 'testing/fake-host/stubs/electron.ts') },
  // The worker only starts on Windows; the pictures are laid out as there.
  define: { 'process.platform': '"win32"', 'import.meta.env': '{}' }, nodePaths: ['main', 'renderer', 'testing'].map(d => path.join(mods, d, 'node_modules')), loader: Object.fromEntries(['.vue', '.css', '.woff', '.woff2', '.png', '.svg', '.webp', '.jpg', '.mp3', '.wav'].map(e => [e, 'empty']))
}
await esbuild.build({ ...common, entryPoints: [path.join(root, 'main/src/vision/link-worker.ts')], outfile: path.join(out, 'vision.js') })
await esbuild.build({ ...common, entryPoints: [path.join(here, 'time-run.ts')], outfile: path.join(out, 'run.js') })
process.env.WOKE_ROOT = root
if (process.env.WOKE_CAPTURE) {
  // Real Electron with a window, started by today-app.mjs.
  await esbuild.build({ ...common, alias: { '@': common.alias['@'] }, external: ['electron'], entryPoints: [path.join(here, 'capture-run.ts')], outfile: path.join(out, 'capture.js') })
  console.log(`BUILT ${path.join(out, 'capture.js')}`)
  process.exit(0)
}
await require(path.join(out, 'run.js')).run(Number(process.argv[2] ?? 15), Number(process.argv[3]) || 0)
fs.rmSync(out, { recursive: true })
process.exit(0)
