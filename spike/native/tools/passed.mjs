// Which exact files have passed their picked tests in this worktree: by git's own sum of all of them, kept in its folder.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'

const git = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
const list = cwd => path.resolve(cwd, git(cwd, 'rev-parse', '--git-path', 'woke-passed'))
/** null with anything uncommitted: then the sum doesn't say what was tested. */
const sum = cwd => git(cwd, 'status', '--porcelain') ? null : git(cwd, 'rev-parse', 'HEAD^{tree}')

export function passed (cwd) { const s = sum(cwd); try { return s !== null && fs.readFileSync(list(cwd), 'utf8').split('\n').includes(s) } catch { return false } }
export function remember (cwd, was = sum(cwd)) { if (was && was === sum(cwd)) fs.appendFileSync(list(cwd), was + '\n') }
export { sum }
