// Both apps, the same key presses on the same items, in alternating starts.
//   node run.mjs <today's exe> <native exe> <press exe> <items folder> <out folder> [rounds] [passes] [variants]
// `samples` in place of the items folder takes the test script's own items of both games.
// It ends with a verdict on opening a check, for every pair of `-still` variants: native
// readable under 150 ms on each item, and sooner than today's app on each. Not so: it fails.
// The short run, only to see that it works: `2 1 today,native` with COMPARE_REST=8000.
// With COMPARE_SWEEP=42 each start takes one picture a press, 42 presses, and the
// first table is where half of the checks are readable. Rounds without it show slow ones.
// Decide on the `-still` pairs: without fades, which are a choice in either app.
// `-minute`, `-loaded` and `-asleep` keep the native app's browser when no tool is
// open. COMPARE_ACTIONS=1 also times the dock, the loot filter and browser windows;
// COMPARE_GAME=poe1 or poe2 does one game.
// Each app keeps its own data in the out folder: no real profile is read or
// written. Neither asks the trade site anything (searching by itself is off).
// It takes the keyboard, the mouse and the clipboard. PoE must be closed and the
// screen unlocked. It stops for good when another window comes to the front
// (Alt+Tab ends it), and still writes the table of what it has.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn, spawnSync, execFileSync } from 'node:child_process'

const [today, native, presser, given, out] = process.argv.slice(2, 7).map((p, i) => (i === 3 && p === 'samples' ? p : path.resolve(p)))
const rounds = +(process.argv[7] ?? 4), passes = +(process.argv[8] ?? 2)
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
const items = given === 'samples' ? path.join(out, 'items') : given
if (given === 'samples') {
  const fixtures = path.join(import.meta.dirname, '../../../../testing/fixtures')
  const SAMPLES = {
    poe1: ['rare-body-armour-tiers', 'rare-sword-ele-chaos', 'map-rare-t16-deadly', 'unique-impresence-fire', 'rare-cluster-large', 'rare-ring', 'magic-ring', 'unique-headhunter', 'gem-enlighten', 'normal-glorious-plate'].map(n => `items/${n}.txt`),
    poe2: ['ItemAllTheModifierTypes', 'RareTrap', 'RareWaystoneT15Corrupted', 'BowThreeAugments', 'UniqueScreamcatcher', 'RareRingResLife', 'MagicItem', 'UniqueMageblood', 'RareItem', 'RareFlail'].map(n => `poe2/${n}.txt`)
  }
  fs.rmSync(items, { recursive: true, force: true })
  for (const [game, files] of Object.entries(SAMPLES)) {
    fs.mkdirSync(path.join(items, game), { recursive: true })
    files.forEach((f, i) => fs.copyFileSync(path.join(fixtures, f), path.join(items, game, `${String(i).padStart(2, '0')}-${path.basename(f)}`)))
  }
}
// Not the games' own titles: another copy of today's app waits for those.
const only = process.env.COMPARE_GAME
const TITLES = Object.fromEntries(Object.entries({ poe1: 'Woke speed test 1', poe2: 'Woke speed test 2' }).filter(([g]) => !only || g === only))
const acts = !!process.env.COMPARE_ACTIONS
// COMPARE_ACTIONS=only leaves out the price checks and the launches.
const solo = process.env.COMPARE_ACTIONS === 'only'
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
const stop = async pid => { spawnSync('taskkill', ['/F', '/PID', String(pid)]); await wait(2500) }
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
  fs.copyFileSync(file, file + '.fresh')
}
// What a run left open or moved doesn't greet the next one.
function afresh (game, gpu) {
  const file = path.join(profile(game, gpu), 'appdata', 'woke-poe-trade', 'apt-data', 'config.json')
  if (fs.existsSync(file + '.fresh')) fs.copyFileSync(file + '.fresh', file)
  fs.rmSync(path.join(out, 'native-kept', 'settings.json'), { force: true })
  // The game's folder, as a player has it: without one the filter only says so.
  fs.mkdirSync(path.join(profile(game, gpu), 'documents', 'My Games', game === 'poe2' ? 'Path of Exile 2' : 'Path of Exile'), { recursive: true })
}

class InUse extends Error {}
let ended = 0
const sweep = +(process.env.COMPARE_SWEEP ?? 0)
function press (variant, game, round, band, word = 'measure') {
  const [app, ...how] = variant.split('-'), still = how.includes('still'), gpu = how.includes('gpu')
  const cmd = app === 'today'
    ? [today, '--no-updates', ...(still ? ['--force-prefers-reduced-motion'] : [])]
    : [native, '--log', '--title', TITLES[game]]
  const keep = how.find(h => ['minute', 'loaded', 'asleep'].includes(h))
  if (acts) afresh(game, gpu)
  // A made-up user, for the native app's rule about tests.
  const home = path.join(out, 'native-kept', 'user')
  fs.mkdirSync(home, { recursive: true })
  const env = { ...process.env, ...(app === 'native' ? { WOKE_BROWSER: keep ?? 'close' } : {}), PRESS_TAG: `"app":"${variant}","game":"${game}","round":${round},`, PRESS_PASSES: String(passes), ...(sweep && band ? { PRESS_SWEEP: String(sweep) } : {}), ...(ended ? { PRESS_QUIET: String(Date.now() - ended) } : {}), WOKE_NO_SEARCH: '1', WOKE_USER_DATA: profile(game, gpu), WOKE_NATIVE_KEPT: path.join(out, 'native-kept'), WOKE_TEST_HOME: home, ...(still ? { WOKE_FADE: '0' } : {}), ...(band ? { PRESS_BAND: band } : {}) }
  if (!band) delete env.PRESS_BAND
  const r = spawnSync(presser, [TITLES[game], path.join(items, game), path.join(out, 'shots', variant + '-' + game), word, word === 'launch' ? '60000' : rest, '--', ...cmd], { encoding: 'utf8', env, timeout: 600000 })
  ended = Date.now()
  for (const l of (r.stdout + r.stderr).split('\n')) if (l.trim() && (!l.startsWith('  app:') || /steps:|copied/.test(l))) say(l.trim().startsWith('{') ? l.trim() : `${variant} ${game}: ${l.trim()}`)
  if (r.status === 5) throw new InUse(`The PC was in use: stopped. ${r.stdout.match(/^(in front:|the mouse).*/m)?.[0] ?? 'The stand-in lost the front.'}`)
  const launch = r.stdout.match(/first check readable (\d+) ms/)
  if (word === 'launch') say(JSON.stringify({ app: variant, game, round, launch: launch ? +launch[1] : null }))
  return r.stdout.match(/^band (\d+) (\d+)/m)?.slice(1).map(Number)
}

const machine = spawnSync('powershell', ['-NoProfile', '-NonInteractive', '-Command', "Get-CimInstance Win32_VideoController | Where-Object CurrentRefreshRate | ForEach-Object { $_.Name + ', ' + $_.CurrentHorizontalResolution + 'x' + $_.CurrentVerticalResolution + ' at ' + $_.CurrentRefreshRate + ' Hz' }; $b = Get-CimInstance Win32_Battery; if ($b) { 'battery status ' + $b.BatteryStatus + ' (2 is plugged in), ' + $b.EstimatedChargeRemaining + '%' }"], { encoding: 'utf8' }).stdout.trim()
console.log(`${os.cpus()[0].model}, ${Math.round(os.totalmem() / 2 ** 30)} GB\n${machine}`)

let note = ''
try {
  for (const game of Object.keys(TITLES)) for (const gpu of variants.some(v => v.includes('gpu')) ? [false, true] : [false]) await setUp(game, gpu)
  const bands = {}
  for (const game of solo ? [] : Object.keys(TITLES)) {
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
      for (const v of solo ? [] : order) { press(v, game, round, bands[game]); await wait(1500) }
      for (let i = 0; i < (solo ? 0 : 2); i++) for (const v of order.filter(v => !v.includes('still') || order.every(o => o.includes('still')))) { press(v, game, round, bands[game], 'launch'); await wait(2500) }
      if (acts) for (const v of order) { press(v, game, round, bands[game], 'actions'); await wait(2500) }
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
const at = (l, p) => { const s = l.slice().sort((a, b) => a - b), v = s[Math.min(s.length - 1, Math.floor(s.length * p))]; return !s.length ? '-' : v === Infinity ? 'never' : Math.round(v) }
// Where half are readable: the mean of the moments tried once the steps are small.
const half = (game, v, what) => {
  const starts = Map.groupBy(rows.filter(r => r.settle === what && r.game === game && (!v || r.app === v) && r.shown && r.clean), r => r.app + r.round)
  const each = [...starts.values()].map(l => l.filter(r => r.step <= 4).map(r => r.at)).filter(l => l.length > 4).map(l => l.reduce((a, b) => a + b, 0) / l.length)
  const all = rows.filter(r => r.settle === what && r.game === game && (!v || r.app === v))
  return each.length ? `${Math.round(each.reduce((a, b) => a + b, 0) / each.length)} (${each.map(Math.round).sort((a, b) => a - b).join(', ')}) | ${all.length} (${all.filter(r => !r.shown).length}, ${all.filter(r => !r.clean).length})` : '- | 0'
}
const sweeps = !rows.some(r => r.settle) ? [] : ['| Game | App | Half are readable at, ms (each start) | Presses (not shown, not clean before) |', '|---|---|---|---|', ...Object.keys(TITLES).flatMap(game => [...variants.map(v => `| ${game} | ${v} | ${half(game, v, 'check')} |`)]), '']
const table = [machine, note, ...sweeps, '| Game | App | Checks | Count (not shown, not clean before) | Readable: middle, 9 of 10, slowest | Last pixel: middle, 9 of 10, slowest | Frames a second |', '|---|---|---|---|---|---|---|']
const KINDS = [['first after start', r => r.n === 1], ['an item\'s first time', r => r.n > 1 && r.pass === 0], ['seen before', r => r.pass > 0]]
for (const game of Object.keys(TITLES)) for (const [kind, is] of KINDS) for (const v of variants) {
  const all = rows.filter(r => r.item && r.game === game && r.app === v && is(r))
  // One that never showed is the slowest, not left out.
  const three = k => { const x = all.map(r => r.shown ? r[k] : Infinity); return `${at(x, 0.5)}, ${x.length < 20 ? '-' : at(x, 0.9)}, ${at(x, 1)}` }
  table.push(`| ${game} | ${v} | ${kind} | ${all.length} (${all.filter(r => !r.shown).length}, ${all.filter(r => !r.clean).length}) | ${three('readable')} | ${three('last')} | ${at(all.filter(r => r.shown).map(r => r.looks / Math.max(1, (r.last + 400) / 1000)), 0.5)} |`)
}
table.push('', '| Game | App | Launch to a readable check: middle, slowest (count) | Private MB at rest | after the checks |', '|---|---|---|---|---|')
for (const game of Object.keys(TITLES)) for (const v of variants) {
  const mine = rows.filter(r => r.game === game && r.app === v && r.round > 0), l = mine.filter(r => 'launch' in r).map(r => r.launch ?? Infinity)
  const mb = (when, k) => at(mine.filter(r => r.memory === when).map(r => r[k]), 0.5)
  table.push(`| ${game} | ${v} | ${at(l, 0.5)}, ${at(l, 1)} (${l.length}) | ${mb('rest', 'private')} | ${mb('after', 'private')} |`)
}
const timed = rows.filter(r => r.action), names = [...new Set(timed.map(r => r.action))]
if (timed.length) {
  const of = (g, v, a) => timed.filter(r => r.game === g && r.app === v && r.action === a).map(r => r.ms ?? Infinity)
  table.push('', '| Game | Action | App | Times | Middle, ms | Slowest, ms | Against today\'s |', '|---|---|---|---|---|---|---|')
  for (const g of Object.keys(TITLES)) for (const a of names) for (const v of variants) {
    const l = of(g, v, a), t = of(g, 'today', a)
    const beats = p => at(l, p) !== 'never' && at(l, p) < (at(t, p) === 'never' ? Infinity : at(t, p))
    table.push(`| ${g} | ${a} | ${v} | ${l.length} | ${at(l, 0.5)} | ${at(l, 1)} | ${v === 'today' || !l.length || !t.length ? '' : beats(0.5) && beats(1) ? 'faster' : beats(0.5) ? 'SLOWER AT WORST' : 'NOT FASTER'} |`)
  }
  const idle = rows.filter(r => r.idle)
  table.push('', '| Game | When | App | Own memory, MB | In use, MB | Programs | Processor at rest, % of one core |', '|---|---|---|---|---|---|---|')
  for (const g of Object.keys(TITLES)) for (const w of new Set(idle.map(r => r.idle))) for (const v of variants) {
    const l = idle.filter(r => r.game === g && r.idle === w && r.app === v)
    table.push(`| ${g} | ${w} | ${v} | ${at(l.map(r => r.private), 0.5)} | ${at(l.map(r => r.working), 0.5)} | ${at(l.map(r => r.processes), 0.5)} | ${l.length ? Math.max(...l.map(r => r.cpu)) : '-'} |`)
  }
}
// The verdict: on each item the middle of its checks, all of them clean and shown.
const MOST = 150, pair = variants.includes('native-still') && variants.includes('today-still') ? ['today-still', 'native-still'] : null
if (pair && !solo) {
  table.push('', `| Game | Item | Today, ms | Native, ms: middle, slowest | |`, '|---|---|---|---|---|')
  let bad = 0
  for (const game of Object.keys(TITLES)) {
    const mine = rows.filter(r => r.item && r.game === game && r.round > 0), names = [...new Set(mine.map(r => r.item))]
    // No checks at all is no pass.
    if (!names.length) { bad++; table.push(`| ${game} | none were timed | | | NOT MEASURED |`) }
    for (const item of names) {
      const [t, n] = pair.map(v => mine.filter(r => r.app === v && r.item === item && r.clean).map(r => (r.shown ? r.readable : Infinity)))
      const mid = l => l.toSorted((a, b) => a - b)[Math.floor(l.length / 2)], worst = Math.max(...n)
      const said = !t.length || !n.length ? 'NOT MEASURED' : worst >= MOST ? `NOT UNDER ${MOST}` : mid(n) >= mid(t) ? 'NOT FASTER' : 'faster'
      if (said !== 'faster') bad++
      table.push(`| ${game} | ${item} | ${at(t, 0.5)} | ${at(n, 0.5)}, ${at(n, 1)} | ${said} |`)
    }
  }
  table.push('', bad || note ? `Opening a price check: NOT PASSED (${bad} of the lines above${note ? ', and it stopped early' : ''}).` : `Opening a price check: PASSED. Under ${MOST} ms and sooner than today's app on every item, both games.`)
  if (bad) process.exitCode = 1
}
fs.writeFileSync(path.join(out, 'table.md'), table.join('\n') + '\n')
console.log(table.join('\n'))
console.log(`took ${Math.round((Date.now() - began) / 60000)} minutes`)
