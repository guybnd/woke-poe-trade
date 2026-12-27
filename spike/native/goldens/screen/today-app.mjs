// How long today's app takes on this PC to read the test screenshots and to
// grab the screen, on its own Electron. Doesn't touch an installed app or its
// settings: everything it writes is in a temp folder.
//   node goldens/screen/today-app.mjs [a checkout with node_modules in main, renderer and testing]
import { spawnSync } from 'child_process'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { createRequire } from 'module'
import { fileURLToPath } from 'url'
import { unpackOcr } from '../../../../main/build/unpack-ocr.mjs'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../../../..')
const mods = path.resolve(process.argv[2] ?? root)
const electron = createRequire(path.join(mods, 'main/package.json'))('electron')
const ocr = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-ocr-'))
unpackOcr(ocr)
fs.writeFileSync(path.join(ocr, 'package.json'), '{ "type": "commonjs" }')
const env = { ...process.env, WOKE_MODULES: mods, WOKE_OCR_DIR: ocr, WOKE_ROOT: root }
const node = more => spawnSync(electron, [path.join(here, 'time.mjs'), '5', '4'], { env: { ...env, ELECTRON_RUN_AS_NODE: '1', ...more }, encoding: 'utf8', maxBuffer: 1 << 28 })

const times = node({})
console.log((times.stdout + times.stderr).split('\n').filter(l => /^(node|KIND|FIRST|READERS)|rror/.test(l)).join('\n'))
if (process.platform === 'win32') {
  const built = node({ WOKE_CAPTURE: '1' })
  const file = /BUILT (.*)/.exec(built.stdout)?.[1].trim()
  if (!file) console.log('CAPTURE FAILED to build', built.stdout, built.stderr)
  else {
    delete env.ELECTRON_RUN_AS_NODE
    const got = spawnSync(electron, [file], { env, encoding: 'utf8' })
    console.log((got.stdout + got.stderr).split('\n').filter(l => /CAPTURE|rror/.test(l)).join('\n'))
    fs.rmSync(path.dirname(file), { recursive: true, force: true })
  }
} else console.log('CAPTURE needs Windows')
fs.rmSync(ocr, { recursive: true, force: true })
