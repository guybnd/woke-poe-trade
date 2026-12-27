// Today's app and crates/setup on the same made-up folders and messages:
// answers, messages for the page, log lines, what was asked of the desktop and
// every file left on disk. compare.mjs <today.js> <serve> <work folder>
// compare.mjs --count only counts the cases, and how many are different ones.
import { spawn } from 'child_process'
import fs from 'fs'
import path from 'path'
import readline from 'readline'
import { createRequire } from 'module'
import { gunzipSync } from 'zlib'
import { isDeepStrictEqual } from 'util'

const counting = process.argv[2] === '--count'
const [js, serve, work] = counting ? [] : process.argv.slice(2).map(p => path.resolve(p))
const here = path.dirname(new URL(import.meta.url).pathname)
const electron = createRequire(new URL('../../../../main/package.json', import.meta.url))('electron')
const sleep = (ms) => new Promise(resolve => setTimeout(resolve, ms))
const ENDS = { config: 'config', flushed: 'flushed', settled: 'settled', prefs: 'prefs', setPrefs: 'prefs', gameStarted: 'game', maybeSetup: 'maybe', setupClosed: 'closed', quit: 'quit' }

class Side {
  constructor (name, cmd, args, env = {}) {
    this.name = name
    this.kept = path.join(work, name)
    this.heard = []
    this.n = 0
    this.proc = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'inherit'], env: { ...process.env, ...env } })
    this.proc.on('exit', (code) => { if (!this.over) { console.error(`${name} ended with ${code}`); process.exit(1) } })
    readline.createInterface({ input: this.proc.stdout, crlfDelay: Infinity }).on('line', (l) => { this.heard.push(JSON.parse(l)); this.wake?.() })
  }

  send (m) { this.proc.stdin.write(JSON.stringify(m) + '\n') }
  // The first message that fits, from `from` on.
  async until (fits, what) {
    const end = Date.now() + 20_000
    let i = this.from
    for (;;) {
      for (; i < this.heard.length; i++) if (fits(this.heard[i])) return this.heard[i]
      const left = end - Date.now()
      if (left <= 0) throw new Error(`${this.name} never answered ${what}`)
      await new Promise(resolve => { this.wake = resolve; setTimeout(resolve, left) })
    }
  }

  async run (steps) {
    fs.rmSync(this.kept, { recursive: true, force: true })
    fs.mkdirSync(this.kept, { recursive: true })
    this.heard = []
    for (const step of steps) {
      this.from = this.heard.length
      if (step.files) this.put(step.files)
      else if (step.do) step.do(this.kept)
      else if (step.wait) await sleep(step.wait)
      else {
        const m = JSON.parse(JSON.stringify(step).replaceAll('<kept>', this.kept))
        if (m.start) m.start = { kept: this.kept, running: [], ...m.start }
        if (m.ask) m.ask.id = ++this.n
        const id = this.n
        this.send(m)
        if (m.start) await this.until(x => x.name === 'ready', 'start')
        // The answers to a page's flush come from the comparison itself.
        else if (m.ask && !step.open) await this.until(x => x.name === 'answer' && x.payload.id === id, m.ask.op)
        else if (!m.ask) {
          const end = Object.keys(m).map(k => ENDS[k]).find(Boolean)
          if (end && !step.open) await this.until(x => x.name === end, end)
        }
        if (step.then) await sleep(step.then)
      }
    }
    await sleep(30)
    return { heard: this.heard, files: this.tree() }
  }

  put (files) {
    for (const [name, text] of Object.entries(files)) {
      const at = path.join(this.kept, name)
      fs.mkdirSync(path.dirname(at), { recursive: true })
      if (text === null) fs.mkdirSync(at)
      else fs.writeFileSync(at, typeof text === 'string' ? text.replaceAll('<kept>', this.kept) : text)
      // The same age on both sides, for path-stat.
      if (text !== null) fs.utimesSync(at, 1700000000.123, 1700000000.123)
    }
  }

  tree () {
    const out = {}
    const walk = (dir, at) => {
      for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
        const p = path.join(dir, e.name)
        fs.chmodSync(p, e.isDirectory() ? 0o755 : 0o644)
        const name = at + e.name.replace(/\d{13}/, '<time>')
        if (e.isDirectory()) { out[name + '/'] = 'folder'; walk(p, name + '/') } else out[name] = fs.readFileSync(p, 'utf8')
      }
    }
    walk(this.kept, '')
    return Object.fromEntries(Object.entries(out).sort(([a], [b]) => a < b ? -1 : 1))
  }

  async end () { this.over = true; this.proc.stdin.end(); await new Promise(resolve => this.proc.once('exit', resolve)) }
}

const today = counting ? null : new Side('today', electron, [path.join(here, 'host.cjs'), js], { ELECTRON_RUN_AS_NODE: '1' })
const native = counting ? null : new Side('native', serve, [])
let cases = 0
let bad = 0
const by = {}
// Each case as it is played, whatever its name.
const met = {}
const shown = {}

// What the two may say in another order: the disk's own thread against the page's.
const LANES = [
  (m) => m.name === 'log',
  (m) => m.name === 'desk',
  (m) => m.name.startsWith('MAIN->CLIENT'),
  (m) => m.name === 'answer',
  (m) => !['log', 'desk', 'answer'].includes(m.name) && !m.name.startsWith('MAIN->CLIENT')
]
function clean (r, kept) {
  const plain = (v) => JSON.parse(JSON.stringify(v ?? null).replaceAll(kept, '<kept>').replace(/\d{13}(?=\.json|\b-)/g, '<time>'))
  return { lanes: LANES.map(l => plain(r.heard.filter(l))), files: plain(r.files) }
}

async function same (area, what, steps) {
  ;(met[area] ??= new Set()).add(JSON.stringify(steps, (_, v) => typeof v === 'function' ? String(v) : v))
  if (counting) { cases++; by[area] = (by[area] ?? 0) + 1; return }
  const [a, b] = await Promise.all([today.run(steps), native.run(steps)])
  const [t, n] = [clean(a, today.kept), clean(b, native.kept)]
  cases++
  by[area] = (by[area] ?? 0) + 1
  if (isDeepStrictEqual(t, n) && JSON.stringify(t) === JSON.stringify(n)) return
  bad++
  shown[area] = (shown[area] ?? 0) + 1
  if (shown[area] > 3) return
  console.log(`DIFFERENT ${area}: ${what}`)
  const tell = (where, x, y) => {
    const [a, b] = [x, y].map(v => JSON.stringify(v) ?? 'nothing')
    if (a === b) return
    let i = 0
    while (a[i] === b[i]) i++
    console.log(`  ${where}\n    today  ...${a.slice(Math.max(0, i - 100), i + 160)}\n    native ...${b.slice(Math.max(0, i - 100), i + 160)}`)
  }
  t.lanes.forEach((l, i) => { tell(['log', 'desktop', 'page', 'answers', 'state'][i], l, n.lanes[i]) })
  for (const f of new Set([...Object.keys(t.files), ...Object.keys(n.files)])) tell(f, t.files[f], n.files[f])
}

// ---- the cases ----

const CONFIG = 'apt-data/config.json'
const BACKUP = 'apt-data/config.backup.json'
const PREFS = 'apt-data/woke-app.json'
const locked = (name) => ({ name, do: (kept) => { fs.chmodSync(path.join(kept, name), 0) } })
const unlocked = (name) => ({ name, do: (kept) => { fs.chmodSync(path.join(kept, name), 0o644) } })
const save = (contents, more = {}) => ({ event: { name: 'CLIENT->MAIN::save-config', payload: { contents, isTemporary: false, ...more } } })
const flushed = { flushed: true }
const load = { config: true }
const ask = (op, args = null) => ({ ask: { op, args } })
const small = (a) => JSON.stringify({ a, widgets: [] })

const DAMAGED = {
  half: '{"a":1', empty: '', list: '[1,2]', object: '{}', number: '7', nothing: 'null', words: 'nonsense', spaces: ' \n ',
  'widgets no list': '{"widgets":{}}', 'a byte order mark': '\ufeff{"widgets":[]}', 'zeros after a power cut': '\0'.repeat(300), 'two in one': '{"widgets":[]}{"widgets":[]}',
  'not UTF-8 outside a string': Buffer.from([0x7b, 0xff, 0x7d])
}
const GOOD = {
  plain: small(1), spaced: '\n  {"widgets" : [ ] , "a":1}\n', twice: '{"widgets":1,"widgets":[]}', 'twice, last bad': '{"widgets":[],"widgets":1}',
  'half an emoji': '{"widgets":[],"a":"x\\ud83d"}', 'a number too big': '{"widgets":[],"a":1e999}', deep: `{"widgets":[],"a":${'['.repeat(400)}${']'.repeat(400)}}`,
  escaped: '{"\\u0077idgets":[]}', 'not UTF-8 in a string': Buffer.concat([Buffer.from('{"widgets":[],"a":"'), Buffer.from([0xff, 0xc3]), Buffer.from('"}')])
}

async function store () {
  const start = { start: {} }
  const both = [...Object.entries(DAMAGED), ...Object.entries(GOOD)]
  await same('settings file', 'a new player', [start, load, save(small(1)), flushed, load])
  for (const [name, text] of both) {
    await same('settings file', `${name}, no backup`, [{ files: { [CONFIG]: text } }, start, load, load, save(small(2)), flushed, load])
    await same('settings file', `${name}, good backup`, [{ files: { [CONFIG]: text, [BACKUP]: small('backup') } }, start, load, save(small(2)), flushed, load])
    await same('settings file', `good, backup ${name}`, [{ files: { [CONFIG]: small('file'), [BACKUP]: text } }, start, load, save(small(2)), flushed, save(small(3)), flushed])
    await same('settings file', `missing, backup ${name}`, [{ files: { [BACKUP]: text } }, start, load, save(small(2)), flushed])
    await same('settings file', `${name}, saved before it is loaded`, [{ files: { [CONFIG]: text } }, start, save(small(2)), flushed, load])
    await same('settings file', `${name} saved by the page`, typeof text === 'string' ? [{ files: { [CONFIG]: small(0) } }, start, load, save(text), flushed, load, { start: {} }, load] : [start])
  }
  await same('settings file', 'the next start', [{ files: { [CONFIG]: '{', [BACKUP]: small('b') } }, start, load, start, load, save(small(1)), flushed, start, load])
  await same('settings file', "can't be read", [{ files: { [CONFIG]: small(1), [BACKUP]: small('b') } }, locked(CONFIG), start, load, save(small(2)), flushed, load, unlocked(CONFIG), start, load])
  await same('settings file', "a backup that can't be read", [{ files: { [CONFIG]: '{', [BACKUP]: small('b') } }, locked(BACKUP), start, load, save(small(2)), flushed, load])
  await same('settings file', 'a folder in its place', [{ files: { [CONFIG]: null } }, start, load, save(small(2)), flushed, load])
  await same('settings file', 'a folder in its place later', [start, load, { files: { [CONFIG]: null } }, save(small(2)), flushed, { do: (k) => { fs.rmdirSync(path.join(k, CONFIG)) } }, save(small(3)), flushed])
  await same('settings file', 'a folder that takes no files', [{ files: { [CONFIG]: '{' } }, { do: (k) => { fs.chmodSync(path.join(k, 'apt-data'), 0o555) } }, start, load, save(small(2)), flushed, load])
  await same('settings file', 'for this run only', [{ files: { [CONFIG]: small('real') } }, start, load, save(small('temp'), { isTemporary: true }), flushed, save(small('temp2')), flushed, load, start, load])
  await same('settings file', 'without telling the page', [start, load, save(small(1), { quiet: true }), flushed, save(small(2)), flushed])
  // The fast ones land on each other: the last one is what counts.
  await same('settings file', 'many at once', [{ files: { [CONFIG]: small('before') } }, start, load, ...Array.from({ length: 40 }, (_, i) => save(small(i))), flushed, load])
}

async function fresh () {
  const said = { event: { name: 'CLIENT->MAIN::config-flushed', payload: null } }
  const start = { start: {} }
  await same('fresh settings', 'no page answers', [{ files: { [CONFIG]: small(1) } }, start, ask('config-fresh', { waitMs: 50 })])
  await same('fresh settings', 'a new player', [start, ask('config-fresh', { waitMs: 0 })])
  await same('fresh settings', 'less than no wait', [start, ask('config-fresh', { waitMs: -5 })])
  await same('fresh settings', 'a page saves first', [{ files: { [CONFIG]: small(1) } }, start, load, { ...ask('config-fresh', { waitMs: 5000 }), open: true, then: 60 }, save(small(2)), { ...said, then: 80 }])
  await same('quitting', 'a page saves first', [{ files: { [CONFIG]: small(1) } }, start, load, { quit: true, open: true, then: 60 }, save(small(2)), { ...said, then: 100 }])
  await same('quitting', 'no page answers', [{ files: { [CONFIG]: small(1) } }, start, load, { quit: true }])
}

async function preferences (game) {
  const other = game === 'poe1' ? 'poe2' : 'poe1'
  const s = (running = [game], packaged = true) => ({ start: { running, packaged } })
  const worth = JSON.stringify({ widgets: [{ wmType: 'woke-net-worth' }] }, null, 2)
  const FLAGS = ['wizardShown', 'autoUpdate', 'updateWhilePlaying', 'crashPrompt', 'experimental', 'stashReader', 'stashReaderChosen', 'stashSignedIn', 'poe2StashSync', 'poe2StashExcludeChosen', 'gpuDrawing', 'gpuDrawingChosen', 'alwaysAdmin', 'gameChosen']
  const files = [
    undefined, '{', '', 'null', '0', 'false', '""', '7', '[1]', '"text"', '{}',
    ...FLAGS.flatMap(k => [true, false, 'false', 1, null].map(v => JSON.stringify({ [k]: v }))),
    ...['auto', 'poe1', 'poe2', 'poe3', 5].flatMap(g => [true, false, undefined].map(c => JSON.stringify({ game: g, gameChosen: c, lastGame: other }))),
    ...[[], ['weapon'], ['weapon', 5, null, 'gem'], 'weapon', {}].flatMap(l => [true, false, undefined].map(c => JSON.stringify({ poe2StashExclude: l, poe2StashExcludeChosen: c })))
  ]
  let i = 0
  for (const text of files) {
    // Off with Net worth's window there, or not, or no settings file.
    const config = [undefined, worth, small(1)][i++ % 3]
    await same(`preferences ${game}`, String(text), [{ files: { ...(text === undefined ? {} : { [PREFS]: text }), ...(config ? { [CONFIG]: config } : {}) } }, s(), { prefs: true }, ask('setup-prefs'), s([]), ask('game')])
  }
  for (const config of [undefined, worth, worth.replace(': ', ':\n\t '), small(1), null]) {
    await same(`preferences ${game}`, 'the old reader switch off', [{ files: { [PREFS]: '{"autoUpdate":true,"stashReader":false}', ...(config === undefined ? {} : { [CONFIG]: config }) } }, s(), { prefs: true }, { setPrefs: { crashPrompt: false } }, s(), { prefs: true }])
  }
  const PATCHES = [
    ...FLAGS.flatMap(k => [true, false, 'true', null].map(v => ({ [k]: v }))),
    { game }, { game: other }, { game: 'auto' }, { game: 'x' }, { lastGame: other }, { lastGame: null }, { poe2StashExclude: [] }, { poe2StashExclude: ['a', 1] }, { poe2StashExclude: 'a' }, { unknown: 1 }, {},
    { openAtLogin: true }, { gpuDrawing: true, game, autoUpdate: false, updateWhilePlaying: true, crashPrompt: false }
  ]
  for (const patch of PATCHES) {
    await same(`preferences ${game}`, `set ${JSON.stringify(patch)}`, [s(), { setPrefs: patch }, ask('setup-prefs'), s([]), { prefs: true }])
    await same(`preferences ${game}`, `set by the page ${JSON.stringify(patch)}`, [s(), ask('setup-prefs-set', patch), ask('draw-mode'), s([], false), ask('setup-prefs'), ask('draw-mode')])
  }
  const mine = { wizardShown: true, autoUpdate: false, stashReader: true, game, gameChosen: true, lastGame: game }
  await same(`preferences ${game}`, "can't be read, then can", [{ files: { [PREFS]: JSON.stringify(mine) } }, locked(PREFS), s([other]), { prefs: true }, { setPrefs: { crashPrompt: false } }, { setPrefs: { lastGame: other } }, unlocked(PREFS), { setPrefs: { alwaysAdmin: true } }, { prefs: true }, s([])])
  await same(`preferences ${game}`, 'a folder in its place', [{ files: { [PREFS]: null } }, s(), { setPrefs: { crashPrompt: false } }, { prefs: true }])
  await same(`preferences ${game}`, 'damaged and stuck', [{ files: { [PREFS]: '{' } }, { do: (k) => { fs.chmodSync(path.join(k, 'apt-data'), 0o555) } }, s(), { setPrefs: { crashPrompt: false } }, { prefs: true }])
  for (const running of [[], ['poe1'], ['poe2'], ['poe1', 'poe2']]) {
    for (const choice of ['auto', 'poe1', 'poe2']) await same('which game', `${choice}, running ${running}`, [{ files: { [PREFS]: JSON.stringify({ game: choice, gameChosen: true, stashReaderChosen: true, lastGame: game }) } }, s(running), ask('game'), { prefs: true }])
  }
}

async function setup (game) {
  const other = game === 'poe1' ? 'poe2' : 'poe1'
  const s = { start: { running: [game], packaged: true } }
  const done = (setupDone) => JSON.stringify({ widgets: [], woke: { setupDone } })
  for (const forced of [false, true]) {
    for (const config of [undefined, small(1), done(true), done(false), done('yes')]) {
      for (const shown of [false, true]) {
        await same(`setup ${game}`, `at a start: ${forced} ${config} ${shown}`, [{ files: { ...(config ? { [CONFIG]: config } : {}), ...(shown ? { [PREFS]: '{"wizardShown":true,"stashReaderChosen":false}' } : {}) } }, s, { maybeSetup: { forced } }, { maybeSetup: { forced } }, { prefs: true }])
      }
    }
  }
  for (const args of [null, { game }, { game: other }, { game: 'poe3' }]) {
    for (const quitting of [false, true]) {
      for (const packaged of [false, true]) {
        await same(`setup ${game}`, `finished ${JSON.stringify(args)} ${quitting} ${packaged}`, [{ start: { running: [game], packaged } }, { maybeSetup: { forced: true } }, { ...ask('setup-finish', args), then: 100 }, { setupClosed: { quitting } }, { prefs: true }, ask('setup-prefs')])
      }
    }
  }
  for (const choice of ['auto', game, other]) await same(`setup ${game}`, `closed on ${choice}`, [s, ask('setup-open'), ask('setup-open'), ask('setup-prefs-set', { game: choice }), { setupClosed: {} }])
  await same(`setup ${game}`, 'restart', [s, ask('app-restart')])
  await same(`setup ${game}`, "restart a copy that can't", [{ start: { running: [game] } }, ask('app-restart')])
  await same(`setup ${game}`, 'hotkeys', [s, ask('hotkey-failures'), { hotkeys: ['Ctrl + D'] }, { hotkeys: ['Ctrl + D'] }, ask('hotkey-failures'), { hotkeys: [] }, ask('hotkey-failures')])
}

async function pages () {
  const s = { start: {} }
  const files = { 'a/Client.txt': 'x', 'a/b.txt': 'text \ud83d\ude00\r\n', 'big.txt': 'x'.repeat(2_000_001), 'most.txt': 'x'.repeat(2_000_000), 'raw.txt': Buffer.from([0x61, 0xff, 0x62]) }
  for (const p of ['<kept>/a', '<kept>/a/', '<kept>/a/Client.txt', '  <kept>/a/Client.txt \n', '\ufeff<kept>/a', '<kept>/none', '', '   ', null, 5, '<kept>/a/Client.txt/x']) {
    // A folder's own time is the moment it was made: not the same on both sides.
    await same('files', `path-stat ${p}`, [{ files }, { do: (k) => { fs.utimesSync(path.join(k, 'a'), 1600000000.5, 1600000000.5) } }, s, ask('path-stat', { path: p })])
  }
  await same('files', 'path-stat of nothing', [s, ask('path-stat')])
  for (const a of [null, '<kept>/a/Client.txt']) {
    for (const args of [null, {}, { kind: 'file', title: 'T' }, { kind: 'dir', title: 'T', extensions: ['txt'], defaultPath: '<kept>/a' }, { kind: 'file', extensions: ['ini', 'txt'], defaultPath: '' }, { extensions: [] }]) {
      await same('files', `browse ${JSON.stringify(args)}`, [{ files }, s, { answers: [a] }, ask('browse-path', args)])
    }
    await same('files', 'find the log', [s, { answers: [a] }, ask('setup-browse-log')])
  }
  for (const a of [null, '<kept>/out.txt', '<kept>/none/out.txt', '<kept>/a']) {
    for (const args of [null, { text: '' }, { text: 'code', name: 'My: "filter" <1>/2?', title: 'Save' }, { text: 'é\ud83d\ude00', name: ' ', extensions: ['woke', 'txt'] }, { text: 'x', extensions: [] }, { text: 'x'.repeat(2_000_001) }, { text: 5 }]) {
      await same('files', `save ${JSON.stringify(args)?.slice(0, 60)} to ${a}`, [{ files }, s, { answers: [a] }, ask('text-file-save', args)])
    }
  }
  for (const a of [null, '<kept>/a/b.txt', '<kept>/none.txt', '<kept>/big.txt', '<kept>/most.txt', '<kept>/raw.txt', '<kept>/a']) await same('files', `open ${a}`, [{ files }, s, { answers: [a] }, ask('text-file-open', { title: 'Open', extensions: ['txt'] })])
}

// The products stay whole numbers: rounded ones come round again after a few hundred.
const seeded = (seed) => () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}

async function gameFile (game) {
  const folder = game === 'poe1' ? 'Path of Exile' : 'Path of Exile 2'
  const wrong = game === 'poe1' ? 'Path of Exile 2' : 'Path of Exile'
  const names = game === 'poe1' ? ['production_Config.ini'] : ['poe2_production_Config.ini', 'production_Config.ini']
  const at = `Documents/My Games/${folder}/${names[0]}`
  const s = { start: { running: [game] } }
  const read = (gameConfig) => ({ event: { name: 'CLIENT->MAIN::update-host-config', payload: { gameConfig } } })
  const see = [{ settled: true }, ask('game-binds'), ask('game-files')]
  const ini = '\ufeff[LOGIN]\r\naccount_email=\r\n[ACTION_KEYS]\r\nopen_inventory_panel=73\r\nuse_flask_in_slot1=49 2\r\nshow_advanced_item_descriptions=18\r\nhighlight=18 1\r\nmouse=1\r\n[DISPLAY]\r\nfullscreen=false\r\nborderless_windowed_fullscreen=true\r\n'
  await same(`game file ${game}`, 'found', [{ files: { [at]: ini } }, s, read(null), ...see, { gameStarted: true }])
  await same(`game file ${game}`, 'not there, then there', [s, read(null), ...see, { files: { [at]: ini } }, { gameStarted: true }, ...see])
  await same(`game file ${game}`, 'only the older name', [{ files: { [`Documents/My Games/${folder}/production_Config.ini`]: ini } }, s, read(null), ...see])
  if (names.length > 1) await same(`game file ${game}`, 'both names', [{ files: { [at]: ini, [`Documents/My Games/${folder}/${names[1]}`]: ini } }, s, read(''), ...see])
  const proton = `home/.local/share/Steam/steamapps/compatdata/${game === 'poe1' ? 238960 : 2694490}/pfx/drive_c/users/steamuser/Documents/My Games/${folder}/${names[0]}`
  if (process.platform === 'linux') {
    await same(`game file ${game}`, "Steam's", [{ files: { [proton]: ini } }, s, read(''), ...see])
    await same(`game file ${game}`, 'two installs', [{ files: { [proton]: ini, [at]: ini } }, s, read(''), ...see])
  }
  await same(`game file ${game}`, 'picked', [{ files: { 'mine.ini': ini, [at]: '' } }, s, read('<kept>/mine.ini'), ...see, read('<kept>/mine.ini'), { settled: true }, read('<kept>/gone.ini'), ...see, read(''), ...see])
  await same(`game file ${game}`, "the other game's", [{ files: { [`x/${wrong}/production_Config.ini`]: ini } }, s, read(`<kept>/x/${wrong}/production_Config.ini`), ...see])
  await same(`game file ${game}`, "can't be read", [{ files: { [at]: ini } }, locked(at), s, read(''), ...see, unlocked(at), { gameStarted: true }])
  for (const now of ['', '[DISPLAY]\nfullscreen=true', '[ACTION_KEYS]\nx=65', '[ACTION_KEYS]\nshow_advanced_item_descriptions=65 1', '[ACTION_KEYS]\nshow_advanced_item_descriptions']) {
    await same(`game file ${game}`, `written again ${now}`, [{ files: { [at]: ini } }, s, read(''), { settled: true }, { files: { [at]: now } }, { gameStarted: true }, ...see])
  }
  const rnd = seeded(game === 'poe1' ? 11 : 12)
  const one = (l) => l[Math.floor(rnd() * l.length)]
  const KEYS = ['open_inventory_panel', 'use_flask', 'show_advanced_item_descriptions', 'show_advanced_item_descriptions', 'a', '"quoted key"', "'single'", 'x[]', 'x[]', 'x', 'é_key', '__proto__', 'with space', '']
  const VALUES = ['65', '66 1', '67 2', '68 3', '69 4', '16', '17 2', '18 1', '18 2', '17 3', '1', '999', '', 'true', 'false', 'null', '"70 1"', "'71'", "'72 1'", '73;note', '74 # note', '75\\;1', '76 ', '77  1', '78=1', 'x', '"', "'", '\\', '79\\', '80 1 2']
  const LINES = ['; note', '# note', '', '   ', '[', '[]', ']', '[DISPLAY]', '[ACTION_KEYS]', '[ACTION_KEYS] ', '[ACTION_KEYS] ; x', ' [ACTION_KEYS]', '[ "ACTION_KEYS" ]', 'fullscreen=true', 'fullscreen=false', 'borderless_windowed_fullscreen=true', '"fullscreen"="true"']
  for (let i = 0; i < 250; i++) {
    const lines = ['[ACTION_KEYS]', ...Array.from({ length: 1 + Math.floor(rnd() * 14) }, () => rnd() < 0.7 ? `${one(KEYS)}${one(['=', '=', ' = '])}${one(VALUES)}` : one(LINES)), ...(rnd() < 0.6 ? ['[DISPLAY]', `fullscreen=${one(['true', 'false'])}`, `borderless_windowed_fullscreen=${one(['true', 'false', '"true"'])}`] : [])]
    await same(`game file ${game}`, JSON.stringify(lines), [{ files: { [at]: one(['', '\ufeff', '\n ']) + lines.join(one(['\n', '\r\n'])) } }, s, read(''), ...see, { gameStarted: true }])
  }
}

// Settings the real page made, saved, changed and loaded again.
async function real (game) {
  const all = gunzipSync(fs.readFileSync(path.join(here, `../settings/settings-${game}.ndjson.gz`))).toString().split('\n').filter(Boolean).slice(1).map(l => JSON.parse(l))
  for (let i = 0; i + 1 < all.length; i += 6) {
    const [a, b] = [all[i], all[i + 1]].map(x => JSON.stringify(x.config))
    await same(`the page's own settings ${game}`, `${i}`, [{ files: { [CONFIG]: a } }, { start: { running: [game] } }, load, save(b), flushed, load, { event: { name: 'CLIENT->MAIN::update-host-config', payload: all[i].host } }, { settled: true }, ask('config-fresh', { waitMs: 0 }), { start: { running: [game] } }, load])
  }
}

await store()
await fresh()
for (const game of ['poe1', 'poe2']) { await preferences(game); await setup(game); await gameFile(game); await real(game) }
await pages()
await today?.end()
await native?.end()
for (const [area, n] of Object.entries(by)) console.log(`  ${area}: ${n} cases, ${met[area].size} distinct`)
console.log(`${cases} cases, ${Object.values(met).reduce((n, s) => n + s.size, 0)} distinct${counting ? '' : `, ${bad} not as today`}`)
process.exit(bad ? 1 : 0)
