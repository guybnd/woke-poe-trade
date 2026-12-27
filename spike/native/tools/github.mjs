// The check (check.mjs) on another machine, for when Path of Exile is open here: the devbox, or else GitHub's
// (.github/workflows/native-check.yml says which). `check.mjs --github` uses this, and join.mjs by itself.
// The last commit's files go up as one commit on the release branch, on a branch of their own that is gone at the end.
// GitHub is public: that is why only committed files go, and never by themselves while you write.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { note } from './times.mjs'
import { remember } from './passed.mjs'
import { alike } from './test/png.mjs'
import { PACKET, unfit } from './built.mjs'
import { devbox } from './devbox.mjs'
import { here } from './private.mjs'
import { keep as keepShaky, said as shakyIn } from './shaky.mjs'

export const WORKFLOW = '.github/workflows/native-check.yml'
/** Until GitHub has made a run of it: a few seconds. */
const APPEARS = 120_000
/** Until a machine has begun with it. Longer, and waiting costs more than it saves. */
const BEGINS = 10 * 60_000
/** GitHub has a queue for each kind of machine: once windows-latest took over 5 minutes, while windows-2022 took 3 seconds. A
    minute without one, and the other kind is asked for too. */
const SLOW = 60_000, OTHER = 'windows-latest', second = branch => `${branch}-2`
const ENDS = 45 * 60_000
const wait = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)

/** What check.mjs is asked to do there, from the commit's message. */
export const asked = message => message.match(/^Check: *(.*)$/m)?.[1].split(/\s+/).filter(Boolean) ?? []
export const branchFor = own => `native-now-${own.replace(/^native-/, '').replace(/[^\w.-]+/g, '-')}`

const nameFor = (cwd, args) => branchFor(execFileSync('git', ['rev-parse', '--abbrev-ref', 'HEAD'], { cwd, encoding: 'utf8' }).trim()) + (args.includes('--joined') ? '-joined' : '')

/**
 * What the run's jobs say: `none` while no machine has begun, `busy`, then `passed`, `failed`, or `broken` when it ended without
 * a check. Not the run's own end: a job that only watches may still wait for a machine then. The devbox's job also ends
 * well when GitHub's machine was quicker; its step "The check" was skipped then.
 */
export function state ({ status, jobs }) {
  const checks = jobs.filter(j => ['On the devbox', 'On GitHub'].includes(j.name) && j.conclusion !== 'skipped')
  const step = j => j.steps?.find(s => s.name === 'The check' && s.status === 'completed' && s.conclusion !== 'skipped')
  const did = checks.find(j => j.status === 'completed' && step(j))
  if (did) return did.conclusion === 'success' ? 'passed' : 'failed'
  if (status === 'completed' || checks.some(j => j.status === 'completed' && j.conclusion !== 'success')) return 'broken'
  return checks.some(j => j.status === 'in_progress') ? 'busy' : 'none'
}

/** The repository that origin is. Left to itself, gh asks the one this was forked from where that is a remote too, as on
    the devbox: every run of ours was missing there. */
export const repoOf = url => url.trim().match(/[/:]([^/:]+\/[^/]+?)(\.git)?\/?$/)?.[1]
const repo = cwd => { try { return repoOf(execFileSync('git', ['remote', 'get-url', 'origin'], { cwd, encoding: 'utf8' })) } catch { return undefined } }
const gh = (cwd, ...a) => { const GH_REPO = repo(cwd), r = spawnSync('gh', a, { cwd, encoding: 'utf8', maxBuffer: 1 << 28, env: { ...process.env, ...(GH_REPO ? { GH_REPO } : {}) } }); return { code: r.status ?? 1, text: (r.stdout ?? '').trim(), error: (r.stderr ?? String(r.error ?? '')).trim() } }

/** The last commit's files with the packet among them. */
function along (cwd, packet) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-along-')), git = (...a) => execFileSync('git', a, { cwd, encoding: 'utf8', env: { ...process.env, GIT_INDEX_FILE: path.join(dir, 'index') } }).trim()
  try { git('read-tree', 'HEAD'); git('update-index', '--add', '--cacheinfo', `100644,${git('hash-object', '-w', '--no-filters', packet)},${PACKET}`); return git('write-tree') } finally { fs.rmSync(dir, { recursive: true, force: true }) }
}

/**
 * 0: passed there. 1: failed there. 3 or 4: nothing was checked, and it has said why.
 * `args` for check.mjs there; `to`: a folder for the pictures; `call` is gh, for the test of this.
 * `packet`: a file with the finished test programs, which goes along so that nothing is compiled there (built.mjs).
 */
export function onGithub (cwd, { args = [], to, onto, packet, say = console.log, call = gh, pause = wait, slow = SLOW } = {}) {
  const from = Date.now()
  const git = (...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim()
  const top = git('rev-parse', '--show-toplevel')
  if (!fs.existsSync(path.join(top, WORKFLOW))) return say('NOTHING WAS CHECKED. This branch has no check on GitHub yet: merge origin/native-release-prep.'), 3
  if (git('status', '--porcelain')) return say('NOTHING WAS CHECKED. Commit first: only committed files go to GitHub.'), 3
  const was = git('rev-parse', 'HEAD^{tree}')
  onto ??= git('merge-base', 'origin/native-release-prep', 'HEAD')
  const why = packet ? unfit(packet, here(cwd, devbox(cwd))) : []
  if (why.length) { say(`THE FINISHED PROGRAMS STAY HERE, as the repository is public: ${why.slice(0, 5).join('; ')}${why.length > 5 ? `; and ${why.length - 5} more` : ''}. GitHub compiles them itself, 5 minutes more. Say so in your report.`); packet = undefined }
  const own = git('rev-parse', '--abbrev-ref', 'HEAD'), branch = nameFor(cwd, args)
  const tree = packet ? along(cwd, packet) : 'HEAD^{tree}', sent = []
  /** Up with it, on a branch of its own: the run GitHub makes of it, or nothing. */
  const send = machine => {
    const at = machine ? second(branch) : branch, began = Date.now()
    // No [skip ci] in it: that would start nothing.
    const commit = git('commit-tree', tree, '-p', onto, '-m', `Check of ${own}`, '-m', `Check: ${args.join(' ')}`, ...(machine ? ['-m', `Machine: ${machine}`] : []))
    git('push', '-q', '-f', 'origin', `${commit}:refs/heads/${at}`); sent.push(at)
    for (;;) {
      const r = call(cwd, 'run', 'list', '--commit', commit, '--json', 'databaseId,workflowName,url')
      const run = r.code ? null : JSON.parse(r.text || '[]').find(x => x.workflowName === 'Native check')
      if (run) { say(`On GitHub: ${run.url}`); return String(run.databaseId) }
      if (Date.now() - began > APPEARS) return say(`GitHub shows no run of ${commit.slice(0, 9)} on ${at} after ${APPEARS / 1000} s${r.error ? `: ${r.error}` : ''}.`)
      pause(2000)
    }
  }
  try {
    let id = send(), runs = [id], is = 'none'
    if (!id) return say('NOTHING WAS CHECKED.'), 3
    if (!packet) for (const l of savedBuild(cwd, call)) say(l)
    const asked = Date.now()
    while (['none', 'busy'].includes(is)) {
      for (const run of runs) {
        const r = call(cwd, 'run', 'view', run, '--json', 'status,jobs')
        if (!r.code) is = state(JSON.parse(r.text))
        if (is === 'none') continue
        // The first that began does it.
        for (const other of runs.filter(x => x !== run)) call(cwd, 'run', 'cancel', other)
        id = run; runs = [run]
        break
      }
      if (Date.now() - from > (is === 'none' ? BEGINS : ENDS)) {
        for (const run of runs) call(cwd, 'run', 'cancel', run)
        return say(`NOTHING WAS CHECKED. ${is === 'none' ? 'No machine was free' : 'It wasn\'t done'} after ${Math.round((Date.now() - from) / 60_000)} minutes. Tell Guy.`), 4
      }
      // Finished programs run on either.
      if (is === 'none' && packet && sent.length < 2 && Date.now() - asked > slow) { say(`No machine has begun yet: a ${OTHER} is asked for too, and whichever begins first does it.`); const run = send(OTHER); if (run) runs.push(run) }
      if (['none', 'busy'].includes(is)) pause(5000)
    }
    const code = is === 'passed' ? 0 : is === 'failed' ? 1 : 3
    const got = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-check-'))
    try {
      call(cwd, 'run', 'download', id, '-n', 'pictures', '-D', got)
      let there
      try { there = JSON.parse(fs.readFileSync(path.join(got, 'check.json'), 'utf8')) } catch {}
      const ran = there?.ms ?? 0, all = Date.now() - from
      // So that times.mjs tells the wait for a machine from the checking.
      note(cwd, 'build', from, from + all, { waited: all - ran, command: 'check on GitHub' })
      if (there) { say(there.text); keepShaky(cwd, shakyIn(there.text), 'GitHub') }
      else say(call(cwd, 'run', 'view', id, '--log-failed').text.split('\n').slice(-60).map(l => l.split('\t').slice(2).join(' ').replace(/^\S+Z /, '')).join('\n'))
      say(`${['Fine', 'FAILED'][code] ?? 'NOTHING WAS CHECKED: setting up failed'} there: ${Math.round(all / 1000)} s in all, ${Math.round((all - ran) / 1000)} of them waiting and setting up.`)
      if (to && there) keepPictures(got, path.join(to, there.platform), say)
      if (code < 3) call(cwd, 'run', 'cancel', id)
      // All that join.mjs would test: it needn't again.
      if (!code && args.includes('--joined') && !args.some(a => a.startsWith('--windows='))) remember(cwd, was)
      return code
    } finally { fs.rmSync(got, { recursive: true, force: true }) }
  } finally { for (const at of sent) try { git('push', '-q', 'origin', '--delete', at) } catch {} }
}

/** What is wrong with the builds GitHub keeps, if anything: without master's each check there compiles everything. */
export function savedBuild (cwd, call = gh) {
  const master = call(cwd, 'cache', 'list', '--ref', 'refs/heads/master', '--key', 'dated-draw-', '--json', 'key'), all = call(cwd, 'api', 'repos/{owner}/{repo}/actions/cache/usage'), said = []
  try { if (!master.code && !JSON.parse(master.text).length) said.push('TELL GUY: GitHub has dropped the saved build, so this takes over 20 minutes instead of about 8. To make it again: gh workflow run native-head-start.yml --ref master') } catch {}
  try { const gb = JSON.parse(all.text).active_caches_size_in_bytes / 2 ** 30; if (gb > 8) said.push(`GitHub keeps ${gb.toFixed(1)} of 10 GB of saved builds. Over 10 it drops the one that every check starts from: gh cache list, and delete your own.`) } catch {}
  return said
}

/** Ends the check that this branch has going there, on either kind of machine. The one that waits for it hears that it ended. */
export function stopGithub (cwd, args, call = gh) {
  const branch = nameFor(cwd, args)
  for (const at of [branch, second(branch)]) {
    const r = call(cwd, 'run', 'list', '--branch', at, '--json', 'databaseId,status')
    for (const run of r.code ? [] : JSON.parse(r.text || '[]')) if (run.status !== 'completed') call(cwd, 'run', 'cancel', String(run.databaseId))
  }
}

/** The new pictures in place of the old ones, naming those that changed. Each kind of machine draws letters its own way. */
export function keepPictures (got, to, say) {
  for (const d of fs.readdirSync(got, { withFileTypes: true }).filter(d => d.isDirectory() && !d.name.endsWith('-last'))) {
    const dir = path.join(to, d.name)
    fs.mkdirSync(dir, { recursive: true })
    const names = fs.readdirSync(path.join(got, d.name)).filter(f => f.endsWith('.png'))
    const changed = names.filter(n => !alike(path.join(dir, n), path.join(got, d.name, n)))
    for (const n of changed) fs.copyFileSync(path.join(got, d.name, n), path.join(dir, n))
    say(`  pictures: ${names.length} drawn, ${changed.length} look different from last time${changed.map(n => `\n           ${path.join(dir, n)}`).join('')}`)
  }
}
