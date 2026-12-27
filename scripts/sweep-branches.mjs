// Deletes the branches on GitHub whose work has landed, once they've been quiet for a day.
// .github/workflows/branch-sweep.yml runs it every day. See what it would do, deleting nothing:
//   node scripts/sweep-branches.mjs
//
// GitHub deletes a branch itself when its pull request merges. That misses the native app's
// branches (joined with `git merge`, no pull request), and a branch that is pushed again after
// its merge: 186 had piled up by 27 December 2026.
//
// Landed means one of:
// - every commit is in master or in a native-release branch
// - a pull request with exactly this last commit was merged
// Anything else is never deleted, only listed with its age.
//
// It can't see worktrees or commits that were never pushed. Those stay where they are: only the
// copy on GitHub goes, and pushing the branch again brings it back.
import { execFileSync } from 'node:child_process'
import { appendFileSync } from 'node:fs'

const APPLY = process.argv.includes('--apply')
const QUIET_HOURS = 24
const OLD_DAYS = 14
// Branches that workflows and scripts use by name.
const KEEP = /^(master|flux-data|upstream-data|native-spike|native-build-line|native-to-master|native-release.*)$/
// Work under way after 2.0.2 (27 December 2026). Take a name out once its work is done.
const KEEP_FOR_NOW = new Set(['native-lean-tests', 'native-lean-cuts', 'live-preview', 'screen-tests-overlay', 'screen-tests-tools', 'code-tests-big', 'code-tests-rest', 'one-github-run', 'project-rules'])

const run = (cmd, ...args) => execFileSync(cmd, args, { encoding: 'utf8', maxBuffer: 2 ** 28 }).trim()
const lines = (...args) => run('git', ...args).split(/\r?\n/).filter(Boolean)
const PR_FIELDS = 'number,headRefName,headRefOid,isCrossRepository'
const prs = (state, limit) => JSON.parse(run('gh', 'pr', 'list', '--state', state, '--limit', String(limit), '--json', PR_FIELDS)).filter(p => !p.isCrossRepository)

const branches = lines('for-each-ref', 'refs/remotes/origin', '--format=%(refname:lstrip=3)|%(objectname)|%(committerdate:unix)')
  .map(l => { const [name, sha, at] = l.split('|'); return { name, sha, hours: (Date.now() / 1000 - at) / 3600 } })
  .filter(b => b.name !== 'HEAD')
const mains = branches.map(b => b.name).filter(n => n === 'master' || n.startsWith('native-release'))
if (!mains.includes('master')) throw new Error('No origin/master here: fetch every branch first')

const landedIn = new Map()
for (const m of mains) for (const n of lines('for-each-ref', 'refs/remotes/origin', `--merged=origin/${m}`, '--format=%(refname:lstrip=3)')) if (!landedIn.has(n)) landedIn.set(n, m)
const open = new Set(prs('open', 1000).map(p => p.headRefName))
const merged = new Map(prs('merged', 5000).map(p => [`${p.headRefName} ${p.headRefOid}`, p.number]))

function landed (b) {
  if (landedIn.has(b.name)) return `every commit is in ${landedIn.get(b.name)}`
  const pr = merged.get(`${b.name} ${b.sha}`)
  if (pr) return `pull request ${pr} merged it`
}

const gone = []
const old = []
for (const b of branches) {
  if (KEEP.test(b.name) || KEEP_FOR_NOW.has(b.name) || open.has(b.name) || b.hours < QUIET_HOURS) continue
  const why = landed(b)
  if (why) gone.push({ ...b, why })
  else if (b.hours > OLD_DAYS * 24) old.push(b)
}

const failed = []
if (APPLY) {
  for (const b of gone) {
    // The lease: a branch that got a new commit since the fetch stays.
    try { run('git', 'push', '--no-verify', `--force-with-lease=refs/heads/${b.name}:${b.sha}`, 'origin', `:refs/heads/${b.name}`) } catch { failed.push(b.name) }
  }
}

const report = [
  `## ${branches.length} branches, ${gone.length - failed.length} ${APPLY ? 'deleted' : 'would be deleted'}`,
  ...gone.map(b => `- ${b.name} (${b.sha}): ${failed.includes(b.name) ? 'NOT deleted, ' : ''}${b.why}`),
  `## ${old.length} with work that never landed, quiet for over ${OLD_DAYS} days (not deleted)`,
  ...old.sort((a, b) => b.hours - a.hours).map(b => `- ${b.name}: ${Math.floor(b.hours / 24)} days`)
].join('\n')
console.log(report)
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, report + '\n')
if (failed.length) process.exitCode = 1
