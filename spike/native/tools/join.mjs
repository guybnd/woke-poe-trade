// Puts a finished feature on the release branch, in one go:
//
//   node tools/join.mjs             the newest release branch goes into this one, the picked tests run on the
//                                   joined code (affected.mjs), then it is pushed
//   node tools/join.mjs --try       all of it but the push
//   node tools/join.mjs --behind    lets every feature in line go first: for clean-up. What tests nothing, as most
//                                   tools, waits for nobody
//
// - Conflicts: nothing changes, it names the files. Merge origin/native-release-prep by hand and start it again.
// - Code that affected.mjs --run has passed already isn't tested twice.
// - One after the other, by who came first (place.mjs): the others test their own code meanwhile, and wait before the push.
// - Somebody else was quicker all the same: it takes theirs in and tests what theirs reaches.
// - The push starts nothing on GitHub, as no workflow listens to this branch: all tests run there once per release, and
//   nobody waits for them. So its commits carry no [skip ci]: with that, the release's pull request would get no checks.
// - It ends with where the feature's time went (times.mjs). When its first line says TELL GUY, do that at once.
// - The game is open, another build has had the PC for two minutes, or this worktree has nothing compiled: the tests run on Guy's devbox instead
//   (devbox.mjs), or on GitHub (github.mjs) where that can't be reached or a module has tests that only
//   Windows can run, and it waits for them.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { passed, remember, sum } from './passed.mjs'
import { keep, lines, note, now } from './times.mjs'
import { compiled, devbox } from './devbox.mjs'
import { takePlace } from './place.mjs'
import { madeFrom } from './dock-data.mjs'
import { runnerTests, runScriptTests } from './script-tests.mjs'
import { affected, changedFiles, modules } from './affected.mjs'

const TARGET = 'native-release-prep', ROUNDS = 6
const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

/** What turn.mjs ends with when it didn't build: the game is open, or its patience was over. */
const BUSY = [3, 4]
const here = () => spawnSync('node', ['tools/turn.mjs', '--short', '--patience', '2', '--no-wait', 'node', 'tools/affected.mjs', '--run', '--profile', 'quick', '--base', `origin/${TARGET}`], { cwd: native, stdio: 'inherit' }).status
const check = theirs => { const box = devbox(native), { files } = changedFiles(['--base', theirs]), code = (box && (!box.host || !compiled(native))) || madeFrom(files) || runnerTests(files).length ? 3 : here(); if (!BUSY.includes(code)) return code; return spawnSync(process.execPath, ['tools/check.mjs', '--both', '--joined', '--onto', theirs], { cwd: native, stdio: 'inherit' }).status ?? 1 }

const reaches = files => { const a = affected(files, modules()); return a.everything || a.tests.length + a.check.length > 0 || madeFrom(files) || runnerTests(files).length > 0 || files.some(f => f.endsWith('Cargo.lock')) }

/** The place in line of a change of these files. */
export function placeOf (files, behind, all = modules()) {
  const a = affected(files, all), tests = a.everything ? ['*'] : a.tests
  return { behind, tests, reaches: a.everything ? ['*'] : [...a.tests, ...a.check] }
}

/** `test`: 0 when the tests passed, for the test of this. `scripts`: the same for the script tests, by the files that changed.
    `line`: takes the place in line, or null without one. */
export function join (cwd, how = {}) {
  let place
  try { return joined(cwd, { ...how, line: (...a) => { place = how.line?.(...a); return place } }) } finally { place?.done() }
}
function joined (cwd, { dry = false, test = check, scripts = () => 0, reaches, line, say = console.log }) {
  const began = Date.now()
  const git = (...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim()
  const ok = (...a) => { try { git(...a); return true } catch { return false } }
  const branch = git('rev-parse', '--abbrev-ref', 'HEAD')
  if (branch === 'HEAD' || branch === 'master' || branch.startsWith('native-release')) return say(`STOPPED: ${branch} isn't a feature's branch`), 2
  if (git('status', '--porcelain')) return say('STOPPED: commit your changes first'), 2
  let place
  for (let round = 1; round <= ROUNDS; round++) {
    git('fetch', '-q', 'origin', TARGET)
    const theirs = git('rev-parse', `origin/${TARGET}`)
    if (ok('merge-base', '--is-ancestor', 'HEAD', theirs)) return say('It is in the release branch already.'), 0
    // Of its own commits only: the release branch's are in here too once it was merged.
    const own = (git('log', '-1', '--no-merges', '--format=%s', `${theirs}..HEAD`) || git('log', '-1', '--format=%s')).replace(/ *\[skip ci\]/g, '')
    // A feature's branch that is pushed starts a check at GitHub: not for this.
    if (!ok('merge-base', '--is-ancestor', theirs, 'HEAD') && !ok('merge', '-q', '--no-edit', '-m', `Join ${TARGET} into ${branch} [skip ci]`, theirs)) {
      const files = git('diff', '--name-only', '--diff-filter=U'); ok('merge', '--abort')
      return say(`STOPPED: conflicts in\n  ${files.replaceAll('\n', '\n  ')}\nNothing was changed. Merge origin/${TARGET} by hand, then start this again.`), 1
    }
    const was = sum(cwd), files = git('diff', '--name-only', theirs, 'HEAD').split('\n').filter(Boolean)
    if (!dry) place ??= line(branch, files) ?? { turn: () => false }
    if (scripts(files)) return say('STOPPED: a script test failed on the joined code (see above). Nothing was pushed.'), 1
    if (reaches && !reaches(files)) say('Nothing here that a test could notice.')
    else if (passed(cwd, was, reaches)) say('What the tests need passed them already.')
    else {
      const code = test(theirs)
      if (BUSY.includes(code)) return say('STOPPED: nothing was tested, as every machine is busy (see above). Nothing was pushed.'), code
      if (code) return say('STOPPED: the tests failed on the joined code. Nothing was pushed.'), 1
      remember(cwd, was, undefined, theirs)
    }
    // One commit on the release branch per feature.
    const commit = git('commit-tree', 'HEAD^{tree}', '-p', theirs, '-p', 'HEAD', '-m', own, '-m', `Joined from ${branch}.`)
    if (dry) return say(`Would push ${commit.slice(0, 9)} to ${TARGET}: ${own}`), 0
    // Those ahead may have gone in meanwhile: then theirs comes in first. That is no round of its own.
    if (place.turn()) { git('fetch', '-q', 'origin', TARGET); if (git('rev-parse', `origin/${TARGET}`) !== theirs) { round--; continue } }
    if (ok('push', '-q', 'origin', `${commit}:refs/heads/${TARGET}`)) {
      note(cwd, 'join', began)
      const times = now(cwd)
      say([`Joined: ${commit.slice(0, 9)} is in ${TARGET}.`, ...lines(times)].join('\n'))
      keep(cwd, own, times)
      note(cwd, 'joined')
      // It landed, so its own branch on GitHub isn't needed any more.
      git('fetch', '-q', 'origin')
      if (ok('merge-base', '--is-ancestor', `origin/${branch}`, commit)) ok('push', '-q', 'origin', '--delete', branch)
      return 0
    }
    say(`Somebody else joined in between (${round} of ${ROUNDS}). Only what theirs reaches is tested again.`)
  }
  return say(`STOPPED: the release branch moved ${ROUNDS} times. Start this again.`), 1
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) process.exitCode = join(native, { dry: process.argv.includes('--try'), line: (branch, files) => takePlace(native, { branch, ...placeOf(files, process.argv.includes('--behind')) }), scripts: runScriptTests, reaches })
