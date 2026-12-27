// A new worktree starts with the compiled results of another one instead of nothing.
//
//   node tools/warm.mjs save              in the worktree to copy from: builds it and notes the commit it was built from
//   node tools/warm.mjs from <worktree>   in a new worktree that has built nothing yet: takes over what that one built
//
// Cargo goes by file times. So each file that git says is the same in both gets the time it has there, and
// counts as built; every other file keeps its new time, and is built again with all that uses it. Nothing is
// taken over from a worktree that was changed since its build, or into one with changes of its own.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
/** What is built, and the folders under target/ it ends up in: the app to try, and every module's tests. */
const BUILDS = [
  ['build', '--offline', '--profile', 'fast', '-p', 'woke-app', '--bin', 'woke-app'],
  // A module whose tests don't compile doesn't cost the others theirs: it's only not there to take over.
  ['test', '--tests', '--offline', '--workspace', '--no-run', '--no-fail-fast'],
  ['check', '--offline', '--workspace', '--tests', '--keep-going']
]
const FOLDERS = ['fast', 'debug']
const STAMP = 'warm.json'

const git = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', maxBuffer: 1 << 29, stdio: ['ignore', 'pipe', 'pipe'] })
const top = dir => path.resolve(git(dir, 'rev-parse', '--show-toplevel').trim())
const head = dir => git(dir, 'rev-parse', 'HEAD').trim()
const changes = dir => git(dir, 'status', '--porcelain').trim()

/** Every file of a commit: its path, and git's name for what is in it. */
export function files (dir, commit) {
  const out = new Map()
  for (const l of git(dir, 'ls-tree', '-r', '-z', commit).split('\0')) {
    const m = l.match(/^(\d+) blob ([0-9a-f]+)\t([\s\S]+)$/)
    if (m && m[1] !== '120000') out.set(m[3], m[2])
  }
  return out
}

/** Every folder of a commit, the same way. */
export function folders (dir, commit) {
  const out = new Map()
  for (const l of git(dir, 'ls-tree', '-r', '-d', '-z', commit).split('\0')) { const m = l.match(/^\d+ tree ([0-9a-f]+)\t([\s\S]+)$/); if (m) out.set(m[2], m[1]) }
  return out
}

/** Gives the files of `to` that are the same in `from` their time there. How many were, and how many weren't. */
export function takeTimes (from, fromCommit, to, toCommit) {
  const there = files(from, fromCommit), here = files(to, toCommit)
  let same = 0, other = 0
  const now = new Date()
  for (const [f, blob] of here) {
    const file = path.join(to, f)
    if (there.get(f) === blob) { const t = fs.statSync(path.join(from, f)); fs.utimesSync(file, t.atime, t.mtime); same++ } else { fs.utimesSync(file, now, now); other++ }
  }
  // Cargo looks at the folders' times too, where a build script watches a whole one.
  const before = folders(from, fromCommit)
  for (const [d, tree] of folders(to, toCommit)) if (before.get(d) === tree) { const t = fs.statSync(path.join(from, d)); fs.utimesSync(path.join(to, d), t.atime, t.mtime) }
  return { same, other }
}

function save () {
  const root = top(native), stamp = path.join(native, 'target', STAMP)
  if (changes(root)) throw new Error('This worktree has changes that are not committed.')
  const commit = head(root)
  fs.rmSync(stamp, { force: true })
  const broken = []
  for (const args of BUILDS) {
    const r = spawnSync('cargo', args, { cwd: native, stdio: 'inherit' })
    if (r.status === 0) continue
    if (args[0] === 'build' || r.status !== 101) throw new Error(`cargo ${args[0]} failed, so nothing is saved.`)
    broken.push(args[0])
  }
  if (changes(root) || head(root) !== commit) throw new Error('The worktree changed while it was built, so nothing is saved.')
  fs.writeFileSync(stamp, JSON.stringify({ commit }))
  console.log(`Saved: ${commit.slice(0, 9)} can be taken over from ${root}`)
  if (broken.length) console.log(`Not all of it: cargo ${broken.join(' and cargo ')} found errors, named above.`)
}

function copy (source, target) {
  if (process.platform !== 'win32') return fs.cpSync(source, target, { recursive: true, preserveTimestamps: true })
  // Under 8 is robocopy's way of saying it went well.
  const r = spawnSync('robocopy', [source, target, '/E', '/COPY:DAT', '/DCOPY:DAT', '/MT:16', '/R:1', '/W:1', '/NFL', '/NDL', '/NJH', '/NJS', '/NP'], { stdio: 'ignore' })
  if (r.status === null || r.status >= 8) throw new Error(`The copy failed (robocopy ${r.status}).`)
}

function takeOver (given) {
  if (!given) throw new Error('From which worktree?')
  const from = top(path.resolve(given)), to = top(native), sub = path.relative(to, native)
  const there = path.join(from, sub, 'target'), here = path.join(native, 'target'), stamp = path.join(there, STAMP)
  if (from === to) throw new Error('That is this worktree.')
  if (FOLDERS.some(f => fs.existsSync(path.join(here, f)))) throw new Error('Something was built here already: cargo goes on from that.')
  if (!fs.existsSync(stamp)) throw new Error(`Nothing is saved in ${from}. Run "node tools/warm.mjs save" there.`)
  const { commit } = JSON.parse(fs.readFileSync(stamp, 'utf8'))
  if (changes(from) || head(from) !== commit) throw new Error(`${from} changed since it was saved.`)
  if (changes(to)) throw new Error('This worktree has changes already. Commit them first.')
  const t = Date.now(), part = f => path.join(here, f + '.part')
  const drop = () => FOLDERS.forEach(f => fs.rmSync(part(f), { recursive: true, force: true }))
  drop()
  try {
    for (const f of FOLDERS) copy(path.join(there, f), part(f))
    // Someone built there during the copy: it may be half of each.
    if (!fs.existsSync(stamp) || changes(from) || head(from) !== commit) throw new Error(`${from} changed during the copy.`)
  } catch (e) { drop(); throw e }
  const n = takeTimes(from, commit, to, head(to))
  for (const f of FOLDERS) fs.renameSync(part(f), path.join(here, f))
  console.log(`Taken over from ${commit.slice(0, 9)} in ${Math.round((Date.now() - t) / 1000)} s: ${n.same} files are the same, ${n.other} are not.`)
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  try {
    if (process.argv[2] === 'save') save()
    else if (process.argv[2] === 'from') takeOver(process.argv[3])
    else { console.log('node tools/warm.mjs save | from <worktree>'); process.exitCode = 2 }
  } catch (e) { console.error(e.message); process.exitCode = 1 }
}
