// One of the app's windows on its own: a change to its code shows in it as you save. The same words on Windows and Linux.
//
//   node tools/preview.mjs <view> [poe1|poe2] [item]                      opens it and stays; edits show in it
//   node tools/preview.mjs pictures <folder> <view...> [item] [-- <do>]   a picture of each in both games, then ends
//   node tools/preview.mjs do <do>                                        works the open one
//   node tools/preview.mjs shot <file.png>                                its picture now
//   node tools/preview.mjs stop
//   node tools/preview.mjs see <folder>                                 the one open on the devbox, in this PC's browser
//
// <do>: click <what>, right <what>, hover <what>, scroll <what> <lines>, key <key>, type <text>, one after the other.
// <what> is a place in the picture ("200,100") or, on Windows, a name or a word in the window.
// How it works, and the views: crates/look/README.md.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawn, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

/** Each view, and the part of crates/look it's in. */
export const VIEWS = { price: 'price', map: 'price', filter: 'filter', card: 'filter', dock: 'dock', notes: 'dock', 'map-mods': 'map-mods', settings: 'settings', market: 'market', 'boss-runs': 'boss-runs', 'net-worth': 'net-worth' }

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const windows = process.platform === 'win32'
const work = path.join(native, 'target', 'look'), box = path.join(work, 'live')
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
class Wrong extends Error {}

/** What to show and what to do in it. */
export function plan (args) {
  const cut = args.indexOf('--'), before = cut < 0 ? args : args.slice(0, cut), does = cut < 0 ? [] : args.slice(cut + 1)
  const views = [], games = [], items = []
  for (const w of before) (Object.hasOwn(VIEWS, w) ? views : /^poe[12]$/.test(w) ? games : items).push(w)
  if (!views.length) throw new Wrong(`Which view? One of ${Object.keys(VIEWS).join(', ')}.`)
  if (items.length > 1) throw new Wrong(`${items.join(' and ')}: only one item, or no such view. Views: ${Object.keys(VIEWS).join(', ')}.`)
  return { views, games, item: items[0], does }
}

const KEYS = { escape: 'Escape', enter: 'Return', tab: 'Tab', space: 'space', backspace: 'BackSpace', delete: 'Delete', up: 'Up', down: 'Down', left: 'Left', right: 'Right', home: 'Home', end: 'End', pageup: 'Prior', pagedown: 'Next' }
/** The same words for xdotool. */
export function xdotool (does) {
  const out = [], all = [...does]
  while (all.length) {
    const what = all.shift(), to = all.shift()
    if (to === undefined) throw new Wrong(`${what} what?`)
    if (what === 'key') { const parts = to.split('-'), key = parts.pop() || '-'; out.push('key', [...parts, KEYS[key] ?? key].join('+')); continue }
    if (what === 'type') { out.push('type', '--args', '1', to); continue }
    if (!['click', 'right', 'hover', 'scroll'].includes(what)) throw new Wrong(`${what}? One of click, right, hover, scroll, key, type.`)
    const at = to.match(/^(\d+),(\d+)$/)
    if (!at) throw new Wrong(`${what} ${to}: on Linux a place is "x,y" in the picture.`)
    out.push('mousemove', at[1], at[2])
    if (what === 'click') out.push('click', '1')
    if (what === 'right') out.push('click', '3')
    if (what === 'scroll') { const n = Number(all.shift()); if (!n) throw new Wrong('scroll <where> <lines>'); out.push('click', '--repeat', String(Math.ceil(Math.abs(n))), n > 0 ? '4' : '5') }
  }
  return out
}

/** The first of these in a folder above, whichever machine this is. */
function above (...parts) {
  for (let d = native; ; d = path.dirname(d)) {
    const at = path.join(d, ...parts)
    if (fs.existsSync(at)) return at
    if (d === path.dirname(d)) return null
  }
}
/** What another copy of the repository on this machine has made already. */
function elsewhere (...parts) {
  const all = execFileSync('git', ['worktree', 'list', '--porcelain'], { cwd: native, encoding: 'utf8' }).split('\n').filter(l => l.startsWith('worktree ')).map(l => l.slice(9))
  return all.map(w => path.join(w, 'spike', 'native', ...parts)).find(p => fs.existsSync(p))
}
const onPath = (name, env) => (env.PATH ?? '').split(path.delimiter).some(d => d && fs.existsSync(path.join(d, name)))

/** Everything the build and the window need, or in one line what is missing and how to get it. */
function machine () {
  const env = {}
  for (const [k, v] of Object.entries(process.env)) env[k.toUpperCase() === 'PATH' ? 'PATH' : k] = v
  const rust = above('tools', 'rust', 'cargo', 'bin', 'cargo.exe')
  if (rust) {
    const tools = path.resolve(rust, '../../../..')
    env.CARGO_HOME ??= path.join(tools, 'rust', 'cargo'); env.RUSTUP_HOME ??= path.join(tools, 'rust', 'rustup')
    env.CARGO_BUILD_JOBS ??= '8'
    env.PATH = [path.dirname(rust), path.join(tools, 'llvm-mingw', 'bin'), env.PATH].join(path.delimiter)
  }
  if (!onPath('cargo.exe', env)) throw new Wrong('No Rust here: install it from https://rustup.rs, or put it in a folder "tools/rust" above the repository.')
  env.GPUI_SHADERS_DIR ||= elsewhere('out', 'shaders', 'opaque_quad_ps.cso')?.replace(/[\\/][^\\/]+$/, '').replaceAll('/', '\\') ?? ''
  if (!env.GPUI_SHADERS_DIR) delete env.GPUI_SHADERS_DIR // Then the build looks for fxc.exe itself, and says so when there's none.
  env.WOKE_NATIVE_DATA = path.resolve(native, '../../renderer/public')
  env.WOKE_NATIVE_ASSETS = assets()
  return env
}
function assets () {
  const own = path.join(native, 'out', 'assets')
  if (fs.existsSync(own)) return own
  if (spawnSync(process.execPath, [path.join(native, 'tools/assets/pack.mjs')], { stdio: 'ignore' }).status === 0) return own
  fs.rmSync(own, { recursive: true, force: true })
  const other = elsewhere('out', 'assets', 'fonts')
  if (!other) throw new Wrong('No fonts and art yet: run "npm ci" in renderer, then this again.')
  return path.dirname(other)
}

/** Path of Exile runs, or that can't be told. */
function playing () {
  try { return /"PathOfExile/i.test(execFileSync(path.join(process.env.SystemRoot || 'C:\\Windows', 'System32', 'tasklist.exe'), ['/fi', 'IMAGENAME eq PathOfExile*', '/fo', 'csv', '/nh'], { encoding: 'utf8', windowsHide: true })) } catch { return true }
}
/**
 * On Guy's laptop `cargo` takes a turn first, 6 s even when nobody else builds. Guy, 27 December 2026: a small rebuild
 * of the preview may skip that while the game is closed. The first build may not, nor one with other settings.
 */
function cargo (small) {
  const real = small && above('tools', 'rust', 'cargo', 'real', 'cargo.exe')
  return real && !playing() ? real : 'cargo'
}

/** Builds only what these views need. Never throws for code that doesn't compile: `errors` has what the compiler says. */
function build (views, env, say, small = false) {
  const parts = [...new Set(views.map(v => VIEWS[v]))]
  return new Promise((resolve, reject) => {
    const began = Date.now(), errors = []
    let exe, fresh = true, left = '', told = '', inLine = 0
    const c = spawn(cargo(small), ['build', '--profile', 'quick', '-p', 'woke-look', '--no-default-features', '--features', parts.join(','), '--message-format', 'json'], { cwd: native, env, stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true })
    c.stdout.setEncoding('utf8').on('data', t => {
      const lines = (left + t).split('\n'); left = lines.pop()
      for (const l of lines) {
        if (!l.startsWith('{')) continue
        const m = JSON.parse(l)
        if (m.reason === 'compiler-message' && m.message.level.startsWith('error')) errors.push(m.message.rendered)
        if (m.reason === 'compiler-artifact' && m.executable) { exe = m.executable; fresh = m.fresh }
      }
    })
    c.stderr.setEncoding('utf8').on('data', t => {
      told = (told + t).slice(-4000)
      inLine = Number(told.match(/Waited (\d+) s, ran/)?.[1] ?? 0)
      for (const l of t.split(/\r?\n/)) if (/before this one|still running|Path of Exile/.test(l)) say(l.trim())
    })
    c.on('error', reject).on('close', code => resolve({ ok: code === 0, exe, fresh, errors: errors.length || code === 0 ? errors : [told.trim()], inLine, ms: Date.now() - began - inLine * 1000 }))
  })
}

const read = f => { try { return JSON.parse(fs.readFileSync(f, 'utf8')) } catch { return null } }
/** Whole or not at all: the window may read at any moment. */
function write (file, v) { fs.writeFileSync(file + '.part', JSON.stringify(v)); fs.renameSync(file + '.part', file) }
const alive = pid => { try { process.kill(pid, 0); return true } catch { return false } }
const running = () => { const p = read(path.join(box, 'open.json'))?.pid; return p && alive(p) ? p : null }
async function stop () {
  if (!running()) return false
  fs.writeFileSync(path.join(box, 'stop'), '')
  for (let i = 0; i < 100 && running(); i++) await wait(50)
  return true
}

async function live ({ views, games, item }, env) {
  if (views.length > 1 || games.length > 1) throw new Wrong('One view in one game at a time.')
  await stop()
  fs.rmSync(box, { recursive: true, force: true }); fs.mkdirSync(box, { recursive: true })
  write(path.join(box, 'open.json'), { pid: process.pid })
  const look = [views[0], games[0] ?? 'poe1', item].filter(Boolean).join(' ')
  const says = path.join(box, 'says.json')
  let now = null, n = 0, saved = Date.now(), dirty = true, small = false, ended = false, changed = () => {}
  const end = () => { ended = true; changed() }

  /** Opens the new one over the old one, which only goes once the new one is there. */
  const open = exe => new Promise(resolve => {
    const own = path.join(box, `woke-look-${++n}.exe`)
    fs.copyFileSync(exe, own) // Windows doesn't let a running program be built again.
    const c = spawn(own, look.split(' '), { env: { ...env, LOOK: look, LOOK_BOX: box }, stdio: ['pipe', 'pipe', 'pipe'] })
    let told = '', there = false
    const late = setTimeout(() => { c.kill(); done('The window did not open in 30 s.') }, 30_000)
    const done = wrong => { clearTimeout(late); resolve(wrong) }
    c.stderr.setEncoding('utf8').on('data', t => { told = (told + t).slice(-4000); process.stderr.write(t) })
    let line = ''
    c.stdout.setEncoding('utf8').on('data', t => {
      const lines = (line + t).split(/\r?\n/); line = lines.pop()
      for (const l of lines) {
        if (l !== 'look open') { console.log(l); continue }
        there = true
        const old = now
        now = c
        old?.kill()
        done(null)
      }
    })
    c.on('error', e => done(e.message)).on('exit', () => {
      fs.rm(own, { force: true, maxRetries: 5, retryDelay: 100 }, () => {})
      if (!there) return done(told.trim() || 'It ended before its window was there.')
      if (now === c) { now = null; end() } // Closed by hand.
    })
  })

  const watcher = fs.watch(path.join(native, 'crates'), { recursive: true }, (_, f) => {
    if (!f || !/\.(rs|toml)$/.test(f) || !fs.existsSync(path.join(native, 'crates', f))) return
    if (!dirty) saved = Date.now()
    if (/\.toml$/.test(f)) small = false
    dirty = true; changed()
  })
  const asked = setInterval(() => { if (fs.existsSync(path.join(box, 'stop'))) end() }, 200)
  for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(s, end)
  console.log(`${look}: building. The first time takes minutes.`)
  while (!ended) {
    if (!dirty) { await new Promise(resolve => { changed = resolve }); continue }
    await wait(40) // An editor may write several files, or one in two steps.
    dirty = false
    const since = saved
    write(says, { title: ' · building', error: read(says)?.error })
    const quick = small
    small = true
    const b = await build(views, env, l => console.log(l), quick)
    if (ended) break
    if (!b.ok) {
      if (!quick) small = false // Not all of it is built yet.
      const text = b.errors.join('\n')
      console.log(`${text}\nIt doesn't compile.${now ? ' The window stays as it was.' : ''}`)
      write(says, { title: ' · doesn\'t compile', error: text })
      continue
    }
    if (dirty) continue // Saved again meanwhile.
    if (now && b.fresh) { write(says, {}); console.log('Nothing in this view changed.'); continue }
    const start = Date.now()
    write(says, {})
    const wrong = await open(b.exe)
    if (wrong) { console.log(`It stopped as it opened:\n${wrong}`); write(says, { title: ' · stopped as it opened', error: wrong }); continue }
    const s = ms => (ms / 1000).toFixed(1)
    console.log(`Open: ${s(Date.now() - since)} s after saving (${b.inLine ? `about ${b.inLine} in line, ` : ''}${s(b.ms)} to build, ${s(Date.now() - start)} to open).`)
  }
  watcher.close(); clearInterval(asked)
  const last = now
  now = null
  if (last) { const gone = new Promise(resolve => last.on('exit', resolve)); last.kill(); await gone }
  fs.rmSync(path.join(box, 'open.json'), { force: true })
  process.exit(0)
}

async function pictures (folder, { views, games, item, does }, env) {
  fs.mkdirSync(folder, { recursive: true })
  const b = await build(views, env, l => console.log(l))
  if (!b.ok) throw new Wrong(`${b.errors.join('\n')}\nIt doesn't compile.`)
  const start = Date.now()
  const all = views.flatMap(v => (games.length ? games : ['poe1', 'poe2']).map(g => [v, g]))
  const own = path.join(work, `pictures-${process.pid}.exe`)
  fs.copyFileSync(b.exe, own)
  let wrong = 0
  const one = ([v, g]) => new Promise(resolve => {
    const c = spawn(own, [v, g, item].filter(Boolean), { env: { ...env, LOOK_PIC: path.resolve(folder, `${v}-${g}.png`), LOOK_DO: JSON.stringify(does) }, stdio: ['ignore', 'inherit', 'inherit'] })
    const late = setTimeout(() => { console.error(`${v} ${g}: no picture in 60 s.`); c.kill() }, 60_000)
    c.on('error', e => { console.error(e.message); wrong++; clearTimeout(late); resolve() }).on('exit', code => { clearTimeout(late); if (code !== 0) { console.error(`${v} ${g}: failed.`); wrong++ } resolve() })
  })
  const left = [...all]
  await Promise.all(Array.from({ length: Math.min(4, os.availableParallelism()) }, async () => { while (left.length) await one(left.shift()) }))
  fs.rmSync(own, { force: true, maxRetries: 5, retryDelay: 100 })
  console.log(`${all.length - wrong} of ${all.length} pictures: ${b.inLine ? `about ${b.inLine} s in line, ` : ''}${(b.ms / 1000).toFixed(1)} s to build, ${((Date.now() - start) / 1000).toFixed(1)} s to draw.`)
  if (wrong) process.exitCode = 1
}

/** Asks the open window, and waits until it's done. */
async function ask (what) {
  if (!running()) throw new Wrong('Nothing is open: node tools/preview.mjs <view>')
  const n = `${Date.now()}-${process.pid}`, answer = path.join(box, `did-${n}.json`)
  write(path.join(box, `do-${n}.json`), what)
  for (let i = 0; i < 600; i++) {
    const a = read(answer)
    if (a) { fs.rmSync(answer, { force: true }); if (a.wrong) throw new Wrong(a.wrong); return }
    await wait(50)
  }
  throw new Wrong('The window did not answer in 30 s.')
}

const sh = (...args) => { const r = spawnSync('bash', [path.join(native, 'look.sh'), ...args], { stdio: 'inherit', env: { ...process.env, ...shEnv } }); if (r.status !== 0) process.exitCode = r.status ?? 1 }

const shEnv = {}

async function main ([what, ...rest]) {
  if (!what || /^(-h|--help|help)$/.test(what)) return console.log(fs.readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(0, 12).map(l => l.replace(/^\/\/ ?/, '')).join('\n'))
  if (what === 'stop') return windows ? console.log(await stop() ? 'Closed.' : 'Nothing is open.') : sh('stop')
  if (what === 'do') return windows ? ask({ words: rest }) : sh('do', ...xdotool(rest))
  if (what === 'shot') {
    if (!rest[0]) throw new Wrong('shot <file.png>')
    return windows ? ask({ words: [], shot: path.resolve(rest[0]) }) : sh('shot', path.resolve(rest[0]))
  }
  if (what === 'see') {
    const { see, devbox } = await import('./preview-see.mjs')
    const there = devbox(above)
    if (!there) throw new Wrong('Which machine? Put in WOKE_DEVBOX the path of a script that runs its argument there.')
    if (!rest[0]) throw new Wrong('see <the folder there>, for example ~/work/native-lane-1')
    const { url, ended } = await see(there, rest[0])
    console.log(`The window open in ${rest[0]}: ${url}\nOnly this computer can open that address. End this program to close it.`)
    process.exitCode = await ended
    return
  }
  if (what === 'pictures') {
    if (!rest[0] || Object.hasOwn(VIEWS, rest[0])) throw new Wrong('pictures <folder> <view...>: which folder?')
    const p = plan(rest.slice(1)), folder = path.resolve(rest[0])
    if (windows) return pictures(folder, p, machine())
    fs.mkdirSync(folder, { recursive: true })
    shEnv.WOKE_NATIVE_ASSETS = assets()
    const does = xdotool(p.does)
    for (const v of p.views) for (const g of p.games.length ? p.games : ['poe1', 'poe2']) sh('pic', path.join(folder, `${v}-${g}.png`), v, g, ...(p.item ? [p.item] : []), ...(does.length ? ['--', ...does] : []))
    return
  }
  const p = plan([what, ...rest])
  if (p.does.length) throw new Wrong('Open it first, then: node tools/preview.mjs do <do>')
  if (windows) return live(p, machine())
  // Only what this view uses is built, here too.
  Object.assign(shEnv, { WOKE_NATIVE_ASSETS: assets(), LOOK_PARTS: VIEWS[p.views[0]] })
  sh('live', p.views[0], p.games[0] ?? 'poe1', ...(p.item ? [p.item] : []))
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try { await main(process.argv.slice(2)) } catch (e) { if (!(e instanceof Wrong)) throw e; console.error(e.message); process.exitCode = 2 }
}
