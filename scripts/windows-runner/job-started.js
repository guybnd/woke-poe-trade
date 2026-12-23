// The guard. GitHub's runner calls it before a job's first step
// (ACTIONS_RUNNER_HOOK_JOB_STARTED). It is scripts/devbox-runner/job-started.sh
// for Windows: the same answers, for the same reasons. It lets a job run only
// when all hold:
//   - the event is a pull request, a push or a run started by hand,
//   - it happened in guybnd/woke-poe-trade and guybnd did it,
//   - a pull request's branch is in that repo, not in a fork.
// Anything else, or anything it can't read, is refused.
//
// It decides on the event the runner has just written, in the runner's own
// folder. The GITHUB_* variables can only refuse a job, never allow one.
//
// A refusal kills the runner's worker, which started this script. Failing isn't
// enough: the runner would still run every step marked `if: always()`.
//
// JavaScript, because the runner starts it with its own Node. A .ps1 would run
// the user's PowerShell profile first, which an earlier job could have written.
const fs = require('fs')
const os = require('os')
const path = require('path')

const OWNER = 'guybnd'
const REPO = 'guybnd/woke-poe-trade'
const root = path.dirname(__dirname) // <runner>\guard\job-started.js
const worker = process.ppid

function say (line) { try { fs.writeSync(1, line + '\n') } catch {} }
function sleep (ms) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms) }

function refusal () {
  const e = JSON.parse(fs.readFileSync(path.join(root, '_work/_temp/_github_workflow/event.json'), 'utf8').replace(/^\uFEFF/, ''))
  if (e === null || typeof e !== 'object' || Array.isArray(e)) return 'unreadable event'
  if (e.repository?.full_name !== REPO) return `repo is ${e.repository?.full_name}`
  if (e.sender?.login !== OWNER) return `started by ${e.sender?.login}`
  const has = (k) => Object.hasOwn(e, k)
  if (has('pull_request')) {
    const pr = e.pull_request
    if (pr?.head?.repo?.full_name !== REPO) return `pull request from ${pr?.head?.repo?.full_name}`
    if (pr.base?.repo?.full_name !== REPO) return `pull request into ${pr.base?.repo?.full_name}`
    if (pr.user?.login !== OWNER) return `pull request by ${pr.user?.login}`
  } else if (!(has('pusher') && has('ref') && has('after')) && !(has('workflow') && has('ref') && !has('workflow_run'))) {
    return 'event is not a pull request, push or manual run'
  }
  const env = process.env
  if (env.GITHUB_REPOSITORY !== REPO) return `repo is ${env.GITHUB_REPOSITORY}`
  if (env.GITHUB_ACTOR !== OWNER) return `actor is ${env.GITHUB_ACTOR}`
  if (env.GITHUB_TRIGGERING_ACTOR !== OWNER) return `started again by ${env.GITHUB_TRIGGERING_ACTOR}`
  if (!['pull_request', 'push', 'workflow_dispatch'].includes(env.GITHUB_EVENT_NAME)) return `event is ${env.GITHUB_EVENT_NAME}`
  return null
}

let why
try { why = refusal() } catch (e) { why = e?.code === 'ENOENT' ? 'no event file' : 'unreadable event' }

if (why === null) {
  say(`Guard: ${OWNER}'s own job, allowed.`)
  // Someone is using the laptop: everything the job starts inherits a priority
  // below normal, and the job waits (10 minutes at most) until 3 GB are free.
  try { os.setPriority(worker, os.constants.priority.PRIORITY_BELOW_NORMAL) } catch (e) { say(`Priority not lowered: ${e.message}`) }
  for (let i = 0; i < 40 && !process.env.WOKE_GUARD_TEST; i++) {
    const free = Math.round(os.freemem() / 1048576)
    if (free >= 3072) break
    say(`The laptop has ${free} MB free, waiting for 3072.`)
    sleep(15000)
  }
  process.exit(0)
}

try { why = String(why).replace(/[^A-Za-z0-9 ._/-]/g, '').slice(0, 200) } catch { why = 'unreadable event' }
say(`Guard: refused, ${why}.`)
// Before the kill: Windows may end this script together with the worker.
try { fs.appendFileSync(path.join(root, '_diag/guard.log'), `${new Date().toISOString()} refused run ${String(process.env.GITHUB_RUN_ID).replace(/\D/g, '')}: ${why}\r\n`) } catch {}
sleep(1000) // lets the line above reach the job's log
// Never goes on while the worker lives, so no step can start.
for (;;) {
  try { process.kill(worker, 'SIGKILL') } catch (e) { if (e.code === 'ESRCH') break }
  sleep(100)
}
process.exit(1)
