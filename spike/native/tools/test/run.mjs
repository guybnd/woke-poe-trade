// Tests the native app on Windows by itself, in both games, over a stand-in game.
//   node tools/test/run.mjs                 everything
//   node tools/test/run.mjs --failed        what failed or wasn't reached last time
//   node tools/test/run.mjs --only a,b      these parts; --game 1 or 2 for one game
//   --only a,b --repeat 5                   each of them 5 times, each with a fresh start; it passes only if all do
//   node tools/test/run.mjs --list          which parts there are
//   --windows-list <file>  another list of what is to be proven than windows-list.json
//   --game-moves  the stand-in game of the parts in parts/game.mjs draws at every frame, as a real game does
//   --live also plays what asks the real internet (off by default)
// See README.md beside this. It takes the keyboard and the mouse; Ctrl+C ends it.
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { Halt, Shut, play } from './runner.mjs'
import { Session, within } from './session.mjs'
import { KNOWS_TEST, OPEN, STOPS, TEST, badFolder, badMoment, changed, filters, inside, look, mayStart, real, unnamed } from './safe.mjs'
import game from './parts/game.mjs'
import keys from './parts/keys.mjs'
import hungPage from './parts/hung-page.mjs'
import reads from './parts/reads.mjs'
import stops from './parts/stops.mjs'
import others from './parts/windows.mjs'
import pointers from './parts/pointers.mjs'
import priceCheck from './parts/price-check.mjs'
import toolWindows from './parts/tool-windows.mjs'
import toolbar from './parts/toolbar.mjs'
import settings from './parts/settings.mjs'
import lootFilter from './parts/loot-filter.mjs'
import lootEditor from './parts/loot-editor.mjs'
import log from './parts/log.mjs'
import playKeys from './parts/play-keys.mjs'
import screenshots from './parts/screenshots.mjs'
import idleCost from './parts/idle-cost.mjs'
import memoryRounds from './parts/memory-rounds.mjs'
import campaign from './parts/campaign.mjs'
import ctrlSpace from './parts/ctrl-space.mjs'
import keysAndText from './parts/keys-and-text.mjs'
import bossRuns from './parts/boss-runs.mjs'
import smallTools from './parts/small-tools.mjs'
import sessions from './parts/sessions.mjs'
import mapMods from './parts/map-mods.mjs'
import itemInfo from './parts/item-info.mjs'
import scanResults from './parts/scan-results.mjs'
import atlas from './parts/atlas.mjs'
import builds from './parts/builds.mjs'
import menus from './parts/menus.mjs'

const here = path.dirname(fileURLToPath(import.meta.url))
const native = path.join(here, '../..'), repo = path.join(native, '../..')
export const AREAS = [...stops, ...game, ...keys, ...hungPage, ...others, ...pointers, ...priceCheck, ...toolbar, ...settings, ...toolWindows, ...lootFilter, ...lootEditor, ...log, ...playKeys, ...reads, ...screenshots, ...idleCost, ...memoryRounds, ...campaign, ...bossRuns, ...mapMods, ...itemInfo, ...scanResults, ...sessions, ...smallTools, ...builds, ...atlas, ...menus, ...ctrlSpace, ...keysAndText]

/** Variables for acts.exe: which of its steps is played, how often, and whether the app's log has the keys. */
export const SWITCHES = /^ACTS_(AGAIN|WAY|ESC|KEYS|LATE_ESC)$/

/** This PC, as the run needs to know it. The tests on Linux have one of their own. */
export function windows () {
  if (process.platform !== 'win32') return { out: path.join(native, 'out/test') }
  const known = names => execFileSync('powershell', ['-NoProfile', '-Command', `[Console]::OutputEncoding=[Text.Encoding]::UTF8;foreach($n in ${names.map(n => `'${n}'`)}){[Environment]::GetFolderPath($n) + ';'}`], { encoding: 'utf8' }).split(';').map(s => s.trim())
  const target = process.env.CARGO_TARGET_DIR ?? path.join(native, 'target')
  return {
    bin: path.join(target, 'release'), exe: '.exe', out: path.join(native, 'out/test'),
    tasks: () => {
      const all = JSON.parse(execFileSync('powershell', ['-NoProfile', '-Command', '[Console]::OutputEncoding=[Text.Encoding]::UTF8;Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,ExecutablePath,CommandLine | ConvertTo-Json -Compress'], { encoding: 'utf8', maxBuffer: 2 ** 28 }))
      return all.map(t => ({ name: t.Name ?? '', path: t.ExecutablePath, cmd: t.CommandLine, pid: t.ProcessId, parent: t.ParentProcessId }))
    },
    folders: () => {
      const [roaming, local, documents, home, menu, desktop] = known(['ApplicationData', 'LocalApplicationData', 'MyDocuments', 'UserProfile', 'Programs', 'DesktopDirectory'])
      if (!roaming || !local || !documents || !home) throw new Error("Windows doesn't say where its AppData and Documents are, so they can't be watched.")
      return {
        "today's app's settings": path.join(roaming, 'woke-poe-trade'),
        "Awakened PoE Trade's settings": path.join(roaming, 'awakened-poe-trade'),
        'the native app\'s own folder': path.join(local, 'woke-native-spike'),
        "Guy's login folder": 'C:\\GitHub\\woke\\native-data',
        "Path of Exile's documents": path.join(documents, 'My Games/Path of Exile'),
        "Path of Exile 2's documents": path.join(documents, 'My Games/Path of Exile 2'),
        // Where the filter editor looks for the game's volume.
        "Path of Exile's documents by their usual names": { dir: path.join(home, 'Documents/My Games'), only: /^path of exile/i },
        "Path of Exile's documents on OneDrive": { dir: path.join(home, 'OneDrive/Documents/My Games'), only: /^path of exile/i },
        "Path of Building's documents": { dir: documents, only: /^path ?of ?building/i },
        "Path of Building's AppData": { dir: roaming, only: /^path ?of ?building/i },
        "Path of Building's local AppData": { dir: local, only: /^path ?of ?building/i },
        ...Object.fromEntries(['ProgramFiles', 'ProgramFiles(x86)'].filter(v => process.env[v]).map(v => [`Path of Building in ${v}`, { dir: process.env[v], only: /^path ?of ?building/i }])),
        ...buildingElsewhere(),
        // What an installer or an update of ours would write.
        'installed programs of ours': { dir: path.join(local, 'Programs'), only: /woke/i },
        ...(menu ? { 'the start menu': { dir: menu, only: /woke/i } } : {}),
        ...(desktop ? { 'the desktop': { dir: desktop, only: /\bwoke\b.*\.lnk$/i } } : {})
      }
    },
    /** What an installer of ours would write to the registry: what starts with Windows, and the list of apps. */
    registry: () => {
      const script = String.raw`
        [Console]::OutputEncoding = [Text.Encoding]::UTF8
        $c = 'HKCU:\Software\Microsoft\Windows\CurrentVersion'
        function Told($name, $key) { foreach ($v in $key.Property) { Write-Output ($name + '/' + $v + [char]9 + (($key.GetValue($v) -join ' ') -replace '\s', ' ')) } }
        foreach ($k in 'Run', 'Explorer\StartupApproved\Run') { if (Test-Path "$c\$k") { Told $k (Get-Item "$c\$k") } }
        foreach ($k in (Get-ChildItem "$c\Uninstall" -ErrorAction SilentlyContinue)) { if (($k.PSChildName + ' ' + $k.GetValue('DisplayName')) -match 'woke') { Told ('Uninstall\' + $k.PSChildName) $k } }`
      const said = execFileSync('powershell', ['-NoProfile', '-EncodedCommand', Buffer.from(script, 'utf16le').toString('base64')], { encoding: 'utf8', maxBuffer: 2 ** 26, stdio: ['ignore', 'pipe', 'ignore'] })
      return new Map(said.split(/\r?\n/).filter(Boolean).map(l => { const [name, ...v] = l.split('\t'); return [`the registry/${name}`, v.join('\t')] }))
    },
    files: { WOKE_NATIVE_DATA: path.join(repo, 'renderer/public'), WOKE_NATIVE_PAGE: path.join(repo, 'renderer/dist'), WOKE_NATIVE_ASSETS: path.join(native, 'out/assets') }
  }
}

/** Path of Building where its own links say it is, if that's no usual place. */
/**
 * The files that program was made of and that changed, or went, since: from the list cargo leaves beside it.
 * Null: there is no such list, as with an installed app.
 */
export function newerCode (exe) {
  let list
  try { list = fs.readFileSync(exe.replace(/\.exe$/i, '') + '.d', 'utf8') } catch { return null }
  const made = fs.statSync(exe).mtimeMs
  // "the program: file file …", a line for each, with a backslash before a space in a name.
  const from = list.split(/\r?\n/).flatMap(l => l.slice(l.indexOf(': ') + 1 || l.length).split(/(?<!\\) /)).filter(Boolean).map(f => f.replaceAll('\\ ', ' '))
  return [...new Set(from)].filter(f => (fs.statSync(f, { throwIfNoEntry: false })?.mtimeMs ?? Infinity) > made)
}
function buildingElsewhere () {
  const out = {}
  for (const scheme of ['pob', 'pob2']) {
    let said = ''
    try { said = execFileSync('reg', ['query', `HKCU\\Software\\Classes\\${scheme}\\shell\\open\\command`, '/ve'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }) } catch { continue }
    const exe = /"([^"]+\.exe)"|(\S:.*?\.exe)/i.exec(said)
    if (exe) out[`the program of ${scheme}: links`] = path.dirname(exe[1] ?? exe[2])
  }
  return out
}

function options (argv) {
  const o = { games: [1, 2], only: null, repeat: 1, failed: false, live: false, list: false, moves: false, app: null, windowsList: null }
  for (let i = 0; i < argv.length; i++) {
    const next = () => { const v = argv[++i]; if (v === undefined) throw new Error(`${argv[i - 1]} needs something after it.`); return v }
    if (argv[i] === '--game') { o.games = next().split(',').map(Number); if (!o.games.every(g => g === 1 || g === 2)) throw new Error('--game is 1, 2 or 1,2.') } else if (argv[i] === '--only') o.only = next().split(',').map(s => s.trim()).filter(Boolean)
    else if (argv[i] === '--repeat') { o.repeat = Number(next()); if (!Number.isInteger(o.repeat) || o.repeat < 1 || o.repeat > 50) throw new Error('--repeat is how many times, 1 to 50.') } else if (argv[i] === '--failed') o.failed = true
    else if (argv[i] === '--live') o.live = true
    else if (argv[i] === '--list') o.list = true
    else if (argv[i] === '--game-moves') o.moves = true
    else if (argv[i] === '--windows-list') o.windowsList = path.resolve(next())
    else if (argv[i] === '--app') o.app = next()
    else throw new Error(`What is ${argv[i]}? See the top of run.mjs.`)
  }
  if (o.repeat > 1 && !o.only) throw new Error('--repeat goes with --only: name the parts to repeat.')
  if (o.repeat > 1 && o.failed) throw new Error('--failed plays each part as often as last time: leave --repeat out.')
  return o
}

/** What a start left to look at: its pictures, and the app's logs. */
function keep (from, to) {
  for (const f of fs.readdirSync(from, { recursive: true, withFileTypes: true })) {
    const at = path.join(f.parentPath, f.name)
    if (!f.isFile() || !/\.(png|log)$/i.test(f.name) || at.includes(`${path.sep}EBWebView${path.sep}`) || fs.statSync(at).size > 20e6) continue
    fs.mkdirSync(to, { recursive: true })
    try { fs.copyFileSync(at, path.join(to, f.name)) } catch {}
  }
}

/**
 * What is wrong with the names of the parts, before anything starts: several people write them at once.
 * A part proves what `covers` names on the list, or, without it, its own id there. One that is on no list says `covers: []`.
 */
export function badNames (areas, list) {
  const out = [], at = new Map(), on = new Set(list.map(p => p.id)), who = new Map()
  for (const a of areas) {
    for (const p of a.parts) {
      if (at.has(p.id)) out.push(`two parts are called "${p.id}": one in the area ${at.get(p.id)}, one in ${a.name}.`)
      at.set(p.id, a.name)
      if (!list.length) continue
      for (const id of p.covers ?? [p.id]) {
        if (!on.has(id)) { out.push(p.covers ? `"${p.id}" says it covers "${id}", which isn't on the list.` : `"${p.id}" isn't on the list. Spell it as there, or say covers: [...], empty for one that is on no list.`); continue }
        for (const g of p.games ?? a.games ?? [1, 2]) {
          const k = `${id} in PoE ${g}`
          if (who.has(k) && who.get(k) !== p.id) out.push(`both "${who.get(k)}" and "${p.id}" say they prove ${k}.`)
          who.set(k, p.id)
        }
      }
    }
  }
  return out
}
/** The answer is the exit code: 0 all well, 1 something failed, 2 it never started. */
export async function main (argv, pc, areas = AREAS, say = console.log) {
  let o, folders
  try { o = options(argv) } catch (e) { say(e.message); return 2 }
  // The app's own guard is tried once a run, before all else.
  areas = areas.map(a => (a.first ? { ...a, games: [o.games[0]] } : a))
  const parts = areas.flatMap(a => a.parts.map(p => ({ ...p, games: p.games ?? a.games ?? [1, 2] })))
  const listFile = o.windowsList ?? pc.list ?? path.join(native, 'windows-list.json')
  if (o.windowsList && !fs.existsSync(listFile)) { say(`There is no ${listFile}.`); return 2 }
  const whole = fs.existsSync(listFile) ? JSON.parse(fs.readFileSync(listFile, 'utf8')).parts : []
  const wrong = badNames(areas, whole)
  if (wrong.length) { say(`Not started: the parts' names are wrong.\n${wrong.map(w => `- ${w}`).join('\n')}`); return 2 }
  const proved = (id, game) => parts.some(q => (q.covers ?? [q.id]).includes(id) && q.games.includes(game))
  const wantedList = whole.filter(p => p.who === 'script'), byHand = whole.filter(p => p.who === 'guy' || p.who === 'person').map(p => p.id)
  const waits = p => (p.needs ? `it waits for: ${p.needs}` : null)
  if (o.list) {
    for (const p of parts) say(`${p.id.padEnd(24)} PoE ${p.games.join(' and ')}. ${p.proves.shows}${p.proves.not ? ` Not: ${p.proves.not}` : ''}`)
    for (const [p, left] of wantedList.map(p => [p, p.games.filter(g => !proved(p.id, g))])) if (left.length) say(`${p.id.padEnd(24)} PoE ${left.join(' and ')}. Not written yet.${waits(p) ? ` ${waits(p)}.` : ''}`)
    return 0
  }
  for (const id of o.only ?? []) if (!parts.some(p => p.id === id)) { say(`There is no part "${id}". --list has them all.`); return 2 }
  const runs = fs.existsSync(pc.out) ? fs.readdirSync(pc.out).filter(d => /^\d{8}-\d{6}$/.test(d) && fs.existsSync(path.join(pc.out, d, 'results.json'))).sort() : []
  const last = runs.at(-1), earlier = o.failed && last ? JSON.parse(fs.readFileSync(path.join(pc.out, last, 'results.json'), 'utf8')) : null
  if (o.failed && !earlier) { say('There is no earlier run to take the failed parts from.'); return 2 }

  const bin = o.app ? path.resolve(o.app) : pc.bin, tool = name => path.join(bin, name + pc.exe)
  const home = path.join(pc.out, 'data')
  try {
    folders = pc.folders()
    const why = badFolder(pc.out, folders) ?? badMoment(pc.tasks(), process.pid)
    if (why) throw new Error(why)
    for (const f of [tool('woke-app'), tool('examples/guard'), tool('examples/acts'), tool('examples/press'), ...Object.values(pc.files)]) if (!fs.existsSync(f)) throw new Error(`Missing: ${f}. README.md says how to build it.`)
    // Left of a run that was killed. Only ever this script's own.
    fs.rmSync(home, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 })
    fs.mkdirSync(home, { recursive: true })
  } catch (e) { say(`Not started: ${e.message}`); return 2 }
  let registry = pc.registry ?? (() => [])
  try { registry() } catch (e) { registry = () => []; say(`(What starts with Windows and the list of apps can't be read, so they aren't compared: ${e.message.slice(0, 200)})`) }
  const all = () => new Map([...look(folders), ...registry()])
  const before = all()
  const screen = /## screen (\d+) (\d+) (\d+)/.exec(spawnSync(tool('examples/guard'), [], { encoding: 'utf8' }).stdout ?? '')
  if (!screen) { say("Not started: guard doesn't say how big the screen is."); return 2 }
  const [w, h, dpi] = screen.slice(1).map(Number)
  // Caps Lock, Num Lock and Scroll Lock are the player's: a part that ends half way must not leave one changed.
  const lit = (...want) => { const said = spawnSync(tool('examples/guard'), ['lights', ...want], { encoding: 'utf8', timeout: 15000 }).stdout ?? ''; return { now: /^## lights ((?:\w+=(?:on|off) ?){3})\r?$/m.exec(said)?.[1] ?? null, why: /^## lights not put back: (.*?)\r?$/m.exec(said)?.[1] ?? '' } }
  const lights = { read: () => lit().now, put: want => lit(...want.split(' ')).why }
  if (!lights.read()) { say("Not started: guard doesn't say which lights of the keyboard are on. Build it again."); return 2 }
  const exe = fs.readFileSync(tool('woke-app'))
  const sum = file => crypto.createHash('sha256').update(file).digest('hex').slice(0, 12), build = sum(exe)
  if (!exe.includes(STOPS)) { say(`Not started: this build has no guard, so nothing was started. ${tool('woke-app')} doesn't stop itself when a test would use real folders. Build a newer one.`); return 2 }
  // Tests of an older program under the new version's name say nothing about either.
  const newer = newerCode(tool('woke-app'))
  if (newer === null) say("(cargo's list of this build's files isn't beside it, so it can't be told whether its code has changed since.)")
  else if (newer.length) { say(`Not started: the app is older than its code, so the last build failed or was left out. Changed since: ${newer.slice(0, 3).join(', ')}${newer.length > 3 ? ` and ${newer.length - 3} more` : ''}. Build it again.`); return 2 }
  // The one key to every start: guard-stops passed, in this run, with this very program.
  let guarded = false
  // Starts with --test, such as a player's own but for that word: only with a program that knows it,
  // which is looked up in the file, and after guard-stops tried it with just that.
  const knows = exe.includes(KNOWS_TEST), tried = new Set()
  if (!knows) say(`This build lacks the text "${KNOWS_TEST}": the runs ${Object.keys(OPEN).join(', ')} aren't started with it.`)

  // Nothing of the player's own variables reaches the app. Those let through only say how acts.exe plays.
  const clean = Object.fromEntries(Object.entries(process.env).filter(([k]) => SWITCHES.test(k) || !/^(WOKE_|PRESS_|READS$|ACTS_|DRIVE_|WEBVIEW2_)/i.test(k)))
  const switched = Object.entries(clean).filter(([k]) => SWITCHES.test(k))
  if (switched.length) say(`Played with ${switched.map(([k, v]) => `${k}=${v}`).join(' ')}.`)
  // The folders made for starts, and what a part put in each made-up user's folder.
  const made = new Set(), put = new Map()
  // Something opened half way: the run ends there. The last app of ours may just be going.
  const free = () => {
    let why = badMoment(pc.tasks(), process.pid)
    if (why?.startsWith('The native app')) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 1500); why = badMoment(pc.tasks(), process.pid) }
    if (why) throw new Halt(`${why} It was opened during the run.`)
    return null
  }
  const same = () => {
    let now = null
    try { now = sum(fs.readFileSync(tool('woke-app'))) } catch {}
    if (now !== build) throw new Halt('the app was built again during the run: guard-stops was about another program.')
  }
  let folderNo = 0, running = null
  const two = v => String(v).padStart(2, '0')
  const ctx = {
    live: o.live, screen: { w, h, dpi }, repo, native, tool, keys: pc.keys ?? path.join(native, 'tools/drive/keys.mjs'),
    /** A folder of its own for one start of the app, away once that is over. */
    folder: name => { const d = path.join(home, `${name}-${++folderNo}`); fs.mkdirSync(d, { recursive: true }); made.add(real(d)); return d },
    /** Whether this program has the word for starts without a title. */ knows,
    /** What the made-up user has before a start, for the runs of OPEN: `fill` puts it there. Nothing else may be in it then. */
    put: (user, fill = () => {}) => {
      const at = real(user), was = put.get(at) ?? new Map([['user', 'folder']])
      if (!made.has(at)) throw new Error(`${user} isn't a folder this run made.`)
      const more = changed(was, look({ user }))
      if (more.length) throw new Halt(`the made-up user's folder had something nobody put there: ${more.slice(0, 5).join('; ')}`)
      fill()
      put.set(at, look({ user }))
    },
    /** Settings for it: a new player's with these changes, or none, for a program that writes them itself. */
    settings: (kept, no, change = () => {}) => {
      const c = JSON.parse(fs.readFileSync(path.join(native, `crates/settings/data/poe${no}.json`), 'utf8')).default
      c.woke = { ...c.woke, setupDone: true }
      // Never the ones the app would find by itself, of neither game.
      for (const [at, n] of [[c, 1], [(c.woke.poe2 ??= {}), 2]]) {
        at.clientLog = path.join(kept, `Client${n}.txt`); at.gameConfig = path.join(kept, `game${n}.ini`)
        const lines = fs.readFileSync(path.join(repo, 'testing/fixtures/client-logs/version-lines.txt'), 'utf8').split('\n').filter(l => !l.startsWith('#') && l.includes(n === 2 ? 'poe2_production' : 'PoE release'))
        fs.writeFileSync(at.clientLog, lines.map(l => l.trim() + '\r\n').join(''))
        fs.writeFileSync(at.gameConfig, '[DISPLAY]\r\nborderless_windowed_fullscreen=true\r\nfullscreen=false\r\n[ACTION_KEYS]\r\nuse_flask_in_slot1=49\r\n')
      }
      change(c)
      fs.mkdirSync(path.join(kept, 'apt-data'), { recursive: true })
      fs.writeFileSync(path.join(kept, 'apt-data/config.json'), JSON.stringify(c))
    },
    /** Lines the game writes now, each what follows "[INFO Client 1] ". */
    logged: (kept, no, said) => {
      const d = new Date(), t = `${d.getFullYear()}/${two(d.getMonth() + 1)}/${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}`
      fs.appendFileSync(path.join(kept, `Client${no}.txt`), said.map(l => `${t} ${d.getTime() % 1e9} cff94598 [${/^Generating/.test(l) ? 'DEBUG' : 'INFO'} Client 21088] ${l}\r\n`).join(''))
    },
    /**
     * A start that the app's own guard has to stop. `change`: its variables to take away (null) or point at a
     * missing folder. Were the guard not to hold, the app would still find made-up AppData folders by their variables.
     * `alone`: with --test in place of a title, and all that keeps a start to itself.
     */
    startWrong: async (change, alone = false) => {
      if (alone && !knows) throw new Halt("this build doesn't know --test, so it would start as the player's own.")
      free()
      same()
      const dir = ctx.folder('guard'), at = name => { const d = path.join(dir, name); fs.mkdirSync(d); return d }
      const env = { ...clean, ...pc.files, WOKE_NATIVE_KEPT: at('kept'), WOKE_TEST_HOME: at('user'), LOCALAPPDATA: at('local'), APPDATA: at('roaming') }
      if (!inside(home, dir)) throw new Error(`${dir} isn't in ${home}`)
      for (const [name, to] of Object.entries(change)) if (to === null) delete env[name]; else env[name] = path.join(dir, to)
      const s = new Session(tool('examples/guard'), tool('woke-app'), ['--log', '--offline', ...(alone ? [TEST, '--no-setup'] : ['--title', 'Woke guard test'])], env, dir), from = Date.now()
      await within(s.ended, pc.wait ?? 10000)
      const ms = Date.now() - from, code = s.over ? s.code : null
      await s.close()
      if (alone && code === 78 && s.refused !== null) tried.add(Object.keys(change).sort().join())
      const wrote = fs.readdirSync(dir, { recursive: true }).filter(f => !['kept', 'user', 'local', 'roaming'].includes(f))
      fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 })
      return { code, said: s.refused !== null, ms, log: s.log, wrote, changed: trouble() }
    },
    /**
     * Every start of the app goes through here. `run`: its name in the list; `program`: what
     * plays the player; `app`: the app's own arguments, for the rules; `args(app)`: the program's, with the app in it.
     * `user`: the made-up user's folder, for the runs of OPEN one beside `kept`.
     */
    start: ({ run, program, args, app, kept, user = path.join(kept, 'user'), env = {} }) => {
      const all = { ...clean, ...pc.files, WOKE_NATIVE_KEPT: kept, WOKE_TEST_HOME: user, WOKE_NO_SEARCH: '1', ...(o.moves ? { ACTS_GAME_MOVES: '1' } : {}), ...env }
      if (!guarded) throw new Halt("guard-stops hasn't passed in this run, so the app isn't started.")
      if (Object.hasOwn(OPEN, run) && !knows) throw new Shut(`this build lacks the text "${KNOWS_TEST}", so nothing is started as "${run}". Build a newer one.`)
      fs.mkdirSync(all.WOKE_TEST_HOME, { recursive: true })
      same()
      // Its guard would take the new one for one that got away, and end the run.
      if (running && !running.over) throw new Error('the start before this one still runs')
      // Last of all: what runs beside us.
      const now = free()
      mayStart({ run, args: app, env: all, home, open: { passed: guarded && tried.size === 3 ? build : null, build, knows, made, put: put.get(real(all.WOKE_TEST_HOME)), now } })
      const s = new Session(tool('examples/guard'), program, args([tool('woke-app'), ...app]), all, kept)
      running = s
      Object.assign(s, { kept, user, filters: null })
      // Said before the first save: elsewhere than under this start's own user, nothing may be saved at all.
      s.until(l => {
        const to = l && /^ {2}app: filters where (.*)$/.exec(l)?.[1].trim()
        if (to) { s.filters = to; if (!path.isAbsolute(to) || !inside(user, to)) s.end("the app would save loot filters outside the made-up user's folder.") }
        return l === null ? null : undefined
      })
      // The app starts itself again after a crash or a setting: a start as any other.
      let apps = 0
      s.onApp = () => { if (++apps > 1) { const why = trouble(); if (why) s.end(why) } }
      if (put.has(real(user))) {
        const close = s.close.bind(s)
        // What the app wrote there is its own from now on.
        s.close = async () => { const left = await close(); if (fs.existsSync(user)) put.set(real(user), look({ user })); return left }
      }
      s.after = () => {
        keep(kept, path.join(ctx.results, 'files', path.basename(kept)))
        for (const d of [kept, user]) try { fs.rmSync(d, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }) } catch (e) { say(`(left for the next run to clear: ${e.message})`) }
      }
      return s
    }
  }
  const trouble = () => { const c = unnamed(changed(before, all())); return c.length ? `real folders changed during it. ${c.slice(0, 20).join('; ')}${c.length > 20 ? `; and ${c.length - 20} more` : ''}` : null }
  const redo = earlier && new Set(earlier.results.filter(r => ['FAIL', 'REFUSED', 'NOT REACHED'].includes(r.result)).map(r => `${r.id} poe${r.game}`))
  const live = p => o.live || !p.live
  // With --failed a part is played as often as it was, and what went wrong then stays in its result.
  const was = (p, g) => { const r = redo?.has(`${p.id} poe${g}`) && p.id !== 'guard-stops' && earlier.results.find(r => r.id === p.id && r.game === g); return r ? { ...r, build: earlier.build, same: earlier.build === build } : null }
  const times = (p, g) => { if (p.id === 'guard-stops') return 1; const r = was(p, g); return r?.tries ? r.tries.length - (r.old ?? 0) : o.repeat }
  const now = new Date()
  const stamp = `${now.getFullYear()}${two(now.getMonth() + 1)}${two(now.getDate())}-${two(now.getHours())}${two(now.getMinutes())}${two(now.getSeconds())}`
  if (earlier && earlier.build !== build) say(`The app was built again since the run of ${last}: what passed then keeps its result, marked as from there.`)
  let asked = false
  const stop = () => { if (asked) process.exit(130); asked = true; say('\nStopping, a moment...'); ctx.stop?.('it was stopped by hand').finally(() => process.exit(130)) }
  process.on('SIGINT', stop); process.on('SIGTERM', stop)
  try {
    const done = await play({
      areas, games: o.games, fresh: o.failed || !!o.only, first: { id: 'guard-stops', passed: () => { guarded = true } }, dir: path.join(pc.out, stamp), ctx, trouble, lights, say, times, past: was,
      wanted: (p, g) => p.id === 'guard-stops' || live(p) && (o.only ? o.only.includes(p.id) : redo || !p.named) && (!redo || redo.has(`${p.id} poe${g}`)),
      earlier: (earlier?.results ?? []).filter(r => r.id !== 'guard-stops'),
      unwritten: o.only ? [] : wantedList.flatMap(p => p.games.filter(g => !proved(p.id, g)).map(g => ({ id: p.id, game: g, why: waits(p) }))),
      about: { build, screen: `${w}x${h} at ${Math.round(dpi / 0.96)} %`, last, live: o.live, byHand, filters: () => { const [was, now] = [before, all()].map(filters); const many = new Set([...now].map(([n, v]) => path.basename(n) + v)).size
        return `Loot filters in the real game folders: ${many}, ${changed(was, now).length ? 'and something there CHANGED' : 'unchanged'}.` } }
    })
    const gone = pc.tasks().filter(t => ['woke-app.exe', 'acts.exe', 'press.exe', 'guard.exe'].includes(t.name.toLowerCase()))
    if (gone.length) say(`!!! still running: ${gone.map(t => t.path || t.name).join(', ')}`)
    return done.fine && !gone.length ? 0 : 1
  } finally { process.off('SIGINT', stop); process.off('SIGTERM', stop) }
}

if (process.argv[1] && import.meta.url === pathToFileURL(fs.realpathSync(process.argv[1])).href) {
  if (process.platform !== 'win32' && !process.argv.includes('--list')) { console.log('This runs on Windows. Its own tests: node --test tools/test/*.test.mjs'); process.exit(2) }
  const code = await main(process.argv.slice(2), windows())
  // Into a pipe, what was said last is still on its way.
  process.stdout.write('', () => process.exit(code))
}
