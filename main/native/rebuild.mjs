// @ts-check
// Builds the native addons from the C source in this folder, for the system it
// runs on, and checks they load. It never touches the binaries the app ships
// (prebuilds/): the new ones go to a folder of their own.
//
//   node native/rebuild.mjs [folder]      (from main/; default dist/native-rebuilt)
//
// Needs Python and a C compiler: on Windows the Visual Studio 2022 C++ build
// tools, on Linux gcc with libxcb1-dev libx11-dev libxrandr-dev libxtst-dev
// libxt-dev, and an X display (xvfb-run will do). The Native addons workflow
// runs it for both.
import { execFileSync } from 'child_process'
import crypto from 'crypto'
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const NODE_GYP = 'node-gyp@12.4.0'
const HERE = path.dirname(fileURLToPath(import.meta.url))
const out = path.resolve(process.argv[2] ?? path.join(HERE, '../dist/native-rebuilt'))
const system = `${process.platform}-${process.arch}`

const ADDONS = [
  // Ours, and only for Windows.
  { name: 'clipboard-watch', built: 'clipboard_watch.node', file: 'clipboard-watch.node', calls: ['start'], only: 'win32' },
  { name: 'overlay-window', built: 'overlay_window.node', file: 'electron-overlay-window.node', calls: ['activateOverlay', 'focusTarget', 'screenshot', 'start'] },
  { name: 'uiohook', built: 'uiohook_napi.node', file: 'uiohook-napi.node', calls: ['keyTap', 'start', 'stop'] }
]

/** @param {string} file */
const sha256 = (file) => crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex')

// The addon's functions, asked of a process of its own: loading starts nothing.
/** @param {string} file */
const callsOf = (file) => execFileSync(process.execPath, ['-p', 'Object.keys(require(process.argv[1])).sort().join()', file], { encoding: 'utf8' }).trim()

for (const { name, built, file, calls, only } of ADDONS) {
  if (only && only !== process.platform) continue
  const work = path.join(out, 'work', name)
  fs.rmSync(work, { recursive: true, force: true })
  fs.cpSync(path.join(HERE, name, 'source'), work, { recursive: true })
  // One string: npx is a .cmd on Windows, which only a shell can start.
  execFileSync(`npx --yes ${NODE_GYP} rebuild`, { cwd: work, stdio: 'inherit', shell: true })

  const made = path.join(out, name, 'prebuilds', system, file)
  fs.mkdirSync(path.dirname(made), { recursive: true })
  fs.copyFileSync(path.join(work, 'build/Release', built), made)
  const got = callsOf(made)
  if (got !== calls.join()) throw new Error(`${name}: the new build has ${got || 'no functions'}, not ${calls.join()}`)

  const shipped = path.join(HERE, name, 'prebuilds', system, file)
  console.info(`${name}: built and loads (${got})`)
  console.info(`  new     ${sha256(made)}  ${made}`)
  if (fs.existsSync(shipped)) console.info(`  shipped ${sha256(shipped)}  ${shipped}`)
}

// The clipboard watch hears a real copy, within the time the app would take to
// look by itself. GitHub's machines only: it writes on the clipboard.
if (process.platform === 'win32' && process.env.CI) {
  const file = path.join(out, 'clipboard-watch/prebuilds', system, 'clipboard-watch.node')
  const heard = execFileSync(process.execPath, ['-e', `
    const { execFileSync } = require('child_process')
    let heard = 0
    if (!require(process.argv[1]).start(() => { heard++ })) throw new Error('It does not watch')
    execFileSync('clip.exe', { input: 'Item Class: Rings' })
    setTimeout(() => { console.log(heard) }, 100)`, file], { encoding: 'utf8', timeout: 30_000 }).trim()
  if (!(Number(heard) > 0)) throw new Error('clipboard-watch: a copy went by unheard')
  console.info(`clipboard-watch: heard a copy (${heard})`)
}
