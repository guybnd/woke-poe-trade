// Opens the dev copy (dev.mjs), on the newest version that was loaded: "Woke dev.cmd" beside it. With `back`, the one before.
// It has its own settings: the first time, a copy of the installed app's. The sign-in isn't copied.
// dev.mjs puts this file in the dev copy's folder, so it uses nothing else of the repository.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const read = file => { try { return JSON.parse(fs.readFileSync(file, 'utf8')) } catch { return null } }

/** Which version opens, written down as the app itself does at a restart (crates/app/src/next.rs). */
export function pick (folder, back) {
  const at = n => path.join(folder, `${n}.json`), whole = v => v && fs.existsSync(path.join(folder, v.id, 'woke-app.exe')) ? v : null
  const now = read(at('current')), next = back ? whole(read(at('before'))) : whole(read(at('queued'))) ?? whole(now)
  if (!next) return null
  if (now?.id !== next.id) { if (now) fs.writeFileSync(at('before'), JSON.stringify(now)); fs.writeFileSync(at('current'), JSON.stringify(next)) }
  return next
}

/** The first time: the installed app's settings, without its sign-in and its browser. */
export function settings (folder, from) {
  const to = path.join(folder, 'data'), half = `${to}-half`
  if (fs.existsSync(to)) return
  fs.rmSync(half, { recursive: true, force: true })
  if (fs.existsSync(from)) fs.cpSync(from, half, { recursive: true, filter: f => !['login.bin', 'web'].includes(path.relative(from, f)) })
  else fs.mkdirSync(half)
  fs.renameSync(half, to)
}

const runs = () => /woke-app\.exe/i.test(execFileSync('tasklist', ['/fi', 'imagename eq woke-app.exe'], { encoding: 'utf8' }))

async function main (args) {
  const folder = path.dirname(fileURLToPath(import.meta.url))
  if (runs()) console.log('Woke is running, and only one can have the hotkeys.\nQuit it from its icon by the clock: the dev copy then opens by itself.')
  while (runs()) await new Promise(resolve => setTimeout(resolve, 1000))
  const v = pick(folder, args.includes('back'))
  if (!v) { console.log('There is no version to open.'); process.exitCode = 1; return }
  settings(folder, path.join(process.env.LOCALAPPDATA, 'woke-poe-trade'))
  const files = path.join(folder, v.files)
  spawn(path.join(folder, v.id, 'woke-app.exe'), [], {
    cwd: folder, detached: true, stdio: 'ignore',
    env: { ...process.env, WOKE_DEV: folder, WOKE_DEV_ID: v.id, WOKE_NATIVE_KEPT: path.join(folder, 'data'), WOKE_NATIVE_DATA: path.join(files, 'public'), WOKE_NATIVE_PAGE: path.join(files, 'page'), WOKE_NATIVE_ASSETS: path.join(files, 'assets') }
  }).unref()
  console.log(`Opening: ${v.title}`)
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main(process.argv.slice(2))
