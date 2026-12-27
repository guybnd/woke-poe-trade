// The check (check.mjs) on Guy's devbox, straight over his own network: for when Path of Exile is open on the laptop.
// The files go as they are, committed or not, and never through GitHub. check.mjs and join.mjs use it by themselves.
// Who it is stands in a file beside the worktrees and not here, as this repository is public.
// On the devbox itself that file has no host: its workspaces use the same test folder, which is compiled already.
// setsid there, so that devbox.sh can stop all it started, as it does when ssh is gone.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { keepPictures } from './github.mjs'
import { remember, sum } from './passed.mjs'
import { note } from './times.mjs'

const script = path.join(path.dirname(fileURLToPath(import.meta.url)), 'devbox.sh')
/** `{ "host": "name@address", "key": "C:/...", "work": "/home/..." }`, in the cache folder all worktrees share. */
export function devbox (cwd) {
  try {
    const main = path.resolve(cwd, execFileSync('git', ['rev-parse', '--git-common-dir'], { cwd, encoding: 'utf8' }).trim(), '../..')
    return JSON.parse(fs.readFileSync(process.env.WOKE_DEVBOX || path.join(main, 'cache/devbox.json'), 'utf8'))
  } catch { return null }
}

/** 0: passed there. 1: failed there. 3: nothing was checked, as there is no devbox or it doesn't answer. */
export function onDevbox (cwd, { args = [], to, onto, box = devbox(cwd), say = console.log } = {}) {
  if (!box) return 3
  const from = Date.now(), git = (a, env = {}) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, ...env } }).trim()
  const how = ['-i', box.key, '-o', 'IdentitiesOnly=yes', '-o', 'BatchMode=yes', '-o', 'ConnectTimeout=8'], [shell, ...via] = box.host ? ['ssh', ...how, box.host, 'bash'] : process.platform === 'linux' ? ['setsid', '--wait', 'bash'] : ['bash']
  const was = sum(cwd)
  onto ??= git(['merge-base', 'origin/native-release-prep', 'HEAD'])
  const commit = git(['commit-tree', was, '-p', onto, '-m', 'Check'])
  const name = `${path.basename(git(['rev-parse', '--show-toplevel'])).replace(/[^\w-]/g, '')}-${process.pid}`
  try { git(['push', '-q', `${box.host ? `ssh://${box.host}` : ''}${box.work}/native-checks`, `${commit}:refs/checks/${name}`], box.host ? { GIT_SSH_COMMAND: `ssh ${how.map(h => `'${h}'`).join(' ')}` } : {}) } catch (e) {
    say(`The devbox doesn't answer${/denied|refused|timed out|resolve/i.exec(String(e.stderr))?.[0] ? ` (${/denied|refused|timed out|resolve/i.exec(String(e.stderr))[0]})` : ''}: it needs Guy's own network.`)
    return 3
  }
  const got = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-check-'))
  try {
    const packed = path.join(got, 'pictures.tar'), out = fs.openSync(packed, 'w')
    const code = spawnSync(shell, [...via, '-s', box.work, name, commit, onto, ...args], { input: fs.readFileSync(script, 'utf8').replaceAll('\r\n', '\n'), stdio: ['pipe', out, 'inherit'] }).status ?? 1
    fs.closeSync(out)
    if (code === 255) return say('The devbox went away while it checked. Nothing is known.'), 3
    if (fs.statSync(packed).size) { spawnSync('tar', ['-xf', 'pictures.tar'], { cwd: got }); fs.rmSync(packed) }
    let there
    try { there = JSON.parse(fs.readFileSync(path.join(got, 'check.json'), 'utf8')) } catch {}
    const all = Date.now() - from
    note(cwd, 'build', from, from + all, { waited: Math.max(0, all - (there?.ms ?? all)), command: 'check on the devbox' })
    if (to && there) keepPictures(got, path.join(to, there.platform), say)
    say(`${code ? 'FAILED' : 'Fine'} on the devbox: ${Math.round(all / 1000)} s in all.`)
    if (!code && args.includes('--joined') && !args.includes('--linux')) remember(cwd, was)
    return code ? 1 : 0
  } finally { fs.rmSync(got, { recursive: true, force: true }) }
}
