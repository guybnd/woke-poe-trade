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
// keys: it only checks that the app starts, a price check opens for an item handed to
// it, and the test can talk to everything.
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
  poe1: { title: 'Path of Exile', item: 'items/rare-ring.txt', line: 'Adds 7 to 13 Physical Damage to Attacks', league: (config, list) => { config.leagueId = 'Standard'; config.woke.leagues = list } },
  poe2: { title: 'Path of Exile 2', item: 'poe2/RareFocus.txt', line: '+75 to maximum Energy Shield', league: (config, list) => { config.woke.poe2 = { ...config.woke.poe2, leagueId: 'Standard', leagues: list } } }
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
  const { item, line, league } = GAMES[game]
  // Another copy of the app that waits for the real title can stay open.
  const title = process.env.WOKE_TEST_TITLE ? `${process.env.WOKE_TEST_TITLE} ${game.slice(-1)}` : GAMES[game].title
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
  if (process.env.WOKE_C_LOG) fs.copyFileSync(path.join(here, 'logging.node'), path.join(appDir, 'native/overlay-window/prebuilds/win32-x64/electron-overlay-window.node'))
  fs.copyFileSync(path.join(here, 'probe.cjs'), path.join(appDir, 'probe.cjs'))
  const settings = path.join(data, 'appData/woke-poe-trade/apt-data')
  fs.mkdirSync(settings, { recursive: true })
  fs.writeFileSync(path.join(settings, 'woke-app.json'), JSON.stringify({ wizardShown: true, game, gameChosen: true, autoUpdate: false }))

  console.log(`\n${title}${hidden ? ' (hidden desktop)' : ''}`)
  let failed = 0
  const check = (ok, what, more = '') => { if (!ok) failed++; console.log(`@${Date.now()} ${ok ? 'ok   ' : 'WRONG'} ${what}${ok || !more ? '' : `: ${more}`}`) }

  const desk = spawn(deskExe, [], { stdio: ['pipe', 'pipe', 'inherit'] })
  const lines = readline.createInterface({ input: desk.stdout })[Symbol.asyncIterator]()
  let deskLost = false
  const ask = async (...parts) => {
    if (stopped) throw new Error('stopped by Ctrl+C')
    if (deskLost) throw new Error('the stand-in stopped answering')
    if (!['windows', 'inFront', 'got', 'held', 'picture'].includes(parts[0])) console.log(`@${Date.now()} DO ${parts[0]} ${parts[0] === 'item' ? '' : parts.slice(1).join(' ')}`)
    desk.stdin.write(parts.join('\t') + '\n')
    // An answer that comes late would be taken for the next one's: give up on it.
    const { value } = await within(10000, parts[0], lines.next()).catch(e => { deskLost = true; throw e })
    const answer = JSON.parse(value ?? '{"error":"the stand-in is gone"}')
    if (answer.error) throw new Error(`${parts[0]}: ${answer.error}`)
    return answer.ok
  }
  const start = () => spawn(path.join(mainDir, 'node_modules/electron/dist/electron.exe'), [appDir], {
    env: { ...process.env, WOKE_GAME_TEST_DATA: data, WOKE_DIAG: process.env.WOKE_C_LOG, ELECTRON_RUN_AS_NODE: undefined, VITE_DEV_SERVER_URL: '' }, stdio: ['ignore', 'pipe', 'pipe']
  })
  let app = start()
  let log = ''
  const listen = () => { app.stdout.on('data', d => { log += d }); app.stderr.on('data', d => { log += d }) }
  listen()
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
  // Electron places windows in whole units of the display's scale: at 150 % each
  // edge can be up to 1.5 pixels out, so a size up to 3.
  let scale = 1
  const near = (a, b) => ['x', 'y', 'width', 'height'].every(k => Math.abs(a[k] - b[k]) <= 2 * scale)
  const onGame = async () => {
    const o = await overlay()
    const g = await ask('picture', 'game')
    return (o && near(o.rect, g)) || { overlay: o?.rect ?? 'hidden', game: g }
  }
  const gone = async () => { const o = await overlay(); return !o || { still: o } }
  const HOTKEYS = ['Shift+Space', 'CommandOrControl+D']
  const hotkeys = async (on) => { const r = await door('registered', { keys: HOTKEYS }); return r.every(x => x === on) || r }
  const inFront = async (who) => { const w = await ask('inFront'); return w === who || w }

  try {
    const up = await until(async () => (await door('state')).loaded, 60000)
    check(up.ok, 'the app starts and its page loads', `${up.last}\n${log.slice(-1500)}`)
    if (!up.ok) return failed
    // The price check needs a league. The app reads the list online and keeps
    // the last one, so offline a second start with a kept one has it.
    const configFile = path.join(settings, 'config.json')
    await door('save')
    const saved = await until(async () => !!JSON.parse(fs.readFileSync(configFile, 'utf8')).woke)
    check(saved.ok, 'it saves its settings', saved.last)
    await door('quit')
    const quit = await until(() => app.exitCode === 0)
    check(quit.ok, 'it quits by itself', `exit ${app.exitCode}`)
    if (!saved.ok || !quit.ok) return failed
    const config = JSON.parse(fs.readFileSync(configFile, 'utf8'))
    league(config, { list: ['Standard'], known: ['Standard'] })
    if (process.env.WOKE_TEST_TITLE) config.windowTitle = title
    fs.writeFileSync(configFile, JSON.stringify(config))
    fs.rmSync(path.join(data, 'door'))
    app = start(); listen()
    const again = await until(async () => (await door('state')).loaded, 60000)
    check(again.ok, 'and starts again with them', `${again.last}\n${log.slice(-1500)}`)
    if (!again.ok) return failed
    const state = await door('state')
    scale = state.scale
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
      await door('copied', { text: fs.readFileSync(itemFile, 'utf8') })
      await expect(`a copied item opens the price check (${line})`, () => door('shows', { text: line }), 8000)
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

    if (process.env.STRESS) {
      const load = Array.from({ length: Number(process.env.LOAD) }, () => spawn(process.execPath, ['-e', 'const e = Date.now() + 240000; while (Date.now() < e);'], { stdio: 'ignore' }))
      const quick = async (what, i, f) => { const end = Date.now() + 1500; let r; while ((r = await f()) !== true && Date.now() < end) await wait(5); if (r !== true) check(false, `${what} #${i}`, JSON.stringify(r)); return r === true }
      try {
        await ask('open', 'other', 'Some other program', ...at(400, 200, 600, 400)); await ask('front', 'game'); await quick('back', -1, onGame)
        for (let i = 0; i < 300; i++) {
          await ask('press', i % 3 ? 'Shift+Space' : 'Ctrl+D')
          await until(() => inFront('app'), 1000)
          if (await ask('inFront') === 'app') { await ask('press', 'Escape'); await quick('game in front', i, () => inFront('game')) }
          await wait([0, 30, 100, 200, 250][i % 5])
          await ask('front', 'other'); await quick('HIDE', i, gone)
          await ask('front', 'game'); await quick('back', i, onGame)
        }
      } finally { load.forEach(l => l.kill()) }
      return failed
    }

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
    await expect(`and the price check opens for it (${line})`, () => door('shows', { text: line }), 8000)
    check((await ask('held')).length === 0, 'no key is left held down')
    if ((await ask('inFront')) !== 'game') { await ask('press', 'Escape'); await until(() => inFront('game')) }

    await ask('open', 'other', 'Some other program', ...at(400, 200, 600, 400))
    await expect('another program in front hides the overlay', gone)
    await expect('and lets go of the hotkeys', () => hotkeys(false))
    await until(() => inFront('other'))
    await ask('got', 'other')
    await ask('press', 'Ctrl+D')
    await expect('which then reach that program', async () => (await ask('got', 'other')).some(k => /^D\+/.test(k)))
    await ask('front', 'game')
    await expect('back in the game, the overlay is back on it', onGame)
    await expect('and so are the hotkeys', () => hotkeys(true))

    if (process.env.REPLAY) {
      // The same again in this start: price check, Escape, a moment in the game, another program.
      for (const pause of [0, 60, 120, 220]) {
        await ask('press', 'Ctrl+D')
        await until(() => inFront('app'), 1500)
        await wait(250)
        if ((await ask('inFront')) !== 'game') { await ask('press', 'Escape'); await until(() => inFront('game')) }
        await wait(pause)
        await ask('front', 'other')
        await expect(`another program hides the overlay again (${pause})`, gone, 1500)
        await ask('front', 'game')
        await expect('and the game brings it back again', onGame, 3000)
      }
      return failed
    }

    await ask('min', 'game')
    await expect('minimising the game hides the overlay', gone)
    await expect('and lets go of the hotkeys', () => hotkeys(false))
    await ask('restore', 'game')
    await expect('restoring it brings the overlay back on it', onGame)
    await expect('and the hotkeys', () => hotkeys(true))

    // The last key went to the game, so Windows refuses the overlay the front,
    // and Electron calls it focused all the same.
    await ask('press', 'Ctrl+C')
    await door('askFront')
    await wait(200)
    if (await ask('inFront') === 'game') {
      check((await door('state')).focused, 'Windows refuses the overlay the front, Electron says it has it')
      await ask('front', 'other')
      await expect('another program still hides the overlay', gone)
      await ask('front', 'game')
      await expect('and the game brings it back', onGame)
      await ask('min', 'game')
      await expect('and minimising the game still hides it', gone)
      await ask('restore', 'game')
      await expect('and restoring it brings it back', onGame)
      await ask('press', 'Shift+Space')
      await expect('and Shift + Space still opens it', () => inFront('app'))
      await expect('and it takes clicks again', async () => (await overlay())?.clickThrough === false)
      await ask('press', 'Escape')
      await expect('and Escape still closes it', () => inFront('game'))
    } else {
      check(false, 'Windows refuses the overlay the front', 'it gave it, so what follows a refusal was not checked')
      await ask('front', 'game')
    }

    await ask('close', 'game')
    await expect('closing the game hides the overlay', gone)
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
  console.log(log)
  return failed
}
