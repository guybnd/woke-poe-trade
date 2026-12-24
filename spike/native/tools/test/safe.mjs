// What a test run may never touch, and the proof that it didn't.
// The app asks Windows for the real AppData and Documents, so no variable keeps
// it away from them: only how it is started does. These are rules of the runner,
// whatever a list of parts says.
import fs from 'node:fs'
import path from 'node:path'

// Runs that go where a player's own folders would be: `import` takes over what today's app
// saved, `filter-in-game` writes to the game's folder, `desktop` starts the app as a player does.
// They start only as `mayOpen` below says, all of it. `title`: with the title of a stand-in all the same.
export const OPEN = { import: { title: false }, 'filter-in-game': { title: true }, desktop: { title: false } }
/** Makes any start a test by itself (crates/home), in a program that has this text. */
export const TEST = '--test', KNOWS_TEST = '[woke-home] --test makes this run a test by itself'
const REAL_TITLES = ['path of exile', 'path of exile 2']

const low = p => (process.platform === 'win32' ? p.toLowerCase() : p)
/** Where it really is, behind links, also when its last parts aren't there yet. */
export function real (p) {
  p = path.resolve(p)
  const missing = []
  while (!fs.existsSync(p) && path.dirname(p) !== p) { missing.unshift(path.basename(p)); p = path.dirname(p) }
  return path.join(fs.realpathSync.native(p), ...missing)
}
export function inside (folder, p) {
  const away = path.relative(low(real(folder)), low(real(p)))
  return away === '' || (!away.startsWith('..') && !path.isAbsolute(away))
}
/** The names straight in a folder that are looked at, where it holds other programs' too. */
function some ({ dir, only }) { try { return fs.readdirSync(dir).filter(n => only.test(n)) } catch { return [] } }
/** Why this can't be the folder for tests, or null. Neither in a real one nor around it. */
export function badFolder (out, folders) {
  for (const [name, folder] of Object.entries(folders).flatMap(([n, f]) => (typeof f === 'string' ? [[n, f]] : some(f).map(c => [n, path.join(f.dir, c)])))) {
    if (inside(folder, out) || inside(out, folder)) return `${out} is ${name} (${folder}), or beside it in one folder. Tests never use that.`
  }
  return null
}
const WOKE = /[\\/][^\\/"]*woke[^\\/"]*[\\/]/i
/**
 * Why the PC can't be used now, or null. Only ever says so: closing it is the player's.
 * @param {{ name: string, path?: string | null, cmd?: string | null, pid?: number, parent?: number }[]} tasks  what runs
 * @param {number} own  this script's process: what it started doesn't count
 */
export function badMoment (tasks, own = -1) {
  const ours = new Set([own])
  for (let more = true; more;) { more = false; for (const t of tasks) if (!ours.has(t.pid) && ours.has(t.parent)) { ours.add(t.pid); more = true } }
  for (const t of tasks) {
    if (t.pid !== undefined && ours.has(t.pid)) continue
    const name = t.name.toLowerCase(), at = `(${t.path || t.cmd || t.name})`, about = `${t.path ?? ''} ${t.cmd ?? ''}`
    if (name.startsWith('pathofexile')) return `Path of Exile is running ${at}: close it first.`
    if (/^woke poe trade.*\.exe$/.test(name)) return `Today's app is running ${at}: quit it first. Both want the same keys, and its settings change while it runs.`
    if (name === 'woke-app.exe') return `The native app is running ${at}: quit it first.`
    if (name === 'electron.exe') {
      if (WOKE.test(about)) return `A copy of today's app runs from its source ${at}: quit it first. Both want the same keys, and its settings change while it runs.`
      if (!t.path) return `An electron.exe runs, and Windows doesn't say from where (number ${t.pid ?? '?'}). It may be a copy of today's app: quit it first, or start this the way that one was started.`
    }
    if (name === 'node.exe' && WOKE.test(about) && /electron/i.test(t.cmd ?? '')) return `A copy of today's app is run by node ${at.slice(0, -1)}, ${t.cmd}): quit it first.`
    if (name === 'logonui.exe') return 'The screen is locked.'
  }
  return null
}

/** Whether there are saved answers in it, as crates/net/src/saved.rs reads them. */
function answers (web) { try { return path.isAbsolute(web) && fs.readdirSync(path.join(web, 'http')).length > 0 } catch { return false } }

/**
 * Throws unless the app may be started like this.
 * @param {{ run: string, args: string[], env: object, home: string, open?: object }} s
 *   `run`: the name of the list's run; `home`: this run's own folder; `open`: see mayOpen.
 */
export function mayStart ({ run, args, env, home, open }) {
  const no = why => { throw new Error(`Refused to start the app: ${why}`) }
  const kept = env.WOKE_NATIVE_KEPT
  if (!kept || !path.isAbsolute(kept) || !inside(home, kept) || real(kept) === real(home)) no(`its folder has to be one of this run's own, not ${kept || 'the usual one'}.`)
  // The app's own guard asks for the same: a made-up user's folder, which is there.
  const user = env.WOKE_TEST_HOME
  if (!user || !path.isAbsolute(user) || !inside(home, user) || !fs.existsSync(user)) no(`WOKE_TEST_HOME has to be a folder of this run's own that is there, not ${user || 'missing'}.`)
  // Without this word a check searches by itself, so nothing real may be there to answer it. Also with --live: `sites` are for pages alone.
  if (!env.WOKE_NO_SEARCH && !args.includes('--offline') && !answers(env.WOKE_SAVED_WEB)) no(`"${run}" has no WOKE_NO_SEARCH, so it may search by itself: that takes --offline, or a WOKE_SAVED_WEB with saved answers in it, and ${env.WOKE_SAVED_WEB ? `there are none in ${env.WOKE_SAVED_WEB}` : 'it has neither'}. It would ask the real trade site.`)
  const at = args.indexOf('--title'), title = at < 0 ? '' : (args[at + 1] ?? '')
  if (title && title.split('|').some(t => REAL_TITLES.includes(t.trim().toLowerCase()))) no("it would look for the real game's window.")
  if (title.includes('|') && title.split('|').some(t => !t.trim())) no('one of its titles is empty.')
  const titled = title && !title.startsWith('--')
  if (Object.hasOwn(OPEN, run)) { mayOpen({ run, args, env, home, titled, open }, no); return }
  // Without a title it looks for the real game, and with nothing in its folder it takes over the real settings.
  if (!titled) no(`without --title only ${Object.keys(OPEN).filter(r => !OPEN[r].title).join(' and ')} may start.`)
}
/**
 * Each of these has to hold for a run of OPEN. What it can't see for itself is in `open`:
 * @param {{ passed: string | null, build: string, knows: boolean, made: Set<string>, put: Map<string, string> | undefined, now: string | null }} open
 *   `passed`: the sum of the program that guard-stops passed with in this run, its `--test` starts too; `build`: the sum now;
 *   `knows`: the program has KNOWS_TEST, looked up in the file; `made`: the folders this run made, where they really are;
 *   `put`: what the part put in the made-up user's folder; `now`: what runs beside us, looked at a moment ago.
 */
function mayOpen ({ run, args, env, home, titled, open }, no) {
  if (!open) no(`"${run}" needs the checks of a whole run.`)
  if (!open.knows) no(`"${run}": this build lacks the text that says it knows --test.`)
  if (!open.passed || open.passed !== open.build) no(`"${run}": guard-stops hasn't passed in this run with --test and this very program.`)
  if (!args.includes(TEST)) no(`"${run}" needs ${TEST} in its arguments.`)
  if (OPEN[run].title && !titled) no(`"${run}" needs --title.`)
  const [user, kept] = [real(env.WOKE_TEST_HOME), real(env.WOKE_NATIVE_KEPT)]
  for (const f of [user, kept]) if (!open.made.has(f) || !inside(home, f) || f === real(home)) no(`"${run}": ${f} isn't a folder this run made.`)
  if (inside(user, kept) || inside(kept, user)) no(`"${run}": the made-up user's folder and the app's may not lie in each other.`)
  // The internet too: only answers of this run or of the repo.
  if (!args.includes('--offline') && !(env.WOKE_SAVED_WEB && fs.existsSync(path.join(env.WOKE_SAVED_WEB, 'http')))) no(`"${run}" needs saved answers in place of the internet.`)
  if (!open.put) no(`"${run}": nothing says what was put in the made-up user's folder.`)
  const more = changed(open.put, look({ user })), links = linked(user)
  if (more.length) no(`"${run}": the made-up user's folder isn't as the part left it: ${more.slice(0, 5).join('; ')}`)
  if (links.length) no(`"${run}": the made-up user's folder has links that lead elsewhere: ${links.slice(0, 5).join(', ')}`)
  if (open.now) no(`"${run}": ${open.now}`)
}
/** The links in a folder, junctions too: where they lead is no folder of ours. */
function linked (dir) {
  return fs.readdirSync(dir, { recursive: true, withFileTypes: true }).filter(f => f.isSymbolicLink()).map(f => path.join(f.parentPath, f.name))
}

/** The line the app stops with rather than use a real folder in a test (crates/home), which ends it with 78. */
/** Sites no part may reach, also not with --live: the game's own, and where somebody signs in or trades. */
const NEVER = /pathofexile|(^|\.)(grindinggear|garena|kakaogames|kakao|daum|qq|steampowered|steamcommunity|epicgames|google|youtube|live|microsoft|microsoftonline|apple|facebook|discord|discordapp|twitch|gitlab|patreon|paypal)\.[a-z.]+$|(^|\.)(poe\.trade|github\.com)$|(^|\.)(login|signin|auth|oauth|accounts?|sso|id|trade)\./
/** The real sites a part named, each a plain host name. Anything else is a mistake in the part. */
export function sites (named) {
  for (const h of named) {
    if (typeof h !== 'string' || !/^([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z]{2,}$/.test(h)) throw new Error(`"${h}" isn't a plain host name: no *, no path, no port, small letters.`)
    if (NEVER.test(h)) throw new Error(`${h} is never reached by a test: the game's own site, or one where somebody signs in or trades.`)
  }
  return [...new Set(named)]
}
/** What a browser of the app may ask: this PC, and those. */
export const hostRules = named => ['MAP * ~NOTFOUND ', ' EXCLUDE 127.0.0.1', ...sites(named).map(h => ` EXCLUDE ${h}`)].join(',')

export const STOPS = "Stopped: a test would have used the real user's folders"

/**
 * Names, sizes and times of change of all there is in these folders. Never what is in a file.
 * A folder is a path, or `{ dir, only }` for the names straight in it that fit `only`.
 */
export function look (folders) {
  const seen = new Map()
  const walk = (dir, name) => {
    let list
    try { list = fs.readdirSync(dir, { withFileTypes: true }) } catch (e) { if (e.code !== 'ENOENT') seen.set(name, `can't be read: ${e.code}`); return }
    for (const f of list) {
      const p = path.join(dir, f.name), n = `${name}/${f.name}`
      if (f.isDirectory()) { seen.set(n, 'folder'); walk(p, n) } else { try { const s = fs.lstatSync(p); seen.set(n, `${s.size} bytes, ${s.mtimeMs}`) } catch { seen.set(n, 'gone while looking') } }
    }
  }
  // That it is there at all counts too: one that wasn't may come.
  const whole = (dir, name) => {
    let s
    try { s = fs.lstatSync(dir) } catch { return }
    if (!s.isDirectory() && !s.isSymbolicLink()) { seen.set(name, `${s.size} bytes, ${s.mtimeMs}`); return }
    seen.set(name, 'folder')
    walk(dir, name)
  }
  for (const [name, f] of Object.entries(folders)) if (typeof f === 'string') whole(f, name); else for (const n of some(f)) whole(path.join(f.dir, n), `${name}/${n}`)
  return seen
}
export function changed (before, after) {
  const out = []
  for (const [n, was] of before) if (!after.has(n)) out.push(`gone: ${n}`); else if (after.get(n) !== was) out.push(`changed: ${n}`)
  for (const n of after.keys()) if (!before.has(n)) out.push(`new: ${n}`)
  return out
}

/** The loot filters in the game's own folders, of what `look` saw. */
const FILTER = /path of exile.*\.filter$/i
export const filters = seen => new Map([...seen].filter(([n]) => FILTER.test(n)))
/** `changed` without the names of a player's filters: how many, and in which folder. */
export function unnamed (list) {
  const n = new Map(), rest = []
  for (const l of list) {
    if (!FILTER.test(l)) { rest.push(l); continue }
    const what = `${l.slice(0, l.indexOf(':'))}: a loot filter in ${l.slice(l.indexOf(':') + 2, l.indexOf('/'))}`
    n.set(what, (n.get(what) ?? 0) + 1)
  }
  return [...[...n].map(([what, many]) => (many > 1 ? `${what} (${many} of them)` : what)), ...rest]
}
