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
import { unpack } from './parcel.mjs'
import { note } from './times.mjs'
import { sum } from './passed.mjs'

const script = path.join(path.dirname(fileURLToPath(import.meta.url)), 'devbox.sh')
/** `{ "host": "name@address", "key": "C:/...", "work": "/home/..." }`, in the cache folder all worktrees share. */
export function devbox (cwd) {
  try {
    const main = path.resolve(cwd, execFileSync('git', ['rev-parse', '--git-common-dir'], { cwd, encoding: 'utf8' }).trim(), '../..')
    return JSON.parse(fs.readFileSync(process.env.WOKE_DEVBOX || path.join(main, 'cache/devbox.json'), 'utf8'))
  } catch { return null }
}

/** Were the modules compiled in this worktree before? Where not, all would be compiled from nothing, for minutes, and the devbox
    has it compiled: then it goes there, though this PC is free. */
export function compiled (native) {
  const ui = path.join(native, 'target/quick/build/woke-ui'), list = d => { try { return fs.readdirSync(d) } catch { return [] } }
  return list(ui).some(d => list(path.join(ui, d, 'out')).some(f => f.endsWith('.rlib')))
}

/** What ssh needs to get there without asking anybody. */
export const reach = box => ['-i', box.key, '-o', 'IdentitiesOnly=yes', '-o', 'BatchMode=yes', '-o', 'ConnectTimeout=8']

/** What git said, on one line, without who and where the devbox is: this may end up in public. */
const plain = (text, box) => [box.host, box.host?.split('@').pop(), box.work, box.key].filter(Boolean).reduce((t, w) => t.replaceAll(w, '...'), text).replace(/\s+/g, ' ').slice(0, 300)

/** Has devbox.sh go through these files there. What it packs is in `to`. Its code, or null when it can't be reached. */
function send (cwd, { args, to, onto, box, say }) {
  const git = (a, env = {}) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, ...env } }).trim()
  const how = reach(box), [shell, ...via] = box.host ? ['ssh', ...how, box.host, 'WOKE_FAR=1 bash'] : process.platform === 'linux' ? ['setsid', '--wait', 'bash'] : ['bash']
  onto ??= git(['merge-base', 'origin/native-release-prep', 'HEAD'])
  const was = sum(cwd)
  const commit = git(['commit-tree', was, '-p', onto, '-m', 'Check'])
  const name = `${path.basename(git(['rev-parse', '--show-toplevel'])).replace(/[^\w-]/g, '')}-${process.pid}`
  const push = () => { try { git(['push', '-q', `${box.host ? `ssh://${box.host}` : ''}${box.work}/native-checks`, `${commit}:refs/checks/${name}`], box.host ? { GIT_SSH_COMMAND: `ssh ${how.map(h => `'${h}'`).join(' ')}` } : {}) } catch (e) { return String(e.stderr || e.message).trim() } }
  let wrong = push()
  const away = () => /denied|refused|timed out|resolve|unreachable|no route/i.exec(wrong)?.[0]
  // It was there and the push failed all the same, once, with two sent at the same moment: 6 minutes on GitHub instead of 1 here.
  if (wrong && !away()) { say(`Sending to the devbox failed, once more: ${plain(wrong, box)}`); wrong = push() }
  if (wrong) return say(away() ? `The devbox doesn't answer (${away()}): it needs Guy's own network.` : `Sending to the devbox failed twice: ${plain(wrong, box)}`), null
  const out = fs.openSync(to, 'w')
  try { return spawnSync(shell, [...via, '-s', box.work, name, commit, onto, ...args], { input: fs.readFileSync(script, 'utf8').replaceAll('\r\n', '\n'), stdio: ['pipe', out, 'inherit'] }).status ?? 1 } finally { fs.closeSync(out) }
}
/** The test programs of these modules for Windows, compiled there: the packet's file, or null when it has none (built.mjs). */
export function programsFor (cwd, modules, { to, onto, box = devbox(cwd), say = console.log } = {}) {
  if (!box) return null
  const from = Date.now(), code = send(cwd, { args: [`--programs=${modules}`], to, onto, box, say })
  if (code !== 0 || !fs.statSync(to).size) return say('No finished programs from the devbox: GitHub compiles them itself, which takes 5 minutes more.'), null
  say(`The programs are ready: ${Math.round((Date.now() - from) / 1000)} s, ${(fs.statSync(to).size / 2 ** 20).toFixed(1)} MB.`)
  return to
}

/** 0: passed there. 1: failed there. 3: nothing was checked, as there is no devbox or it doesn't answer. */
export function onDevbox (cwd, { args = [], to, onto, box = devbox(cwd), say = console.log } = {}) {
  if (!box) return 3
  const from = Date.now(), got = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-check-'))
  try {
    const packed = path.join(got, 'pictures.tar'), code = send(cwd, { args, to: packed, onto, box, say })
    if (code === null) return 3
    if (code === 255) return say('The devbox went away while it checked. Nothing is known.'), 3
    if (fs.statSync(packed).size) { if (box.host) { try { unpack(fs.readFileSync(packed), got) } catch { say('The pictures did not arrive whole.') } } else spawnSync('tar', ['-xf', 'pictures.tar'], { cwd: got }); fs.rmSync(packed) }
    let there
    try { there = JSON.parse(fs.readFileSync(path.join(got, 'check.json'), 'utf8')) } catch {}
    const all = Date.now() - from
    note(cwd, 'build', from, from + all, { waited: Math.max(0, all - (there?.ms ?? all)), command: 'check on the devbox' })
    if (to && there) keepPictures(got, path.join(to, there.platform), say)
    say(`${code ? 'FAILED' : 'Fine'} on the devbox: ${Math.round(all / 1000)} s in all.`)
    return code ? 1 : 0
  } finally { fs.rmSync(got, { recursive: true, force: true }) }
}
