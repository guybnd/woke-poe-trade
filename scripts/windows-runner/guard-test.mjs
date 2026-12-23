// Checks the guard on made-up events, each through a stand-in for the runner's
// worker: a process that starts the guard the way the runner does (its Node, the
// script's path) and then, whatever the guard answered, runs a "next step", as a
// real worker would with `if: always()`. A refused job must never reach that step.
// Works in a throwaway folder and needs no admin.
//   node guard-test.mjs [guard.js]
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const guard = process.argv[2] ?? path.join(path.dirname(fileURLToPath(import.meta.url)), 'job-started.js')
const base = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-guard-test-'))
const WORKER = `
const { spawnSync } = require('child_process'), fs = require('fs'), root = process.argv[1]
const r = spawnSync(process.execPath, [root + '/guard/job-started.js'], { stdio: ['ignore', fs.openSync(root + '/out', 'w'), 'inherit'] })
fs.writeFileSync(root + '/next-step', String(r.status) + ' ' + require('os').getPriority())`

const own = { repository: { full_name: 'guybnd/woke-poe-trade' }, sender: { login: 'guybnd' } }
const repo = () => ({ repo: { full_name: 'guybnd/woke-poe-trade' } })
const pr = () => ({ ...structuredClone(own), pull_request: { user: { login: 'guybnd' }, head: repo(), base: repo() } })
const push = () => ({ ...structuredClone(own), pusher: { name: 'guybnd' }, ref: 'refs/heads/master', after: 'abc' })
const hand = () => ({ ...structuredClone(own), workflow: '.github/workflows/test.yml', ref: 'refs/heads/x', inputs: null })
const change = (e, f) => { f(e); return e }
const g = 'guybnd'
const bot = 'github-actions[bot]'

// want, name, event name, actor, started again by, event (text: written as it is)
const cases = [
  ['yes', "Guy's pull request", 'pull_request', g, g, pr()],
  ['yes', "Guy's push", 'push', g, g, push()],
  ['yes', "Guy's run by hand", 'workflow_dispatch', g, g, hand()],
  ['no', "a fork's pull request", 'pull_request', 'eve', 'eve', change(pr(), e => { e.sender.login = 'eve'; e.pull_request.user.login = 'eve'; e.pull_request.head.repo.full_name = 'eve/woke-poe-trade' })],
  ['no', "a fork's pull request that Guy reopened", 'pull_request', g, g, change(pr(), e => { e.pull_request.user.login = 'eve'; e.pull_request.head.repo.full_name = 'eve/woke-poe-trade' })],
  ['no', "Guy's name in the variables, a fork in the event", 'push', g, g, change(pr(), e => { e.pull_request.head.repo.full_name = 'eve/woke-poe-trade' })],
  ['no', 'a deleted fork', 'pull_request', g, g, change(pr(), e => { e.pull_request.head.repo = null })],
  ['no', 'an empty pull request', 'pull_request', g, g, { ...own, pull_request: null }],
  ['no', "someone else's pull request in this repo", 'pull_request', g, g, change(pr(), e => { e.pull_request.user.login = 'eve' })],
  ['no', "a bot's run by hand", 'workflow_dispatch', bot, bot, change(hand(), e => { e.sender.login = bot })],
  ['no', "a bot's event with Guy's name in the variables", 'workflow_dispatch', g, g, change(hand(), e => { e.sender.login = bot })],
  ['no', 'started again by someone else', 'push', g, 'eve', push()],
  ['no', 'another repo', 'push', g, g, change(push(), e => { e.repository.full_name = 'guybnd/HomeUp' })],
  ['no', 'a list with the right name in it', 'push', g, g, change(push(), e => { e.sender.login = ['guybnd'] })],
  ['no', 'pull_request_target', 'pull_request_target', g, g, pr()],
  ['no', 'a schedule', 'schedule', g, g, { ...own, schedule: '* * * * *' }],
  ['no', 'a comment', 'issue_comment', g, g, { ...own, comment: {}, issue: {} }],
  ['no', 'a finished workflow', 'workflow_run', g, g, { ...own, workflow: {}, workflow_run: {}, ref: 'x' }],
  ['no', 'a similar name', 'push', 'guybnd2', 'guybnd2', change(push(), e => { e.sender.login = 'guybnd2' })],
  ['no', 'other capitals', 'push', 'GuyBnd', 'GuyBnd', change(push(), e => { e.sender.login = 'GuyBnd' })],
  ['no', 'a broken event', 'push', g, g, '{'],
  ['no', 'an empty event', 'push', g, g, ''],
  ['no', 'a list for an event', 'push', g, g, '[]'],
  ['no', 'null for an event', 'push', g, g, 'null'],
  ['no', 'no event', 'push', g, g, null],
  ['no', "a refusal that can't be logged", 'push', 'eve', 'eve', push(), (root) => fs.mkdirSync(path.join(root, '_diag/guard.log'))]
]

async function run ([want, name, event, actor, again, body, before], n) {
  const root = path.join(base, String(n))
  for (const d of ['guard', '_diag', '_work/_temp/_github_workflow']) fs.mkdirSync(path.join(root, d), { recursive: true })
  fs.copyFileSync(guard, path.join(root, 'guard/job-started.js'))
  if (body !== null) fs.writeFileSync(path.join(root, '_work/_temp/_github_workflow/event.json'), typeof body === 'string' ? body : JSON.stringify(body))
  before?.(root)
  const worker = spawn(process.execPath, ['-e', WORKER, root], {
    stdio: ['ignore', 'ignore', 'inherit'],
    env: { ...process.env, WOKE_GUARD_TEST: '1', GITHUB_REPOSITORY: 'guybnd/woke-poe-trade', GITHUB_EVENT_NAME: event, GITHUB_ACTOR: actor, GITHUB_TRIGGERING_ACTOR: again, GITHUB_RUN_ID: '1' }
  })
  await new Promise(resolve => worker.on('exit', resolve))
  const read = (f) => { try { return fs.readFileSync(path.join(root, f), 'utf8').trim() } catch { return '' } }
  const next = read('next-step')
  const ok = want === 'yes'
    ? next === `0 ${os.constants.priority.PRIORITY_BELOW_NORMAL}` && read('out').endsWith('allowed.')
    : next === '' && read('out').startsWith('Guard: refused') && (!!before || read('_diag/guard.log').includes('refused run 1'))
  console.log(`${ok ? 'ok   ' : 'WRONG'} ${name}: ${read('out')}${ok ? '' : ` (next step: ${next || 'not reached'})`}`)
  return ok
}

let wrong = 0
try {
  // Nine at a time.
  for (let i = 0; i < cases.length; i += 9) {
    wrong += (await Promise.all(cases.slice(i, i + 9).map((c, j) => run(c, i + j)))).filter(ok => !ok).length
  }
} finally {
  fs.rmSync(base, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
}
console.log(`${wrong} wrong`)
process.exit(wrong ? 1 : 0)
