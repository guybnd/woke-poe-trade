// A made-up PC for the tests of the runner and of the parts: a folder with fake programs in it.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { after } from 'node:test'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const roots = []
after(() => { for (const r of roots) fs.rmSync(r, { recursive: true, force: true }) })
export function pc () {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-test-')); roots.push(root)
  fs.mkdirSync(path.join(root, 'bin/examples'), { recursive: true })
  for (const f of ['guard', 'acts', 'press']) fs.symlinkSync(path.join(here, f), path.join(root, 'bin/examples', f))
  fs.symlinkSync(path.join(here, 'woke-app'), path.join(root, 'bin/woke-app'))
  fs.mkdirSync(path.join(root, 'real/roaming/woke-poe-trade/apt-data'), { recursive: true })
  fs.writeFileSync(path.join(root, 'real/roaming/woke-poe-trade/apt-data/config.json'), '{}')
  fs.mkdirSync(path.join(root, 'real/documents/Path of Exile'), { recursive: true })
  return root
}
export function begin (root, args, env = {}, more = {}) {
  const p = spawn(process.execPath, [path.join(here, 'play.mjs'), ...args], { env: { ...process.env, FAKE_PC: JSON.stringify({ root, ...more }), FAKE_STARTS: path.join(root, 'starts.txt'), FAKE_TOUCH: path.join(root, 'real/documents/Path of Exile/new.filter'), ...env } })
  p.said = ''
  for (const s of [p.stdout, p.stderr]) s.on('data', d => { p.said += d })
  p.done = new Promise(resolve => p.on('close', code => resolve({ code, said: p.said })))
  return p
}
export const play = (...a) => begin(...a).done
export const results = root => { const d = fs.readdirSync(path.join(root, 'out')).filter(d => /^\d/.test(d)).sort().at(-1), dir = path.join(root, 'out', d); return { dir, ...JSON.parse(fs.readFileSync(path.join(dir, 'results.json'), 'utf8')) } }
export const of = (r, id, game) => r.results.find(x => x.id === id && x.game === game)
/**
 * Plays one part with a made-up app that `file` (its full path) makes: see drive.mjs. `how` is handed to it, to have
 * it go wrong. The answer is the part's result: `{ result, why, checks }`.
 */
export async function playPart (id, game, file, how = '') {
  const root = pc(), { said } = await play(root, ['--only', id, '--game', String(game)], { FAKE_DRIVE: file, FAKE_HOW: how })
  return { ...of(results(root), id, game), said }
}
