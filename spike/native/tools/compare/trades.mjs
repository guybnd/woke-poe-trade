// Memory and opening time of Trades and Trade searches, today's app against native, in both games.
//   node tools/compare/trades.mjs <today's exe> <native exe> <press exe> <out folder> [rounds, 2]
// Today's exe is the comparison's copy, with own-folder.js in it: any other is refused. Settings, offers and saved
// searches are made up here, each start has a folder of its own in the out folder, and no search is opened, so
// nobody asks the trade site anything. Memory is all of an app's processes, "own" and "in use": a minute after the
// start, with both windows open, and a minute and a quarter after both were shut. A window counts as open once its
// rows are there: by the page in today's app, by what the app says it drew in native, which it says after drawing.
// It takes the keyboard and the mouse. PoE and today's app must be closed and the screen unlocked. About 25 minutes.
// It ends with a table (trades.md) and fails when native isn't lower and sooner in everything.
import fs from 'node:fs'
import net from 'node:net'
import path from 'node:path'
import { spawn, execFileSync } from 'node:child_process'
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))
const native = path.resolve(import.meta.dirname, '../..')
const TOOLS = [{ type: 'woke-trade', name: 'trades', row: '[data-offer]', place: /^offer-/ }, { type: 'woke-trade-searches', name: 'trade searches', row: '[data-row^="s:"]', place: /^saved-\d/ }]
export const APPS = ['native', 'today']
const REST = 60_000, SHUT = 75_000

/** What both apps start with: twelve offers and forty searches of the played game. */
export function settings (game, dir) {
  const c = JSON.parse(fs.readFileSync(path.join(native, `crates/settings/data/poe${game}.json`), 'utf8')).default
  c.woke = { ...c.woke, setupDone: true }
  c.windowTitle = title(game)
  for (const [at, n] of [[c, 1], [(c.woke.poe2 ??= {}), 2]]) { at.clientLog = path.join(dir, `Client${n}.txt`); at.gameConfig = path.join(dir, `game${n}.ini`) }
  const add = w => { c.widgets = c.widgets.filter(o => o.wmType !== w.wmType); c.widgets.push({ wmId: Math.max(0, ...c.widgets.map(o => o.wmId)) + 1, wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], ...w }) }
  const list = { levelling: true, entries: Array.from({ length: 40 }, (_, i) => ({ id: i + 1, name: `Search ${i + 1}`, url: `http://127.0.0.1:9/${i}`, category: ['Rings', 'Belts', 'Maps', ''][i % 4], pinned: false, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null })) }
  add({ wmType: 'woke-trade', wmTitle: 'Trades', anchor: { pos: 'tr', x: 98, y: 15 }, stepHotkey: null, busyHotkey: null, skipHotkey: null, ping: false, trackBuying: true, tab: 'offers' })
  add({ wmType: 'woke-trade-searches', wmTitle: 'Trade searches', anchor: { pos: 'tl', x: 10, y: 12 }, followLeague: false, ...(game === 2 ? { entries: [], poe2: list } : list) })
  return c
}
const title = game => `Woke trades test ${game}`
/** Twelve whispers of now, as the game writes them. */
export function whispers (game, now = new Date()) {
  const two = v => String(v).padStart(2, '0'), at = `${now.getFullYear()}/${two(now.getMonth() + 1)}/${two(now.getDate())} ${two(now.getHours())}:${two(now.getMinutes())}:${two(now.getSeconds())}`
  return Array.from({ length: 12 }, (_, i) => `${at} ${now.getTime() % 1e9} cff94598 [INFO Client 21088] @From Memory_buyer_${i}: Hi, I would like to buy your ${game === 1 ? 'Tabula Rasa Simple Robe listed for 5 chaos' : 'Tabula Rasa Garment listed for 5 exalted'} in Standard (stash tab "Sale"; position: left ${i + 1}, top 2)\r\n`).join('')
}
const middle = l => l.toSorted((a, b) => a - b)[Math.floor(l.length / 2)]
/** The table, and what isn't better in native. A number that is missing is not better. */
export function table (rows) {
  const out = ['| Game | What | Native | Today |', '|---|---|---|---|'], worse = []
  const of = (game, app, k) => { const l = rows.filter(r => r.game === game && r.app === app && Number.isFinite(r[k])).map(r => r[k]); return l.length ? middle(l) : null }
  for (const game of [1, 2]) {
    for (const [k, name, unit] of [['restOwn', 'own memory at rest', 'MB'], ['bothOwn', 'own memory, both open', 'MB'], ['bothSet', 'in use, both open', 'MB'], ['shutOwn', 'own memory, both used and shut', 'MB'], ['shutSet', 'in use, both used and shut', 'MB'], ...TOOLS.flatMap(t => [[`${t.type} first`, `${t.name}, opened the first time`, 'ms'], [`${t.type} again`, `${t.name}, opened again`, 'ms']])]) {
      const [n, t] = APPS.map(a => of(game, a, k)), said = v => (v === null ? 'NOT MEASURED' : `${v} ${unit}`)
      out.push(`| PoE ${game} | ${name} | ${said(n)} | ${said(t)} |`)
      if (n === null || t === null || n >= t) worse.push(`PoE ${game}: ${name}`)
    }
  }
  return { text: [...out, '', worse.length ? `NOT PASSED: ${worse.join('; ')}.` : 'PASSED: native is lower and sooner in all of it, in both games.'].join('\n'), fine: !worse.length }
}

const free = () => new Promise(resolve => { const s = net.createServer().listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => resolve(port)) }) })
/** One start of one app. `bar`: where All tools is, as native said it. */
async function play ({ app, game, round, exe, press, out, bar }) {
  const dir = path.join(out, `${app}-poe${game}-${round}`), data = app === 'today' ? path.join(dir, 'appdata/woke-poe-trade') : dir, shots = path.join(dir, 'shots'), port = await free()
  for (const d of [path.join(data, 'apt-data'), shots, path.join(dir, 'items'), path.join(dir, 'user'), path.join(dir, 'documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile')]) fs.mkdirSync(d, { recursive: true })
  const c = settings(game, dir), log = game === 2 ? c.woke.poe2.clientLog : c.clientLog
  for (const n of [1, 2]) { fs.writeFileSync(path.join(dir, `Client${n}.txt`), ''); fs.writeFileSync(path.join(dir, `game${n}.ini`), '[DISPLAY]\r\nborderless_windowed_fullscreen=true\r\nfullscreen=false\r\n') }
  fs.writeFileSync(path.join(data, 'apt-data/config.json'), JSON.stringify(c))
  fs.writeFileSync(path.join(data, 'apt-data/woke-app.json'), JSON.stringify({ wizardShown: true, autoUpdate: false, crashPrompt: false, game: `poe${game}`, gameChosen: true }))
  // Each app gets only its own folders.
  const env = { WOKE_NATIVE_DATA: path.join(native, '../../renderer/public'), WOKE_NATIVE_PAGE: path.join(native, '../../renderer/dist'), WOKE_NATIVE_ASSETS: path.join(native, 'out/assets'), ...process.env, WOKE_NO_SEARCH: '1', WOKE_FADE: '0', WOKE_NATIVE_KEPT: dir, WOKE_TEST_HOME: path.join(dir, 'user'), WOKE_USER_DATA: dir }
  delete env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS
  const cmd = app === 'today' ? [exe, '--no-updates', '--force-prefers-reduced-motion', `--remote-debugging-port=${port}`] : [exe, '--log', '--title', title(game)]
  const p = spawn(press, [title(game), path.join(dir, 'items'), shots, 'drive', '4000', '--', ...cmd], { env, stdio: ['pipe', 'pipe', 'inherit'] })
  const waiting = [], lines = fs.createWriteStream(path.join(dir, 'log.txt'))
  let places = [], over = false
  createInterface({ input: p.stdout }).on('line', l => {
    lines.write(l + '\n')
    if (l.startsWith('did ')) return waiting.shift()?.(l.split(' ').slice(2).join(' '))
    const w = /app: overlay where (\{.*\})$/.exec(l)
    if (w) try { places = JSON.parse(w[1]).areas } catch {}
  })
  p.on('exit', () => { over = true; while (waiting.length) waiting.shift()('gone') })
  const act = async line => { if (over) throw new Error(`${app} ended`); const told = await new Promise(resolve => { waiting.push(resolve); p.stdin.write(line + '\n') }); if (told === 'gone') throw new Error(`${app} ended at "${line}"`); return told }
  const until = async (what, ms) => { for (const end = Date.now() + ms; ;) { const v = await what(); if (v || Date.now() > end || over) return v; await sleep(10) } }
  // Today's page is only asked while a window opens or shuts: a debugger that stays would count as its memory.
  let ws = null, id = 0
  const asks = new Map()
  const page = async () => {
    if (app !== 'today' || ws) return
    const all = await (await fetch(`http://127.0.0.1:${port}/json`)).json(), t = all.find(t => t.type === 'page' && !/devtools|setup/.test(t.url))
    if (!t) throw new Error("today's page never came up")
    ws = new WebSocket(t.webSocketDebuggerUrl)
    await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new Error("today's page can't be asked")) })
    ws.onmessage = m => { const d = JSON.parse(m.data); asks.get(d.id)?.(d.result?.result?.value); asks.delete(d.id) }
  }
  const leave = () => { ws?.close(); ws = null }
  const js = expression => new Promise(resolve => { asks.set(++id, resolve); ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression, returnByValue: true } })) })
  const box = (t, find) => js(`(() => { const e = document.querySelector('#overlay-window > [data-wm-type="${t.type}"]'); if (!e || document.visibilityState !== 'visible' || getComputedStyle(e).display === 'none') return null; const b = ${find}, r = b?.getBoundingClientRect(), z = devicePixelRatio; return r?.width ? [r.x * z, r.y * z, r.width * z, r.height * z] : null })()`)
  const mid = b => `${Math.round(b[0] + b[2] / 2)} ${Math.round(b[1] + b[3] / 2)}`
  /** The first row of a window that is open, and its button to shut it. */
  const drawn = (t, name) => { const w = places.find(a => a[0] === t.type)?.[1]; return w && places.find(([n, b]) => (name instanceof RegExp ? name.test(n) : n === name) && b[0] >= w[0] && b[0] < w[0] + w[2] && b[1] >= w[1] && b[1] < w[1] + w[3])?.[1] }
  const open = t => (app === 'today' ? box(t, `e.querySelector('${t.row}')`) : drawn(t, t.place))
  const shutter = t => (app === 'today' ? box(t, "[...e.querySelectorAll('button')].find(b => /^(close|hide)/i.test(b.title || b.getAttribute('aria-label') || '') && b.getBoundingClientRect().width)") : drawn(t, 'close'))
  const overlay = async on => { for (let i = 0; i < 3 && (await act('front') === 'true') === on; i++) { await act('key Shift+Space'); await sleep(600) } if ((await act('front') === 'true') === on) throw new Error(`the overlay didn't ${on ? 'open' : 'shut'}`) }
  const show = async t => {
    await overlay(true)
    if (app === 'native') bar = await until(() => places.find(a => a[0] === 'all-tools')?.[1], 5000)
    if (!bar) throw new Error('no place of All tools')
    await act(`click ${mid(bar)}`); await sleep(450)
    await act(`type ${t.name}`); await sleep(400)
    if (await open(t)) throw new Error(`${t.name} was open already`)
    const from = Date.now()
    await act('key Enter')
    if (!await until(() => open(t), 10_000)) throw new Error(`${t.name} never showed its rows in ${app}`)
    return Date.now() - from
  }
  const hide = async t => { const b = await shutter(t); if (!b) throw new Error(`${t.name} has no button to shut it in ${app}`); await act(`click ${mid(b)}`); if (!await until(async () => !await open(t), 3000)) throw new Error(`${t.name} didn't shut in ${app}`); await sleep(400) }
  const row = { app, game, round }
  const memory = async when => { const [set, own] = (await act('memory')).split(' ').map(Number); if (!(own > 0)) throw new Error('no memory was read'); row[`${when}Own`] = own; row[`${when}Set`] = set }
  try {
    await act('front')
    await sleep(3000)
    fs.appendFileSync(log, whispers(game))
    await sleep(REST)
    await memory('rest')
    await page()
    for (const t of TOOLS) { row[`${t.type} first`] = await show(t); await sleep(700); if (round === 1) await act(`shot ${t.type}`); await hide(t) }
    const again = Object.fromEntries(TOOLS.map(t => [t.type, []]))
    for (let i = 0; i < 5; i++) for (const t of TOOLS) { again[t.type].push(await show(t)); await sleep(500); await hide(t) }
    for (const t of TOOLS) row[`${t.type} again`] = middle(again[t.type])
    for (const t of TOOLS) { await show(t); await sleep(500) }
    if (round === 1) await act('shot both')
    leave()
    await sleep(8000)
    await memory('both')
    await page()
    for (const t of TOOLS) await hide(t)
    await overlay(false)
    leave()
    await sleep(SHUT)
    await memory('shut')
  } finally {
    leave()
    // Only what was started here: press ends the app it started, and its helpers.
    if (!over) p.stdin.write('quit\n')
    await until(() => over, 15_000)
    if (!over) p.kill()
    lines.end()
  }
  return { row, bar }
}

async function main ([today, own, press, out, rounds = '2']) {
  if (!out) throw new Error("today's exe, the native exe, press.exe and an out folder are needed")
  ;[today, own, press, out] = [today, own, press, out].map(f => path.resolve(f))
  const running = execFileSync('tasklist', ['/FO', 'CSV', '/NH'], { encoding: 'utf8' }).toLowerCase()
  if (running.includes('"pathofexile')) throw new Error('Path of Exile is running: close it first.')
  if (running.includes('"logonui.exe"')) throw new Error('The screen is locked.')
  for (const f of [today, own]) if (running.includes(`"${path.basename(f).toLowerCase()}"`)) throw new Error(`${path.basename(f)} is running: close it first.`)
  // Without this in it, today's app would use the player's own folder.
  if (!fs.readFileSync(path.join(path.dirname(today), 'resources/app.asar')).includes('if (!own) process.exit(3)')) throw new Error("This copy of today's app isn't the comparison's: own-folder.js isn't in it.")
  if (fs.existsSync(out) && fs.readdirSync(out).length) throw new Error(`${out} isn't empty: give a new folder.`)
  const rows = []
  let bar = null, note = ''
  try {
    // Native first: it says where All tools is, and today's bar is at the same place.
    for (let round = 1; round <= +rounds; round++) for (const game of [1, 2]) for (const app of APPS) {
      const did = await play({ app, game, round, exe: app === 'today' ? today : own, press, out, bar })
      ;({ bar } = did)
      rows.push(did.row)
      console.log(JSON.stringify(did.row))
      await sleep(3000)
    }
  } catch (e) { note = `Stopped early: ${e.message}` }
  const { text, fine } = table(rows)
  fs.mkdirSync(out, { recursive: true })
  fs.writeFileSync(path.join(out, 'trades.md'), `${text}\n${note}\n`)
  console.log(`${text}\n${note}`)
  process.exitCode = fine && !note ? 0 : 1
}
if (process.argv[1] && import.meta.url === pathToFileURL(fs.realpathSync(process.argv[1])).href) await main(process.argv.slice(2))
