// The real app over a stand-in game, on Windows: a plain window with the game's
// title, real windows, real focus, real key presses. Checks what no other test
// here can: that the overlay finds the game, stays on it, comes and goes with
// it, and that hotkeys work and are let go.
//
//   node electron/windows/game-test.mjs [poe1|poe2] [--hidden]
//
// It takes the keyboard for up to a minute a game: don't touch anything. It
// never moves the mouse, types only while its own windows are in front (it stops
// otherwise), and puts the clipboard and the window in front back afterwards.
// --hidden runs it on a desktop nobody sees, where Windows gives no focus and no
// keys: it only checks that the app starts and the test can talk to everything.
//
// Needs main built with `node build/script.mjs --prod` and the overlay built
// (`renderer: npx vite build`). It uses the files the installer packs, not the
// installed app, and a data folder of its own.
import { spawn, execFileSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import readline from 'node:readline'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../../..')
const mainDir = path.join(root, 'main')
const hidden = process.argv.includes('--hidden')
const asked = process.argv.slice(2).filter(a => !a.startsWith('--'))
const GAMES = {
  poe1: { title: 'Path of Exile', item: 'items/rare-ring.txt' },
  poe2: { title: 'Path of Exile 2', item: 'poe2/RareFocus.txt' }
}
if (process.platform !== 'win32') throw new Error('Windows only')

// Both would react to the stand-in and its keys.
if (!hidden) {
  const running = execFileSync('tasklist', ['/fo', 'csv', '/nh'], { encoding: 'utf8' }).match(/"(PathOfExile[^"]*|Woke PoE Trade[^"]*|Awakened PoE Trade[^"]*)"/i)
  if (running) { console.error(`${running[1]} is running: close it first.`); process.exit(2) }
}
// Never waits forever, whatever hangs.
const within = (ms, what, promise) => {
  let timer
  return Promise.race([promise, new Promise((_resolve, reject) => { timer = setTimeout(() => reject(new Error(`${what}: no answer in ${ms / 1000} s`)), ms) })]).finally(() => clearTimeout(timer))
}
let stopped = false
process.on('SIGINT', () => { stopped = true })

const stage = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-game-test-'))
const wait = (ms) => new Promise(resolve => setTimeout(resolve, ms))

// Windows' own C# compiler: nothing to install.
const csc = path.join(process.env.SystemRoot, 'Microsoft.NET/Framework64/v4.0.30319/csc.exe')
function build (name) {
  const exe = path.join(stage, `${name}.exe`)
  execFileSync(csc, ['/nologo', '/platform:x64', '/target:exe', '/r:System.Windows.Forms.dll', '/r:System.Drawing.dll', `/out:${exe}`, path.join(here, `${name}.cs`)], { stdio: ['ignore', 'inherit', 'inherit'] })
  return exe
}

if (hidden && !process.env.WOKE_ON_HIDDEN_DESKTOP) {
  const exe = build('hidden')
  const child = spawn(exe, [], { stdio: 'inherit', env: { ...process.env, WOKE_ON_HIDDEN_DESKTOP: '1', WOKE_HIDDEN_RUN: [process.execPath, ...process.argv.slice(1)].map(a => `"${a}"`).join(' ') } })
  child.on('exit', (code) => { fs.rmSync(stage, { recursive: true, force: true }); process.exit(code ?? 1) })
} else {
  const deskExe = build('desk')
  let failed = 0
  for (const game of asked.length ? asked : Object.keys(GAMES)) failed += await run(game, deskExe)
  fs.rmSync(stage, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
  process.exit(failed ? 1 : 0)
}

async function run (game, deskExe) {
  const { title, item } = GAMES[game]
  const itemFile = path.join(root, 'testing/fixtures', item)
  const dir = path.join(stage, game)
  const appDir = path.join(dir, 'app')
  const data = path.join(dir, 'data')
  // Same layout as electron-builder.yml `files`.
  fs.mkdirSync(appDir, { recursive: true })
  const pkg = JSON.parse(fs.readFileSync(path.join(mainDir, 'package.json'), 'utf8'))
  fs.writeFileSync(path.join(appDir, 'package.json'), JSON.stringify({ name: pkg.name, productName: pkg.productName, version: pkg.version, main: 'probe.cjs' }))
  for (const f of ['main.js', 'vision.js', 'picture.js']) fs.copyFileSync(path.join(mainDir, 'dist', f), path.join(appDir, f))
  fs.cpSync(path.join(root, 'renderer/dist'), appDir, { recursive: true })
  fs.cpSync(path.join(mainDir, 'native'), path.join(appDir, 'native'), { recursive: true, filter: f => !/[\\/](source|linux-x64)$/.test(f) })
  fs.copyFileSync(path.join(here, 'probe.cjs'), path.join(appDir, 'probe.cjs'))
  const settings = path.join(data, 'appData/woke-poe-trade/apt-data')
  fs.mkdirSync(settings, { recursive: true })
  fs.writeFileSync(path.join(settings, 'woke-app.json'), JSON.stringify({ wizardShown: true, game, gameChosen: true, autoUpdate: false }))

  console.log(`\n${title}${hidden ? ' (hidden desktop)' : ''}`)
  let failed = 0
  const check = (ok, what, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok   ' : 'WRONG'} ${what}${ok || !more ? '' : `: ${more}`}`) }

  const desk = spawn(deskExe, [], { stdio: ['pipe', 'pipe', 'inherit'] })
  const lines = readline.createInterface({ input: desk.stdout })[Symbol.asyncIterator]()
  let deskLost = false
  const ask = async (...parts) => {
    if (stopped) throw new Error('stopped by Ctrl+C')
    if (deskLost) throw new Error('the stand-in stopped answering')
    desk.stdin.write(parts.join('\t') + '\n')
    // An answer that comes late would be taken for the next one's: give up on it.
    const { value } = await within(10000, parts[0], lines.next()).catch(e => { deskLost = true; throw e })
    const answer = JSON.parse(value ?? '{"error":"the stand-in is gone"}')
    if (answer.error) throw new Error(`${parts[0]}: ${answer.error}`)
    return answer.ok
  }
  const app = spawn(path.join(mainDir, 'node_modules/electron/dist/electron.exe'), [appDir], {
    env: { ...process.env, WOKE_GAME_TEST_DATA: data, ELECTRON_RUN_AS_NODE: undefined, VITE_DEV_SERVER_URL: '' }, stdio: ['ignore', 'pipe', 'pipe']
  })
  let log = ''
  app.stdout.on('data', d => { log += d }); app.stderr.on('data', d => { log += d })
  const door = async (what, body = {}) => {
    const port = fs.readFileSync(path.join(data, 'door'), 'utf8')
    const answer = await (await fetch(`http://127.0.0.1:${port}/${what}`, { method: 'POST', body: JSON.stringify(body), signal: AbortSignal.timeout(10000) })).json()
    if (answer.error) throw new Error(`app ${what}: ${answer.error}`)
    return answer.ok
  }
  // Asks until it's so, 5 seconds at most.
  const until = async (f, ms = 5000) => {
    const end = Date.now() + ms
    let last
    do {
      try { last = await f(); if (last === true) return { ok: true, last } } catch (e) { last = String(e) }
      await wait(100)
    } while (Date.now() < end && !stopped)
    return { ok: false, last: JSON.stringify(last) }
  }
  const expect = async (what, f, ms) => { const r = await until(f, ms); check(r.ok, what, r.last) }
  const overlay = async () => (await ask('windows', app.pid)).find(w => w.topmost)
  // Within 2 pixels: Electron rounds to whole units at 125 % and the like.
  const near = (a, b) => ['x', 'y', 'width', 'height'].every(k => Math.abs(a[k] - b[k]) <= 2)
  const onGame = async () => {
    const o = await overlay()
    const g = await ask('picture', 'game')
    return (o && near(o.rect, g)) || { overlay: o?.rect ?? 'hidden', game: g }
  }
  const HOTKEYS = ['Shift+Space', 'CommandOrControl+D']
  const hotkeys = async (on) => { const r = await door('registered', { keys: HOTKEYS }); return r.every(x => x === on) || r }
  const inFront = async (who) => { const w = await ask('inFront'); return w === who || w }

  try {
    const up = await until(async () => (await door('state')).loaded, 60000)
    check(up.ok, 'the app starts and its page loads', `${up.last}\n${log.slice(-1500)}`)
    if (!up.ok) return failed
    const state = await door('state')
    check(path.resolve(state.userData).startsWith(path.resolve(data)), 'it uses the empty test settings', state.userData)
    await ask('app', app.pid)
    const area = await ask('screen')
    const at = (x, y, w, h) => [area.x + x, area.y + y, w, h]
    await ask('open', 'game', title, ...at(80, 60, 1000, 700))
    await ask('item', 'game', itemFile)
    const picture = await ask('picture', 'game')
    check(picture.width > 900 && picture.height > 600, 'the stand-in game opens', JSON.stringify(picture))
    if (hidden) {
      check(Array.isArray(await ask('windows', app.pid)) && Array.isArray(await door('registered', { keys: HOTKEYS })), 'the test can see windows and hotkeys')
      return failed
    }
    await ask('keepClipboard')
    if (!(await until(() => inFront('game'))).ok) await ask('restore', 'game')

    await expect('the overlay finds the game and covers it exactly', onGame, 8000)
    await expect('the game keeps focus', () => inFront('game'))
    await expect('clicks go through the overlay to the game', async () => (await overlay())?.clickThrough)
    await expect('hotkeys are on', () => hotkeys(true))

    await ask('move', 'game', ...at(260, 140, 1000, 700))
    await expect('the overlay follows a move', onGame)
    await ask('move', 'game', ...at(200, 100, 1160, 640))
    await expect('the overlay follows a resize', onGame)

    await ask('got', 'game')
    await ask('press', 'Shift+Space')
    await expect('Shift + Space opens the overlay and gives it focus', () => inFront('app'))
    await expect('and it takes clicks', async () => (await overlay())?.clickThrough === false)
    await ask('press', 'Shift+Space')
    await expect('Shift + Space again gives focus back to the game', () => inFront('game'))
    await expect('and clicks go to the game again', async () => (await overlay())?.clickThrough)
    check(!(await ask('got', 'game')).some(k => k.startsWith('Space')), 'the game never got the Space')
    await ask('press', 'Shift+Space')
    await until(() => inFront('app'))
    await ask('press', 'Escape')
    await expect('Escape gives focus back too', () => inFront('game'))
    await expect('hotkeys are back on', () => hotkeys(true))

    await ask('got', 'game')
    await ask('press', 'Ctrl+D')
    await expect('Ctrl + D copies the item from the game', async () => { const g = await ask('got', 'game'); return g.some(k => /^C\+/.test(k)) || g })
    const name = fs.readFileSync(itemFile, 'utf8').split(/\r?\n/)[2]
    await expect(`and the price check opens for it (${name})`, () => door('shows', { text: name }), 8000)
    check((await ask('held')).length === 0, 'no key is left held down')
    if ((await ask('inFront')) !== 'game') { await ask('press', 'Escape'); await until(() => inFront('game')) }

    await ask('open', 'other', 'Some other program', ...at(400, 200, 600, 400))
    await expect('another program in front hides the overlay', async () => !(await overlay()))
    await expect('and lets go of the hotkeys', () => hotkeys(false))
    await until(() => inFront('other'))
    await ask('got', 'other')
    await ask('press', 'Ctrl+D')
    await expect('which then reach that program', async () => (await ask('got', 'other')).some(k => /^D\+/.test(k)))
    await ask('front', 'game')
    await expect('back in the game, the overlay is back on it', onGame)
    await expect('and so are the hotkeys', () => hotkeys(true))

    await ask('min', 'game')
    await expect('minimising the game hides the overlay', async () => !(await overlay()))
    await expect('and lets go of the hotkeys', () => hotkeys(false))
    await ask('restore', 'game')
    await expect('restoring it brings the overlay back on it', onGame)
    await expect('and the hotkeys', () => hotkeys(true))

    await ask('close', 'game')
    await expect('closing the game hides the overlay', async () => !(await overlay()))
    await expect('and lets go of the hotkeys', () => hotkeys(false))
    await ask('open', 'game', title, ...at(120, 90, 1100, 720))
    await expect('a game started again gets the overlay too', onGame, 8000)
    await expect('and the hotkeys', () => hotkeys(true))
    check((await ask('held')).length === 0, 'no key is left held down at the end')
  } catch (e) {
    check(false, 'the test ran to the end', String(e))
  } finally {
    await door('quit').catch(() => {})
    for (let i = 0; i < 50 && app.exitCode === null; i++) await wait(100)
    if (!hidden) check(app.exitCode === 0, 'the app quits by itself', `exit ${app.exitCode}`)
    if (app.exitCode === null) app.kill()
    desk.stdin.write('quit\n')
    for (let i = 0; i < 30 && desk.exitCode === null; i++) await wait(100)
    if (desk.exitCode === null) desk.kill()
  }
  console.log(failed ? `${failed} wrong` : 'all right')
  if (failed) console.log(log.slice(-2500))
  return failed
}
