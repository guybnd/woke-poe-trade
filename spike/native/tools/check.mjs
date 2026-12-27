#!/usr/bin/env node
// The check of a feature while you work on it, made to take under a minute, building and pictures included:
//   node tools/check.mjs            the tests of the modules you changed, and their pictures in both games
//   node tools/check.mjs p1-map     only the pictures with that in their name
//   node tools/check.mjs --base <commit>   what changed since that commit, instead of all this branch changed
//   node tools/check.mjs --github [p1-map]  your last commit, on the devbox or GitHub's machine: when the game is open
//   --joined: also what join.mjs has to know, the tests and compile check of all that uses your module
// One build, not optimised, the same files as for the preview and join.mjs: a module's tests and its pictures are one
// program. Tests and pictures run at the same time. It names the
// pictures that look different from the last time you ran it: look at those. What uses your module is compiled and
// tested once, when you join (tools/join.mjs); what passed here isn't tested again there. A module has pictures when it
// has a pictures.txt.
import { execFileSync, spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import readline from 'node:readline'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { affected, changedFiles, modules } from './affected.mjs'
import { remember, sum } from './passed.mjs'
import { note } from './times.mjs'
import { asked, onGithub } from './github.mjs'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const LIMIT = 60
const s = ms => (ms / 1000).toFixed(1).padStart(5) + ' s'

/** A program's end and what it wrote. `each` hears every line of it. */
function run (file, args, { each, ...how } = {}) {
  const from = Date.now()
  return new Promise(resolve => {
    const p = spawn(file, args, { cwd: native, windowsHide: true, ...how, stdio: ['ignore', 'pipe', 'pipe'] }), out = []
    for (const stream of [p.stdout, p.stderr]) readline.createInterface({ input: stream }).on('line', l => { if (!each?.(l)) out.push(l) })
    p.on('error', e => resolve({ code: 1, out: [String(e)], ms: Date.now() - from }))
    p.on('close', code => resolve({ code: code ?? 1, out, ms: Date.now() - from }))
  })
}

/** What cargo said it built, a test program each. Cargo's own lines (waiting for a turn, errors) go to the screen. */
export function programs (lines) {
  const found = new Map()
  for (const l of lines) {
    if (!l.startsWith('{')) continue
    const m = JSON.parse(l)
    if (m.reason === 'compiler-artifact' && m.profile.test && m.executable) found.set(m.executable, { file: m.executable, dir: path.dirname(m.manifest_path), name: m.target.name, lib: m.target.kind.includes('lib') })
  }
  return [...found.values()]
}

/** Only the errors of what the compiler said: a block each, up to its empty line. */
export const errors = lines => lines.join('\n').split(/\n(?=(?:error|warning)[:[])/).filter(b => /^error[:[]/.test(b)).map(b => b.split('\n\n')[0].trimEnd())

/** The pictures that aren't what they were, and the new ones. */
export function changedPictures (names, before, after) {
  const read = (dir, n) => { try { return fs.readFileSync(path.join(dir, n + '.png')) } catch { return null } }
  return names.filter(n => { const a = read(before, n), b = read(after, n); return b && !(a && a.equals(b)) })
}

/** Where item art is kept: one folder for all worktrees where there is one for such things. */
function kept () {
  if (process.env.WOKE_NATIVE_KEPT) return process.env.WOKE_NATIVE_KEPT
  const shared = path.resolve(native, execFileSync('git', ['rev-parse', '--git-common-dir'], { cwd: native, encoding: 'utf8' }).trim(), '../../cache')
  return path.join(fs.existsSync(shared) ? shared : path.join(native, 'out'), 'kept')
}

async function pictures (program, only) {
  const now = path.join(native, 'out/check', path.basename(program.dir)), last = now + '-last'
  fs.rmSync(last, { recursive: true, force: true })
  if (fs.existsSync(now)) fs.renameSync(now, last)
  fs.mkdirSync(now, { recursive: true })
  if (!fs.existsSync(path.join(native, 'out/assets/fonts'))) await run(process.execPath, ['tools/assets/pack.mjs'])
  const r = await run(program.file, ['--ignored', '--exact', 'pictures::draw', '--nocapture', '--test-threads=1'], { cwd: program.dir, env: { ...process.env, WOKE_NATIVE_KEPT: kept(), WOKE_PICTURES: [now, ...only].join('|') } })
  const names = fs.readdirSync(now).filter(f => f.endsWith('.png')).map(f => f.slice(0, -4))
  // Those not drawn this time keep the picture they had, to compare with the next time.
  if (fs.existsSync(last)) for (const f of fs.readdirSync(last)) if (!fs.existsSync(path.join(now, f))) fs.copyFileSync(path.join(last, f), path.join(now, f))
  return { ...r, names, now, last, changed: changedPictures(names, last, now) }
}

async function main (argv) {
  if (argv.includes('--github')) {
    const from = Date.now(), code = onGithub(native, { args: argv.filter(a => a !== '--github'), to: path.join(native, 'out/github') })
    if (code !== 3) note(native, 'check', from)
    return code
  }
  // Sent there by onGithub: the commit says what to do, and what is printed goes back in a file.
  if (!process.env.GITHUB_ACTIONS) return check(argv)
  const from = Date.now(), text = [], log = console.log
  console.log = (...a) => { text.push(a.join(' ')); log(...a) }
  const code = await check([...argv, ...asked(execFileSync('git', ['log', '-1', '--format=%B'], { cwd: native, encoding: 'utf8' }))])
  fs.mkdirSync(path.join(native, 'out/check'), { recursive: true })
  fs.writeFileSync(path.join(native, 'out/check/check.json'), JSON.stringify({ code, ms: Date.now() - from, platform: process.platform, text: text.join('\n').split('\n').filter(l => !/^ {11}\S/.test(l)).join('\n') }))
  return code
}

async function check (argv) {
  const from = Date.now(), at = argv.indexOf('--base'), base = at < 0 ? [] : argv.splice(at, 2)
  const only = argv.filter(a => !a.startsWith('--')), all = modules(), a = affected(changedFiles(base).files, all)
  const which = a.changed.length ? a.changed : a.tests
  if (!which.length) { console.log('No module changed: nothing to check.'); return 0 }
  const was = sum(native), lines = [], said = [], build = await run('cargo', ['test', '--profile', 'quick', '--tests', '--no-run', '--message-format=json-render-diagnostics', ...which.flatMap(m => ['-p', all[m].package])], { env: { ...process.env, WOKE_TURN_PATIENCE: '2', WOKE_TURN_NO_WAIT: '1' }, each: l => { (l.startsWith('{') ? lines : said).push(l); return true } })
  if ([3, 4].includes(build.code)) { console.log(`NOTHING WAS CHECKED. ${said.filter(l => /Path of Exile|for the PC/.test(l)).at(-1) ?? 'The PC is busy.'}\nOn another machine: commit, then node tools/check.mjs --github`); return build.code }
  if (build.out.some(l => l.includes('ENOENT'))) { console.log('cargo was not found: source env.sh first.'); return 1 }
  if (build.code) { console.log(errors(said).join('\n\n') || said.slice(-20).join('\n')); console.log(`\nThe build FAILED after ${s(build.ms).trim()}.`); return 1 }
  const found = programs(lines), draws = found.filter(p => p.lib && fs.existsSync(path.join(p.dir, 'pictures.txt')))
  const [tested, drawn] = await Promise.all([
    Promise.all(found.map(async p => ({ ...p, ...await run(p.file, ['-q'], { cwd: p.dir }) }))),
    Promise.all(draws.map(p => pictures(p, only)))
  ])
  const bad = tested.filter(t => t.code), count = tested.reduce((n, t) => n + Number(t.out.join('\n').match(/(\d+) passed/)?.[1] ?? 0), 0)
  for (const t of bad) console.log(`\n${t.name} FAILED\n${t.out.join('\n')}`)
  const took = Date.now() - from, longest = x => Math.max(0, ...x.map(t => t.ms))
  note(native, 'check', from)
  // join.mjs doesn't run these again as long as nothing they need is changed.
  if (!bad.length) remember(native, was, which)
  console.log(`\n${bad.length || drawn.some(d => d.code) ? 'FAILED' : 'Fine'} in ${s(took).trim()}${took > LIMIT * 1000 ? `: more than ${LIMIT} s, say so to Guy with these times` : ''}`)
  console.log(`  build    ${s(build.ms)}  ${which.join(', ')}`)
  console.log(`  tests    ${s(longest(tested))}  ${count} passed${bad.length ? `, FAILED: ${bad.map(t => t.name).join(', ')}` : ''}`)
  for (const d of drawn) {
    console.log(`  pictures ${s(d.ms)}  ${d.names.length} drawn, ${d.changed.length} look different from last time`)
    for (const n of d.changed) console.log(`           ${path.join(d.now, n + '.png')}`)
    if (d.code) console.log(d.out.join('\n'))
  }
  if (bad.length || drawn.some(d => d.code)) return 1
  if (!argv.includes('--joined')) return 0
  const joined = await run(process.execPath, ['tools/affected.mjs', '--run', '--profile', 'quick', ...base])
  console.log(`  joined   ${s(joined.ms)}  ${joined.code ? 'FAILED: what uses it' : 'what uses it compiles, and its tests pass'}`)
  if (joined.code) console.log(errors(joined.out).join('\n\n') || joined.out.slice(-40).join('\n'))
  return joined.code ? 1 : 0
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) process.exitCode = await main(process.argv.slice(2))
