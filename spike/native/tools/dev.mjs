// The dev copy: the whole app from unreleased code, on Guy's laptop, for them to play with while it's made.
//
//   node tools/dev.mjs "Shorter tooltips"                               this worktree as it is, committed or not
//   node tools/dev.mjs "Shorter tooltips" --from ~/work/native-lane-1   a workspace on the devbox
//   ... --alone                                                         without the other features being tried
//
// The devbox builds it (dev.sh). It then waits on the dock as an update: Guy presses Restart when it suits, and the game
// stays open. Nothing restarts by itself. The title is what they read there: say what is new, in a few words.
// Every feature loaded before stays in until it is merged, so two threads don't take each other's away.
// The dev copy itself: the one that runs, or else the one that ran last (`.woke-dev-copy` in Guy's own folder), whichever
// clone this is started from. The first time, the folder `dev` beside the clone. How Guy opens it: dev-start.mjs.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { devbox, reach } from './devbox.mjs'
import { sum } from './passed.mjs'

const here = path.dirname(fileURLToPath(import.meta.url))
const read = file => { try { return JSON.parse(fs.readFileSync(file, 'utf8')) } catch { return null } }

export function asked (args) {
  const at = args.indexOf('--from'), from = at < 0 ? null : args[at + 1]
  if (at >= 0 && !/^[\w~/.+-]+$/.test(from ?? '')) throw new Error('--from: which folder on the devbox?')
  const words = args.filter((a, i) => a !== '--alone' && (at < 0 || (i !== at && i !== at + 1)))
  if (words.length !== 1 || words[0].startsWith('-') || !words[0].trim()) throw new Error('Say what is new, in quotes: node tools/dev.mjs "Shorter tooltips"')
  const title = words[0].replace(/\s+/g, ' ').trim()
  if (title.length > 60) throw new Error('A shorter title: it stands on the dock. 60 letters at most.')
  return { title, from, alone: args.includes('--alone') }
}

/** Where the programs of this name run from. */
export function running () {
  const ask = "Get-CimInstance Win32_Process -Filter \"name='woke-app.exe'\" | ForEach-Object ExecutablePath"
  try { return execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', ask], { encoding: 'utf8', timeout: 20_000 }).split(/\r?\n/).filter(Boolean) } catch { return [] }
}

/** The dev copy's folder: of the one that runs, else of the one that ran last, else `beside`. An installed app is none. */
export function home (beside, runs, note) {
  const is = folder => fs.existsSync(path.join(folder, 'current.json'))
  const now = runs.filter(p => /^\d{8}-\d{6}$/.test(path.basename(path.dirname(p)))).map(p => path.resolve(p, '../..')).find(is)
  if (now) { fs.writeFileSync(note, now); return now }
  const last = fs.existsSync(note) ? fs.readFileSync(note, 'utf8').trim() : ''
  return last && is(last) ? last : beside
}

/** What in the folder no version needs any more: nothing but versions and files that this made itself. */
export function spare (folder) {
  const used = ['queued', 'current', 'before'].map(n => read(path.join(folder, `${n}.json`))).filter(Boolean).flatMap(v => [v.id, v.files])
  return fs.readdirSync(folder).filter(n => /^(\d{8}-\d{6}|files-[0-9a-f]{12})$/.test(n) && !used.includes(n))
}

/** Puts what came (`<folder>/incoming`) in its place. `queued.json` comes last, whole: the app looks at any moment. */
export function put (folder) {
  const from = path.join(folder, 'incoming'), v = read(path.join(from, 'new.json'))
  if (!v || !fs.existsSync(path.join(from, v.id, 'woke-app.exe'))) throw new Error('What came from the devbox isn\'t whole. Nothing was changed.')
  for (const n of [v.files, v.id]) if (fs.existsSync(path.join(from, n)) && !fs.existsSync(path.join(folder, n))) fs.renameSync(path.join(from, n), path.join(folder, n))
  if (!fs.existsSync(path.join(folder, v.files, 'page/index.html'))) throw new Error(`${v.files} is missing. Nothing was changed.`)
  fs.renameSync(path.join(from, 'new.json'), path.join(folder, 'queued.json'))
  // One that still runs can't be removed: the next time, then.
  for (const n of spare(folder)) try { fs.rmSync(path.join(folder, n), { recursive: true }) } catch {}
  return v
}

async function main (args) {
  const { title, from, alone } = asked(args), began = Date.now()
  const cwd = process.cwd(), git = (a, env = {}) => execFileSync('git', a, { cwd, encoding: 'utf8', env: { ...process.env, ...env } }).trim()
  const box = devbox(cwd)
  if (process.platform !== 'win32' || !box?.host) throw new Error('Run it on Guy\'s laptop: the dev copy is there. For a workspace on the devbox: --from <its folder>.')
  const ssh = [...reach(box), box.host], far = path.posix.join(box.work, 'woke-poe-trade')
  let name, commit
  if (from) {
    // The same as sum() does here: committed or not, and what is staged there stays as it is.
    const there = `set -e; cd ${from}; cd "$(git rev-parse --show-toplevel)"; i=$(mktemp); cp "$(git rev-parse --git-path index)" $i; GIT_INDEX_FILE=$i git add -A; t=$(GIT_INDEX_FILE=$i git write-tree); rm -f $i; git commit-tree $t -p HEAD -m 'Dev copy'; git rev-parse --abbrev-ref HEAD`
    ;[commit, name] = execFileSync('ssh', [...ssh, there], { encoding: 'utf8' }).trim().split('\n')
  } else {
    commit = git(['commit-tree', sum(cwd), '-p', 'HEAD', '-m', 'Dev copy'])
    name = git(['rev-parse', '--abbrev-ref', 'HEAD'])
  }
  if (name === 'HEAD') name = path.basename(from ?? git(['rev-parse', '--show-toplevel']))
  name = name.replace(/[^\w-]+/g, '-')
  if (!from) git(['push', '-qf', `ssh://${box.host}${far}`, `${commit}:refs/dev/${name}`], { GIT_SSH_COMMAND: `ssh ${reach(box).map(h => `'${h}'`).join(' ')}` })

  const beside = path.resolve(cwd, git(['rev-parse', '--git-common-dir']), '../../dev')
  const folder = home(beside, running(), path.join(os.homedir(), '.woke-dev-copy')), into = path.join(folder, 'incoming')
  fs.mkdirSync(folder, { recursive: true })
  // One at a time here too. A lock whose process is gone was left behind.
  const lock = path.join(folder, 'loading')
  for (;;) {
    try { fs.writeFileSync(lock, String(process.pid), { flag: 'wx' }); break } catch {}
    try { process.kill(Number(fs.readFileSync(lock, 'utf8')), 0) } catch (e) { if (e.code !== 'EPERM') { fs.rmSync(lock, { force: true }); continue } }
    await new Promise(resolve => setTimeout(resolve, 1000))
  }
  try {
    fs.rmSync(into, { recursive: true, force: true }); fs.mkdirSync(into)
    const has = fs.readdirSync(folder).filter(n => n.startsWith('files-')).map(n => n.slice(6)).join(',') || '-'
    const build = spawn('ssh', [...ssh, `bash -s ${box.work} ${name} ${commit} ${Buffer.from(title).toString('base64')} ${alone ? 'alone' : '-'} ${has}`], { stdio: ['pipe', 'pipe', 'inherit'] })
    const unpack = spawn('tar', ['-xzf', '-'], { cwd: into, stdio: ['pipe', 'inherit', 'ignore'] })
    build.stdout.pipe(unpack.stdin); unpack.stdin.on('error', () => {})
    build.stdin.end(fs.readFileSync(path.join(here, 'dev.sh'), 'utf8').replaceAll('\r\n', '\n'))
    const ends = p => new Promise(resolve => p.on('close', resolve).on('error', () => resolve(1)))
    const [built, unpacked] = await Promise.all([ends(build), ends(unpack)])
    if (built !== 0) throw new Error(built === 255 ? 'The devbox doesn\'t answer: it needs Guy\'s own network. Nothing was changed.' : 'Nothing was changed on the laptop.')
    if (unpacked !== 0) throw new Error('It didn\'t arrive whole. Nothing was changed.')
    const v = put(folder)
    fs.copyFileSync(path.join(here, 'dev-start.mjs'), path.join(folder, 'dev-start.mjs'))
    fs.copyFileSync(path.join(here, 'dev-start.cmd'), path.join(folder, 'Woke dev.cmd'))
    console.log(`It waits on the dock of ${folder}: ${v.title}. ${Math.round((Date.now() - began) / 1000)} s.\nIn it: ${v.has.join('; ')}.\nTell Guy what to try. What the app says goes to ${path.join(folder, 'data', 'native-log.txt')}`)
  } finally { fs.rmSync(into, { recursive: true, force: true }); fs.rmSync(lock, { force: true }) }
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2)).catch(e => { console.error(e.message); process.exitCode = 1 })
