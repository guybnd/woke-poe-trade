// Both apps, the same key presses on the same items, in alternating starts.
//   node run.mjs <today's exe> <native exe> <press exe> <items folder> <out folder> [rounds] [passes] [variants]
// Each app keeps its own data in the out folder: no real profile is read or
// written. Neither asks the trade site anything (searching by itself is off).
// It takes the keyboard and mouse, and today's app must not be running.
import fs from 'node:fs'
import path from 'node:path'
import { spawn, spawnSync, execFileSync } from 'node:child_process'

const [today, native, presser, items, out] = process.argv.slice(2, 7).map(p => path.resolve(p))
const rounds = +(process.argv[7] ?? 3), passes = +(process.argv[8] ?? 2)
const variants = (process.argv[9] ?? 'today,native,today-still,native-still').split(',')
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
const running = () => execFileSync('tasklist', ['/FI', `IMAGENAME eq ${path.basename(today)}`, '/NH'], { encoding: 'utf8' }).includes(path.basename(today).slice(0, 20))
if (running()) throw new Error("Today's app is running: close it first.")
fs.mkdirSync(out, { recursive: true })
// Real games may be open under their own titles; the stand-in then has another.
const TITLES = process.env.COMPARE_TITLE ? { poe1: process.env.COMPARE_TITLE } : { poe1: 'Path of Exile', poe2: 'Path of Exile 2' }
const log = fs.createWriteStream(path.join(out, 'checks.ndjson'))
const say = s => { console.log(s); if (s.startsWith('{')) log.write(s + '\n') }

const profile = (game, gpu) => path.join(out, `today-${game}${gpu ? '-gpu' : ''}`)
const prefs = (game, gpu) => {
  const dir = path.join(profile(game, gpu), 'apt-data')
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'woke-app.json'), JSON.stringify({ wizardShown: true, autoUpdate: false, crashPrompt: false, game, gameChosen: true, gpuDrawing: gpu, gpuDrawingChosen: gpu }))
  return path.join(dir, 'config.json')
}
// Only the program started here, with its helpers.
const stop = async pid => { spawnSync('taskkill', ['/F', '/T', '/PID', String(pid)]); await wait(2500) }
const MAPS = { wmType: 'woke-map-mods', wmTitle: 'Map mods', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tc', x: 50, y: 10 }, hotkey: null, regexHotkey: null, regexText: '', scanHotkey: null, scanRollHotkey: null, scanAlertOnPass: true, stripOnPriceCheck: true, aptImported: true, aptImportedFinal: true, activeProfile: 1, weights: { quantity: 1, rarity: 0.4, packSize: 0.8, currency: 1, scarabs: 1, maps: 0.6, divCards: 0.6 }, profiles: [{ id: 1, name: 'Default', mins: {}, highlight: 'good', ratings: {} }] }

async function setUp (game, gpu) {
  const file = prefs(game, gpu)
  const app = spawn(today, ['--no-updates'], { stdio: 'ignore', env: { ...process.env, WOKE_USER_DATA: profile(game, gpu) } })
  await wait(40000)
  await stop(app.pid)
  if (!fs.existsSync(file)) throw new Error(`${game}: today's app wrote no settings in ${profile(game, gpu)}: ${fs.readdirSync(profile(game, gpu)).join(', ')}`)
  const config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const check = config.widgets.find(w => w.wmType === 'price-check')
  check.smartInitialSearch = check.lockedInitialSearch = false
  if (!config.widgets.some(w => w.wmType === MAPS.wmType)) config.widgets.push({ ...MAPS, wmId: Math.max(0, ...config.widgets.map(w => w.wmId)) + 1 })
  if (process.env.COMPARE_TITLE) config.windowTitle = process.env.COMPARE_TITLE
  fs.writeFileSync(file, JSON.stringify(config))
}

function press (variant, game, round, band) {
  const [app, ...how] = variant.split('-'), still = how.includes('still'), gpu = how.includes('gpu')
  const cmd = app === 'today'
    ? [today, '--no-updates', ...(still ? ['--force-prefers-reduced-motion'] : [])]
    : [native, '--log', '--title', TITLES[game]]
  const env = { ...process.env, PRESS_TAG: `"app":"${variant}","game":"${game}","round":${round},`, PRESS_PASSES: String(passes), WOKE_NO_SEARCH: '1', WOKE_USER_DATA: profile(game, gpu), WOKE_NATIVE_KEPT: path.join(out, 'native-kept'), ...(still ? { WOKE_FADE: '0' } : {}), ...(band ? { PRESS_BAND: band } : {}) }
  if (!band) delete env.PRESS_BAND
  const r = spawnSync(presser, [TITLES[game], path.join(items, game), path.join(out, 'shots', variant + '-' + game), 'measure', '25000', '--', ...cmd], { encoding: 'utf8', env, timeout: 600000 })
  for (const l of (r.stdout + r.stderr).split('\n')) if (l.trim() && (!l.startsWith('  app:') || /steps:|copied/.test(l))) say(l.trim().startsWith('{') ? l.trim() : `${variant} ${game}: ${l.trim()}`)
  return r.stdout.match(/^band (\d+) (\d+)/m)?.slice(1).map(Number)
}

const gpus = variants.some(v => v.includes('gpu')) ? [false, true] : [false]
for (const game of Object.keys(TITLES)) for (const gpu of gpus) await setUp(game, gpu)
const bands = {}
for (const game of Object.keys(TITLES)) {
  const at = ['today', 'native'].map(v => press(v, game, 0))
  if (at.some(b => !b)) throw new Error(`${game}: a window never showed: ${JSON.stringify(at)}`)
  // The part both windows cover, for the same pixels in both.
  const from = Math.max(...at.map(b => b[0])), to = Math.min(...at.map(b => b[0] + b[1]))
  bands[game] = `${from + Math.round((to - from) * 0.1)},${Math.round((to - from) * 0.8)}`
  console.log(`${game}: windows at ${JSON.stringify(at)}, watching ${bands[game]}`)
  await wait(1000)
}
for (let round = 1; round <= rounds; round++) {
  for (const game of Object.keys(TITLES)) {
    // Forwards, then backwards: neither app is always first.
    for (const v of round % 2 ? variants : [...variants].reverse()) { press(v, game, round, bands[game]); await wait(1500) }
  }
}
log.end()
await new Promise(resolve => log.on('close', resolve))

const rows = fs.readFileSync(path.join(out, 'checks.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l))
const at = (l, p) => { const s = l.slice().sort((a, b) => a - b); return s.length ? Math.round(s[Math.min(s.length - 1, Math.floor(s.length * p))]) : '-' }
const table = ['| Game | App | Checks | Count (not shown) | First pixel | Readable: middle, 9 of 10, slowest | Last pixel: middle, 9 of 10, slowest |', '|---|---|---|---|---|---|---|']
const KINDS = [['first after start', r => r.n === 1], ['an item\'s first time', r => r.n > 1 && r.pass === 0], ['seen before', r => r.pass > 0]]
for (const game of Object.keys(TITLES)) for (const [kind, is] of KINDS) for (const v of variants) {
  const all = rows.filter(r => r.game === game && r.app === v && is(r)), l = all.filter(r => r.shown)
  const three = k => { const x = l.map(r => r[k]); return `${at(x, 0.5)}, ${at(x, 0.9)}, ${at(x, 1)}` }
  table.push(`| ${game} | ${v} | ${kind} | ${l.length} (${all.length - l.length}) | ${at(l.map(r => r.first), 0.5)} | ${three('readable')} | ${three('last')} |`)
}
fs.writeFileSync(path.join(out, 'table.md'), table.join('\n') + '\n')
console.log(table.join('\n'))
