// What a test run may never touch, and the proof that it didn't.
// The app asks Windows for the real AppData and Documents, so no variable keeps
// it away from them: only how it is started does. These are rules of the runner,
// whatever a list of parts says.
import fs from 'node:fs'
import path from 'node:path'

// `import` reads the settings today's app has on this PC, `filter-in-game` writes
// to Path of Exile's own folder, `desktop` starts the app as a player does. Each stays shut until the app has variables that
// put a made-up folder in place of the real one: name them here then.
export const BLOCKED = { import: null, 'filter-in-game': null, desktop: null }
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

/**
 * Throws unless the app may be started like this.
 * @param {{ run: string, args: string[], env: object, home: string, made: Set<string> }} s
 *   `run`: the name of the list's run; `home`: this run's own folder; `made`: kept folders the run put settings in.
 */
export function mayStart ({ run, args, env, home, made }) {
  const no = why => { throw new Error(`Refused to start the app: ${why}`) }
  if (run in BLOCKED) {
    const needs = BLOCKED[run]
    if (!needs) no(`"${run}" would use the player's real folders. It stays shut until the app can be given made-up ones.`)
    for (const name of needs) if (!env[name] || !inside(home, env[name])) no(`"${run}" needs ${name} to point inside ${home}.`)
  }
  const kept = env.WOKE_NATIVE_KEPT
  if (!kept || !path.isAbsolute(kept) || !inside(home, kept) || real(kept) === real(home)) no(`its folder has to be one of this run's own, not ${kept || 'the usual one'}.`)
  // The app's own guard asks for the same: a made-up user's folder, which is there.
  const user = env.WOKE_TEST_HOME
  if (!user || !path.isAbsolute(user) || !inside(home, user) || !fs.existsSync(user)) no(`WOKE_TEST_HOME has to be a folder of this run's own that is there, not ${user || 'missing'}.`)
  const at = args.indexOf('--title'), title = at < 0 ? '' : (args[at + 1] ?? '')
  if (title && title.split('|').some(t => REAL_TITLES.includes(t.trim().toLowerCase()))) no("it would look for the real game's window.")
  if (title.includes('|') && title.split('|').some(t => !t.trim())) no('one of its titles is empty.')
  // Without a title, and with nothing in its folder, it takes over the real settings by itself.
  if ((!title || title.startsWith('--')) && !(made.has(real(kept)) && fs.existsSync(path.join(kept, 'apt-data')))) no('without --title it needs settings this run made.')
}

/** The line the app stops with rather than use a real folder in a test (crates/home), which ends it with 78. */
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
