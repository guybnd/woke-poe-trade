// Both apps, the same key presses on the same items, in alternating starts.
//   node run.mjs <today's exe> <native exe> <press exe> <items folder> <out folder> [rounds] [passes] [variants]
// The short run, only to see which app is faster: `2 1 today,native` with COMPARE_REST=8000.
// Each app keeps its own data in the out folder: no real profile is read or
// written. Neither asks the trade site anything (searching by itself is off).
// It takes the keyboard, the mouse and the clipboard. PoE must be closed and the
// screen unlocked. It stops for good when another window comes to the front
// (Alt+Tab ends it), and still writes the table of what it has.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn, spawnSync, execFileSync } from 'node:child_process'

const [today, native, presser, items, out] = process.argv.slice(2, 7).map(p => path.resolve(p))
const rounds = +(process.argv[7] ?? 3), passes = +(process.argv[8] ?? 3)
const variants = (process.argv[9] ?? 'today,native,today-gpu,native-still,today-still,today-gpu-still').split(',')
// How long an app has been up before its first check, ms.
const rest = process.env.COMPARE_REST ?? '20000'
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
const tasks = execFileSync('tasklist', ['/FO', 'CSV', '/NH'], { encoding: 'utf8' }).toLowerCase()
if (tasks.includes('"pathofexile')) throw new Error('Path of Exile is running: close it first.')
if (tasks.includes(`"${path.basename(today).toLowerCase()}"`)) throw new Error("Today's app is running: close it first.")
if (tasks.includes('"logonui.exe"')) throw new Error('The screen is locked.')
if (tasks.includes('"electron.exe"') || tasks.includes('"other-copy.exe"')) console.log("Another copy of today's app is open. It has its own port, folder and game title.")
const began = Date.now()
fs.mkdirSync(out, { recursive: true })
// Not the games' own titles: another copy of today's app waits for those.
const TITLES = { poe1: 'Woke speed test 1', poe2: 'Woke speed test 2' }
const log = fs.createWriteStream(path.join(out, 'checks.ndjson'))
const say = s => { console.log(s); if (s.startsWith('{')) log.write(s + '\n') }

const profile = (game, gpu) => path.join(out, `today-${game}${gpu ? '-gpu' : ''}`)
const prefs = (game, gpu) => {
  const dir = path.join(profile(game, gpu), 'appdata', 'woke-poe-trade', 'apt-data')
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'woke-app.json'), JSON.stringify({ wizardShown: true, autoUpdate: false, crashPrompt: false, game, gameChosen: true, gpuDrawing: gpu, gpuDrawingChosen: gpu }))
  return path.join(dir, 'config.json')
}
// Only the program started here, with its helpers.
const stop = async pid => { spawnSync('taskkill', ['/F', '/T', '/PID', String(pid)]); await wait(2500) }
const MAPS = { wmType: 'woke-map-mods', wmTitle: 'Map mods', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 10 }, hotkey: null, regexHotkey: null, regexText: '', scanHotkey: null, scanRollHotkey: null, scanAlertOnPass: true, stripOnPriceCheck: true, aptImported: true, aptImportedFinal: true, activeProfile: 1, weights: { quantity: 1, rarity: 0.4, packSize: 0.8, currency: 1, scarabs: 1, maps: 0.6, divCards: 0.6 }, profiles: [{ id: 1, name: 'Default', mins: {}, highlight: 'good', ratings: {} }] }

async function setUp (game, gpu) {
  const file = prefs(game, gpu)
  let left = null
  const app = spawn(today, ['--no-updates'], { stdio: 'ignore', env: { ...process.env, WOKE_USER_DATA: profile(game, gpu), WOKE_QUIT_AFTER: '20000' } })
  app.on('exit', code => { left ??= code ?? -1 })
  for (let i = 0; i < 60 && left == null; i++) await wait(1000)
  if (left == null) await stop(app.pid)
  if (left) throw new Error(`${game}: today's app ended with ${left}`)
  await wait(1500)
  if (!fs.existsSync(file)) throw new Error(`${game}: today's app wrote no settings in ${profile(game, gpu)}: ${fs.readdirSync(profile(game, gpu), { recursive: true }).slice(0, 40).join(', ')}`)
  const config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const check = config.widgets.find(w => w.wmType === 'price-check')
  check.smartInitialSearch = check.lockedInitialSearch = false
  if (!config.widgets.some(w => w.wmType === MAPS.wmType)) config.widgets.push({ ...MAPS, wmId: Math.max(0, ...config.widgets.map(w => w.wmId)) + 1 })
  config.windowTitle = TITLES[game]
  fs.writeFileSync(file, JSON.stringify(config))
}

class InUse extends Error {}
function press (variant, game, round, band, word = 'measure') {
  const [app, ...how] = variant.split('-'), still = how.includes('still'), gpu = how.includes('gpu')
  const cmd = app === 'today'
    ? [today, '--no-updates', ...(still ? ['--force-prefers-reduced-motion'] : [])]
    : [native, '--log', '--title', TITLES[game]]
  const env = { ...process.env, PRESS_TAG: `"app":"${variant}","game":"${game}","round":${round},`, PRESS_PASSES: String(passes), WOKE_NO_SEARCH: '1', WOKE_USER_DATA: profile(game, gpu), WOKE_NATIVE_KEPT: path.join(out, 'native-kept'), ...(still ? { WOKE_FADE: '0' } : {}), ...(band ? { PRESS_BAND: band } : {}) }
  if (!band) delete env.PRESS_BAND
  const r = spawnSync(presser, [TITLES[game], path.join(items, game), path.join(out, 'shots', variant + '-' + game), word, word === 'launch' ? '60000' : rest, '--', ...cmd], { encoding: 'utf8', env, timeout: 600000 })
  for (const l of (r.stdout + r.stderr).split('\n')) if (l.trim() && (!l.startsWith('  app:') || /steps:|copied/.test(l))) say(l.trim().startsWith('{') ? l.trim() : `${variant} ${game}: ${l.trim()}`)
  if (r.status === 5) throw new InUse('Another window came to the front: stopped.')
  const launch = r.stdout.match(/first check on screen (\d+) ms/)
  if (word === 'launch') say(JSON.stringify({ app: variant, game, round, launch: launch ? +launch[1] : null }))
  return r.stdout.match(/^band (\d+) (\d+)/m)?.slice(1).map(Number)
}

const machine = spawnSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', "Get-CimInstance Win32_VideoController | Where-Object CurrentRefreshRate | ForEach-Object { $_.Name + ', ' + $_.CurrentHorizontalResolution + 'x' + $_.CurrentVerticalResolution + ' at ' + $_.CurrentRefreshRate + ' Hz' }; $b = Get-CimInstance Win32_Battery; if ($b) { 'battery status ' + $b.BatteryStatus + ' (2 is plugged in), ' + $b.EstimatedChargeRemaining + '%' }"], { encoding: 'utf8' }).stdout.trim()
console.log(`${os.cpus()[0].model}, ${Math.round(os.totalmem() / 2 ** 30)} GB\n${machine}`)

let note = ''
try {
  for (const game of Object.keys(TITLES)) for (const gpu of variants.some(v => v.includes('gpu')) ? [false, true] : [false]) await setUp(game, gpu)
  const bands = {}
  for (const game of Object.keys(TITLES)) {
    const at = ['today', 'native'].map(v => press(v, game, 0))
    if (at.some(b => !b)) throw new Error(`${game}: a window never showed: ${JSON.stringify(at)}`)
    // The part both windows cover, for the same pixels in both.
    const from = Math.max(...at.map(b => b[0])), to = Math.min(...at.map(b => b[0] + b[1]))
    if (to - from < 100) throw new Error(`${game}: the windows don't overlap: ${JSON.stringify(at)}`)
    bands[game] = `${from + Math.round((to - from) * 0.1)},${Math.round((to - from) * 0.8)}`
    console.log(`${game}: windows at ${JSON.stringify(at)}, watching ${bands[game]}`)
    await wait(1000)
  }
  for (let round = 1; round <= rounds; round++) {
    for (const game of Object.keys(TITLES)) {
      // Forwards, then backwards: neither app is always first.
      const order = round % 2 ? variants : [...variants].reverse()
      for (const v of order) { press(v, game, round, bands[game]); await wait(1500) }
      for (let i = 0; i < 2; i++) for (const v of order.filter(v => !v.includes('still'))) { press(v, game, round, bands[game], 'launch'); await wait(2500) }
    }
    console.log(`round ${round} done after ${Math.round((Date.now() - began) / 60000)} minutes`)
  }
} catch (e) {
  // What was measured still counts.
  note = `Stopped early: ${e.message}`
  console.log(note)
  process.exitCode = 1
}
log.end()
await new Promise(resolve => log.on('close', resolve))

const rows = fs.readFileSync(path.join(out, 'checks.ndjson'), 'utf8').trim().split('\n').filter(Boolean).map(l => JSON.parse(l))
const at = (l, p) => { const s = l.slice().sort((a, b) => a - b); return s.length ? Math.round(s[Math.min(s.length - 1, Math.floor(s.length * p))]) : '-' }
const table = [machine, note, '| Game | App | Checks | Count (not shown) | First pixel | Readable: middle, 9 of 10, slowest | Last pixel: middle, 9 of 10, slowest |', '|---|---|---|---|---|---|---|']
const KINDS = [['first after start', r => r.n === 1], ['an item\'s first time', r => r.n > 1 && r.pass === 0], ['seen before', r => r.pass > 0]]
for (const game of Object.keys(TITLES)) for (const [kind, is] of KINDS) for (const v of variants) {
  const all = rows.filter(r => r.item && r.game === game && r.app === v && is(r)), l = all.filter(r => r.shown)
  const three = k => { const x = l.map(r => r[k]); return `${at(x, 0.5)}, ${at(x, 0.9)}, ${at(x, 1)}` }
  table.push(`| ${game} | ${v} | ${kind} | ${l.length} (${all.length - l.length}) | ${at(l.map(r => r.first), 0.5)} | ${three('readable')} | ${three('last')} |`)
}
table.push('', '| Game | App | Launch to first check: middle, slowest | Private MB at rest | after the checks | Working set at rest | after |', '|---|---|---|---|---|---|---|')
for (const game of Object.keys(TITLES)) for (const v of variants) {
  const mine = rows.filter(r => r.game === game && r.app === v && r.round > 0), l = mine.filter(r => r.launch).map(r => r.launch)
  const mb = (when, k) => at(mine.filter(r => r.memory === when).map(r => r[k]), 0.5)
  table.push(`| ${game} | ${v} | ${at(l, 0.5)}, ${at(l, 1)} | ${mb('rest', 'private')} | ${mb('after', 'private')} | ${mb('rest', 'working')} | ${mb('after', 'working')} |`)
}
fs.writeFileSync(path.join(out, 'table.md'), table.join('\n') + '\n')
console.log(table.join('\n'))
console.log(`took ${Math.round((Date.now() - began) / 60000)} minutes`)
