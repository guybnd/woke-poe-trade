// What has passed its tests in this worktree, by git's own sum of all files, kept in the worktree's git folder:
//   <sum>                 all picked tests and the compile check (affected.mjs --run)
//   <sum> panel,ui        the tests of these modules (check.mjs)
//   <sum> screen@windows  only their part on Windows: some have tests of their own there
//   <sum> - <commit>      after the modules, or - for all: what this was built on, a state of the release branch
// The sum is of the files as they are, committed or not: the commit of these very files has the same one.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'

const git = (cwd, args, env = {}) => execFileSync('git', args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], env: { ...process.env, ...env } }).trim()
/** WOKE_PASSED: one file for several folders of one repository on one machine, as on the devbox. */
const list = cwd => process.env.WOKE_PASSED || at(cwd, 'woke-passed')
const at = (cwd, name) => path.resolve(cwd, git(cwd, ['rev-parse', '--git-path', name]))

export function sum (cwd) {
  if (!git(cwd, ['status', '--porcelain'])) return git(cwd, ['rev-parse', 'HEAD^{tree}'])
  // Beside the real list of what is staged, which stays as it is.
  const index = at(cwd, `woke-index-${process.pid}`), env = { GIT_INDEX_FILE: index }
  try {
    fs.copyFileSync(at(cwd, 'index'), index)
    git(git(cwd, ['rev-parse', '--show-toplevel']), ['add', '-A'], env)
    return git(cwd, ['write-tree'], env)
  } finally { fs.rmSync(index, { force: true }) }
}
/** The newest first. */
function all (cwd) { try { return fs.readFileSync(list(cwd), 'utf8').split('\n').filter(Boolean).reverse().map(l => { const [tree, modules, base] = l.split(' '); return { tree, modules: modules && modules !== '-' ? modules.split(',') : undefined, base } }) } catch { return [] } }

/** `reaches`: whether a change of these files can reach any module at all. Else what passed before them still counts. */
export const passed = (cwd, now = sum(cwd), reaches = () => true) => all(cwd).filter(p => !p.modules).slice(0, 5).some(({ tree }) => {
  if (tree === now) return true
  try { return !reaches(git(cwd, ['diff', '--name-only', tree, now]).split('\n').filter(Boolean)) } catch { return false }
})
/** Nothing is noted when a file was changed while the tests ran. */
export function remember (cwd, was, modules, base) { base &&= git(cwd, ['rev-parse', `${base}^{commit}`]); if (was === sum(cwd)) fs.appendFileSync(list(cwd), [was, modules?.join(',') ?? (base && '-'), base].filter(Boolean).join(' ') + '\n') }
/** Is what one branch changed in these files the same as before, on another state of the release branch? Its own lines count, not where they are or what is beside them. */
export function same (cwd, files, [base, tree], [newBase, now]) {
  const lines = (a, b) => execFileSync('git', ['patch-id', '--stable'], { cwd, encoding: 'utf8', input: execFileSync('git', ['diff', '-U0', a, b, '--', ...files.map(f => `:/${f}`)], { cwd, maxBuffer: 1 << 28 }) }).split(' ')[0]
  try { return Boolean(base) && lines(base, tree) === lines(newBase, now) } catch { return false }
}

/**
 * The modules whose tests passed and would give the same again: nothing they are built from or read is different now.
 * `reached`: the modules that a change of these files can reach, from the files as they were then, and what those were built on.
 * `every`: the names of all modules. Where all that a change picks has passed, a module it didn't pick is as it is on the
 * release branch, so it counts too, until something reaches it.
 */
export function still (cwd, reached, now = sum(cwd), every = []) {
  const ok = new Set()
  for (const { tree, modules = every, base } of all(cwd).slice(0, 20)) {
    let files
    try { files = tree === now ? [] : git(cwd, ['diff', '--name-only', tree, now]).split('\n').filter(Boolean) } catch { continue }
    const hit = files.length ? reached(files, tree, base) : []
    if (hit) for (const m of modules) if (!hit.includes(m.split('@')[0])) ok.add(m)
  }
  return ok
}
