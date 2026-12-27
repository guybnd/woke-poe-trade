// Puts a finished feature on the release branch, in one go:
//
//   node tools/join.mjs             the newest release branch goes into this one, the picked tests run on the
//                                   joined code (affected.mjs), then it is pushed
//   node tools/join.mjs --try       all of it but the push
//
// - Conflicts: nothing changes, it names the files. Merge origin/native-release-prep by hand and start it again.
// - Code that affected.mjs --run has passed already isn't tested twice.
// - Somebody else was quicker: it takes theirs in and tests again, three times at most.
// - All module tests run on GitHub after it. While a release is being built there, the push has [skip ci], or it would
//   end that build; the next join after it tests both.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { passed, remember } from './passed.mjs'

const TARGET = 'native-release-prep', REPO = 'guybnd/woke-poe-trade'
const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

const releasing = () => JSON.parse(execFileSync('gh', ['run', 'list', '-R', REPO, '--workflow', 'native-release.yml', '--branch', TARGET, '--limit', '5', '--json', 'status'], { encoding: 'utf8' })).some(r => r.status !== 'completed')
const check = () => spawnSync('node', ['tools/turn.mjs', 'node', 'tools/affected.mjs', '--run', '--base', `origin/${TARGET}`], { cwd: native, stdio: 'inherit' }).status === 0

/** `ask`: what GitHub and cargo answer, for the test. */
export function join (cwd, { dry = false, busy = releasing, test = check, say = console.log } = {}) {
  const git = (...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim()
  const ok = (...a) => { try { git(...a); return true } catch { return false } }
  const branch = git('rev-parse', '--abbrev-ref', 'HEAD')
  if (branch === 'HEAD' || branch === 'master' || branch.startsWith('native-release')) return say(`STOPPED: ${branch} isn't a feature's branch`), 2
  if (git('status', '--porcelain')) return say('STOPPED: commit your changes first'), 2
  const own = git('log', '-1', '--no-merges', '--format=%s').replace(/ *\[skip ci\]/g, '')
  for (let round = 1; round <= 3; round++) {
    git('fetch', '-q', 'origin', TARGET)
    const theirs = git('rev-parse', `origin/${TARGET}`)
    if (ok('merge-base', '--is-ancestor', 'HEAD', theirs)) return say('It is in the release branch already.'), 0
    const quiet = busy() ? ' [skip ci]' : ''
    if (!ok('merge-base', '--is-ancestor', theirs, 'HEAD') && !ok('merge', '-q', '--no-edit', '-m', `Join ${TARGET} into ${branch}${quiet}`, theirs)) {
      const files = git('diff', '--name-only', '--diff-filter=U'); ok('merge', '--abort')
      return say(`STOPPED: conflicts in\n  ${files.replaceAll('\n', '\n  ')}\nNothing was changed. Merge origin/${TARGET} by hand, then start this again.`), 1
    }
    if (passed(cwd)) say('These very files passed their tests already.')
    else if (test()) remember(cwd)
    else return say('STOPPED: the tests failed on the joined code. Nothing was pushed.'), 1
    // One commit on the release branch per feature, and its message decides whether GitHub starts.
    const commit = git('commit-tree', 'HEAD^{tree}', '-p', theirs, '-p', 'HEAD', '-m', `${own}${quiet}`, '-m', `Joined from ${branch}.`)
    if (dry) return say(`Would push ${commit.slice(0, 9)} to ${TARGET}: ${own}${quiet}`), 0
    if (ok('push', '-q', 'origin', `${commit}:refs/heads/${TARGET}`)) {
      say(`Joined: ${commit.slice(0, 9)} is in ${TARGET}. ${quiet ? 'A release is being built, so all tests run after the next join.' : 'All tests run on GitHub now.'}`)
      // It landed, so its own branch on GitHub isn't needed any more.
      git('fetch', '-q', 'origin')
      if (ok('merge-base', '--is-ancestor', `origin/${branch}`, commit)) ok('push', '-q', 'origin', '--delete', branch)
      return 0
    }
    say(`Somebody else joined in between (${round} of 3).`)
  }
  return say('STOPPED: the release branch moved three times. Start this again.'), 1
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) process.exitCode = join(native, { dry: process.argv.includes('--try') })
