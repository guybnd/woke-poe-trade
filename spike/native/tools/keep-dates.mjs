// Gives every file of the repository the date its present content was first seen, for builds on
// GitHub. Cargo rebuilds a crate when a file is newer than its last build, and a fresh checkout
// makes every file new, so a saved target/ was worth little: all our crates were built again.
//   node tools/keep-dates.mjs      after the checkout and the restored target/, before cargo
// The dates are kept in target/kept-dates.json, saved and restored together with the builds.
// A file that isn't in it with the same content is new now, also if an older build knew it:
// a crate that a run in between didn't build must still see that its file changed.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

export async function keepDates (repo, kept) {
  let before = {}
  try { before = JSON.parse(fs.readFileSync(kept, 'utf8')) } catch (e) { if (e.code !== 'ENOENT') console.log(`starting over: ${e.message}`) }
  // What was edited since the checkout isn't what git's list says. Asked before any date is put
  // back: git trusts a file's date too, and would miss an edit of the same length.
  const edited = new Set(execFileSync('git', ['diff', '--name-only', '-z', 'HEAD'], { cwd: repo, encoding: 'utf8' }).split('\0'))
  const now = Math.floor(Date.now() / 1000)
  const after = {}
  const dates = []
  let same = 0
  // Folders too (-t): a build script can watch one, and its date then counts. A folder's id
  // changes with anything in it, a removed file included.
  const list = execFileSync('git', ['ls-tree', '-r', '-t', '-z', 'HEAD'], { cwd: repo, encoding: 'utf8', maxBuffer: 1 << 28 })
  for (const line of list.split('\0').filter(Boolean)) {
    const [, id, name] = /^\d+ \w+ (\w+)\t([^]*)$/.exec(line)
    if (edited.has(name)) { dates.push([name, now]); continue }
    const known = Object.hasOwn(before, name) && before[name][0] === id && before[name][1] <= now
    after[name] = known ? before[name] : [id, now]
    if (known) same++
    dates.push([name, after[name][1]])
  }
  const next = dates.values()
  await Promise.all(Array.from({ length: 32 }, async () => {
    for (const [name, date] of next) {
      try { await fs.promises.utimes(path.join(repo, name), date, date) } catch (e) { if (e.code !== 'ENOENT') throw e; delete after[name] }
    }
  }))
  fs.mkdirSync(path.dirname(kept), { recursive: true })
  fs.writeFileSync(kept, JSON.stringify(after))
  return { same, fresh: Object.keys(after).length - same }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
  const { same, fresh } = await keepDates(path.resolve(native, '../..'), path.join(native, 'target/kept-dates.json'))
  console.log(`${same} files and folders as in the saved build, ${fresh} new or changed`)
}
