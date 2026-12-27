// The check (check.mjs) on another machine, for when Path of Exile is open here: the devbox, or else GitHub's
// (.github/workflows/native-check.yml says which). `check.mjs --github` uses this, and join.mjs by itself.
// The last commit's files go up as one commit on the release branch, on a branch of their own that is gone at the end.
// GitHub is public: that is why only committed files go, and never by themselves while you write.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { note } from './times.mjs'

export const WORKFLOW = '.github/workflows/native-check.yml'
/** Until GitHub has made a run of it: a few seconds. */
const APPEARS = 90_000
const wait = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)

/** What check.mjs is asked to do there, from the commit's message. */
export const asked = message => message.match(/^Check: *(.*)$/m)?.[1].split(/\s+/).filter(Boolean) ?? []
export const branchFor = own => `native-now-${own.replace(/^native-/, '').replace(/[^\w.-]+/g, '-')}`

const gh = (cwd, ...a) => { const r = spawnSync('gh', a, { cwd, encoding: 'utf8', maxBuffer: 1 << 28 }); return { code: r.status ?? 1, text: (r.stdout ?? '').trim(), error: (r.stderr ?? String(r.error ?? '')).trim() } }

/**
 * 0: passed there. 1: failed there. 3: nothing was checked, and it has said why.
 * `args` for check.mjs there; `to`: a folder for the pictures; `call` is gh, for the test of this.
 */
export function onGithub (cwd, { args = [], to, onto, say = console.log, call = gh, pause = wait } = {}) {
  const from = Date.now()
  const git = (...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim()
  const top = git('rev-parse', '--show-toplevel')
  if (!fs.existsSync(path.join(top, WORKFLOW))) return say('NOTHING WAS CHECKED. This branch has no check on GitHub yet: merge origin/native-release-prep.'), 3
  if (git('status', '--porcelain')) return say('NOTHING WAS CHECKED. Commit first: only committed files go to GitHub.'), 3
  onto ??= git('merge-base', 'origin/native-release-prep', 'HEAD')
  const own = git('rev-parse', '--abbrev-ref', 'HEAD'), branch = branchFor(own)
  // No [skip ci] in it: that would start nothing.
  const commit = git('commit-tree', 'HEAD^{tree}', '-p', onto, '-m', `Check of ${own}`, '-m', `Check: ${args.join(' ')}`)
  git('push', '-q', '-f', 'origin', `${commit}:refs/heads/${branch}`)
  try {
    let id, url
    while (!id) {
      const r = call(cwd, 'run', 'list', '--commit', commit, '--json', 'databaseId,workflowName,url')
      const run = r.code ? null : JSON.parse(r.text || '[]').find(x => x.workflowName === 'Native check')
      if (run) { id = String(run.databaseId); url = run.url } else if (Date.now() - from > APPEARS) return say(`NOTHING WAS CHECKED. GitHub started no check${r.error ? `: ${r.error}` : ', or nothing in spike/native is different.'}`), 3
      else pause(2000)
    }
    say(`On GitHub: ${url}`)
    const code = call(cwd, 'run', 'watch', id, '--interval', '5', '--exit-status').code ? 1 : 0
    const got = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-check-'))
    try {
      call(cwd, 'run', 'download', id, '-n', 'pictures', '-D', got)
      let there
      try { there = JSON.parse(fs.readFileSync(path.join(got, 'check.json'), 'utf8')) } catch {}
      const ran = there?.ms ?? 0, all = Date.now() - from
      // So that times.mjs tells the wait for a machine from the checking.
      note(cwd, 'build', from, from + all, { waited: all - ran, command: 'check on GitHub' })
      if (there) say(there.text)
      else say(call(cwd, 'run', 'view', id, '--log-failed').text.split('\n').slice(-60).map(l => l.split('\t').slice(2).join(' ').replace(/^\S+Z /, '')).join('\n'))
      say(`${code ? 'FAILED' : 'Fine'} there: ${Math.round(all / 1000)} s in all, ${Math.round((all - ran) / 1000)} of them waiting and setting up.`)
      if (to && there) keepPictures(got, path.join(to, there.platform), say)
      return code
    } finally { fs.rmSync(got, { recursive: true, force: true }) }
  } finally { try { git('push', '-q', 'origin', '--delete', branch) } catch {} }
}

/** The new pictures in place of the old ones, naming those that changed. Each kind of machine draws letters its own way. */
export function keepPictures (got, to, say) {
  const read = f => { try { return fs.readFileSync(f) } catch { return null } }
  for (const d of fs.readdirSync(got, { withFileTypes: true }).filter(d => d.isDirectory() && !d.name.endsWith('-last'))) {
    const dir = path.join(to, d.name)
    fs.mkdirSync(dir, { recursive: true })
    const names = fs.readdirSync(path.join(got, d.name)).filter(f => f.endsWith('.png'))
    const changed = names.filter(n => { const was = read(path.join(dir, n)); return !was?.equals(read(path.join(got, d.name, n))) })
    for (const n of changed) fs.copyFileSync(path.join(got, d.name, n), path.join(dir, n))
    say(`  pictures: ${names.length} drawn, ${changed.length} look different from last time${changed.map(n => `\n           ${path.join(dir, n)}`).join('')}`)
  }
}
