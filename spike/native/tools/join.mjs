// Puts a finished feature on master, in one go:
//
//   node tools/join.mjs             the newest master goes into this one, the picked tests run on the
//                                   joined code (affected.mjs), then it is pushed
//   node tools/join.mjs --try       all of it but the push
//   node tools/join.mjs --into native-release-2.0.3    into a release that is being made, and nowhere else. Never push there by
//                                   hand: a help line too long stopped 2.0.3 that way. Its branch starts from that
//                                   release's, with your own commits picked onto it (git cherry-pick)
//   node tools/join.mjs --behind    lets every feature in line go first: for clean-up. What tests nothing, as most
//                                   tools, waits for nobody
//
// - Conflicts: nothing changes, it names the files. Merge origin/master by hand and start it again.
// - Code that affected.mjs --run has passed already isn't tested twice.
// - One after the other, by who came first (place.mjs): the others test their own code meanwhile, and wait before the push.
// - Somebody else was quicker all the same: it takes theirs in and tests what theirs reaches.
// - The push starts no test of the native app on GitHub: all of those run there once per release. Shared pages and data
//   (renderer/) get their own tests there after it, and the website is built again. Nobody waits for either.
// - Game data is the exception (data-version.json): installed apps take it from master within hours, released or not. So it
//   isn't pushed from here but goes by pull request, where its tests run first.
// - It ends with where the feature's time went (times.mjs). When its first line says TELL GUY, do that at once.
// - Its last line names each test that failed and passed when run again alone (shaky.mjs). A test that hangs is stopped after
//   10 minutes without a word, and named: that is a failed one.
// - Then the devbox compiles the programs for Windows by itself (ahead.mjs), so the next feature doesn't wait for them.
// - The game is open, another build has had the PC for two minutes, or this worktree has nothing compiled: the tests run on Guy's devbox instead
//   (devbox.mjs), or on GitHub (github.mjs) where that can't be reached or a module has tests that only
//   Windows can run, and it waits for them.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { passed, remember, sum } from './passed.mjs'
import { keep, lines, note, now } from './times.mjs'
import { compiled, devbox } from './devbox.mjs'
import { takePlace } from './place.mjs'
import { looks } from './ready.mjs'
import { startAhead } from './ahead.mjs'
import { runnerTests, runScriptTests } from './script-tests.mjs'
import { affected, changedFiles, modules } from './affected.mjs'

/** Installed apps look here for newer game data. */
const LIVE = 'renderer/public/data/data-version.json'
const TARGET = 'master', ROUNDS = 6
const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

/** What turn.mjs ends with when it didn't build: the game is open, or its patience was over. */
const BUSY = [3, 4]
const here = theirs => spawnSync('node', ['tools/turn.mjs', '--short', '--patience', '2', '--no-wait', 'node', 'tools/check.mjs', '--joined', '--base', theirs], { cwd: native, stdio: 'inherit' }).status
const check = theirs => { const box = devbox(native), { files } = changedFiles(['--base', theirs]), code = (box && (!box.host || !compiled(native))) || looks(files).length || runnerTests(files).length ? 3 : here(theirs); if (!BUSY.includes(code)) return code; return spawnSync(process.execPath, ['tools/check.mjs', '--both', '--joined', '--onto', theirs], { cwd: native, stdio: 'inherit' }).status ?? 1 }

const reaches = files => { const a = affected(files, modules()); return a.everything || a.tests.length + a.check.length > 0 || looks(files).length > 0 || runnerTests(files).length > 0 || files.some(f => f.endsWith('Cargo.lock')) }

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
function joined (cwd, { into = TARGET, dry = false, test = check, scripts = () => 0, reaches, line, shaky = () => [], after = () => {}, say = console.log }) {
  const began = Date.now()
  const git = (...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim()
  const ok = (...a) => { try { git(...a); return true } catch { return false } }
  // By name on both sides: a clone made for one branch only would keep the others as they were, or not have them.
  const bring = (...names) => git('fetch', '-q', 'origin', ...names.map(n => `+refs/heads/${n}:refs/remotes/origin/${n}`))
  const branch = git('rev-parse', '--abbrev-ref', 'HEAD')
  if (branch === 'HEAD' || branch === 'master' || branch.startsWith('native-release')) return say(`STOPPED: ${branch} isn't a feature's branch`), 2
  if (git('status', '--porcelain')) return say('STOPPED: commit your changes first'), 2
  if (!/^(master|native-release-\d+\.\d+\.\d+)$/.test(into) || !git('ls-remote', '--heads', 'origin', into)) return say(`STOPPED: ${into || "that"} is neither master nor a release's branch`), 2
  // All that waits for the next release would come along.
  if (into !== TARGET) {
    bring(TARGET, into)
    const own = (...not) => Number(git('rev-list', '--count', '--no-merges', 'HEAD', '--not', `origin/${into}`, ...not)), more = own() - own(`origin/${TARGET}`)
    if (more) return say(`STOPPED: ${more} commits in here are in ${TARGET} and not in ${into}. Start a branch from origin/${into}, pick your own commits onto it (git cherry-pick), and join that.`), 2
  }
  const weak = () => { const l = shaky(); return l.length ? [`SHAKY: ${l.join(', ')}. Failed, and passed when run again alone. Repair it if it's yours, else tell who wrote it; node tools/shaky.mjs has the list.`] : [] }
  let place
  for (let round = 1; round <= ROUNDS; round++) {
    bring(into)
    const theirs = git('rev-parse', `origin/${into}`)
    if (ok('merge-base', '--is-ancestor', 'HEAD', theirs)) return say(`It is in ${into} already.`), 0
    // Of its own commits only: the others' are in here too once it was merged.
    const own = (git('log', '-1', '--no-merges', '--format=%s', `${theirs}..HEAD`) || git('log', '-1', '--format=%s')).replace(/ *\[skip ci\]/g, '')
    // A feature's branch that is pushed starts a check at GitHub: not for this.
    if (!ok('merge-base', '--is-ancestor', theirs, 'HEAD') && !ok('merge', '-q', '--no-edit', '-m', `Join ${into} into ${branch} [skip ci]`, theirs)) {
      const files = git('diff', '--name-only', '--diff-filter=U'); ok('merge', '--abort')
      return say(`STOPPED: conflicts in\n  ${files.replaceAll('\n', '\n  ')}\nNothing was changed. Merge origin/${into} by hand, then start this again.`), 1
    }
    const was = sum(cwd), files = git('diff', '--name-only', theirs, 'HEAD').split('\n').filter(Boolean)
    if (into === TARGET && files.includes(LIVE)) return say('STOPPED: this changes game data, which installed apps take from master at once. Nothing was pushed. Open a pull request to master instead: its tests run first.'), 2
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
    // One commit there per feature.
    const commit = git('commit-tree', 'HEAD^{tree}', '-p', theirs, '-p', 'HEAD', '-m', own, '-m', `Joined from ${branch}.`)
    if (dry) return say([`Would push ${commit.slice(0, 9)} to ${into}: ${own}`, ...weak()].join('\n')), 0
    // Those ahead may have gone in meanwhile: then theirs comes in first. That is no round of its own.
    if (place.turn()) { bring(into); if (git('rev-parse', `origin/${into}`) !== theirs) { round--; continue } }
    if (ok('push', '-q', 'origin', `${commit}:refs/heads/${into}`)) {
      note(cwd, 'join', began)
      const times = now(cwd)
      say([`Joined: ${commit.slice(0, 9)} is in ${into}.`, ...lines(times), ...weak()].join('\n'))
      if (into === TARGET) after(commit)
      keep(cwd, own, times)
      note(cwd, 'joined')
      // It landed, so its own branch on GitHub isn't needed any more.
      if (ok('fetch', '-q', 'origin', `+refs/heads/${branch}:refs/remotes/origin/${branch}`) && ok('merge-base', '--is-ancestor', `origin/${branch}`, commit)) ok('push', '-q', 'origin', '--delete', branch)
      return 0
    }
    // Not because somebody was quicker: GitHub itself said no, and would again.
    bring(into)
    if (git('rev-parse', `origin/${into}`) === theirs) return say(`STOPPED: GitHub refused the push to ${into}. Nothing was pushed. To see why: git push origin ${commit}:refs/heads/${into}`), 1
    say(`Somebody else joined in between (${round} of ${ROUNDS}). Only what theirs reaches is tested again.`)
  }
  return say(`STOPPED: ${into} moved ${ROUNDS} times. Start this again.`), 1
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) {
  const said = process.argv.indexOf('--into'), into = said < 0 || process.argv[said + 1] === TARGET ? undefined : process.argv[said + 1] ?? ''
  const heard = process.env.WOKE_HEARD = path.join(os.tmpdir(), `woke-heard-${process.pid}`), shaky = () => { try { return [...new Set(fs.readFileSync(heard, 'utf8').split('\n').filter(Boolean))] } catch { return [] } }
  process.exitCode = join(native, { into, shaky, after: commit => startAhead(native, commit), dry: process.argv.includes('--try'), line: (branch, files) => takePlace(native, { branch, into, ...placeOf(files, process.argv.includes('--behind')) }), scripts: runScriptTests, reaches })
  fs.rmSync(heard, { force: true })
}
