#!/usr/bin/env node
// The check of a feature while you work on it, made to take under a minute, building and pictures included:
//   node tools/check.mjs            the tests of the modules you changed, and their pictures in both games
//   node tools/check.mjs p1-map     only the pictures with that in their name
//   node tools/check.mjs --base <commit>   what changed since that commit, instead of all this branch changed
//   node tools/check.mjs --devbox [p1-map]  on Guy's devbox, and compiled for Windows there. By itself when the game is
//                                           open or the PC is busy; needs Guy's own network (devbox.mjs)
//   node tools/check.mjs --github [p1-map]  your last commit, on GitHub: when there is no way to the devbox
//   --both: everything on the devbox, and on GitHub at the same time only the modules that need Windows (--windows=a,b).
//           Their programs are compiled on the devbox too; GitHub's machine only runs them (built.mjs)
//   --joined: also what join.mjs has to know, the tests and compile check of all that uses your module
// One build, not optimised, the same files as for the preview and join.mjs: a module's tests and its pictures are one
// program. Tests and pictures run at the same time. It names the
// pictures that look different from the last time you ran it: look at those. What uses your module is compiled and
// tested once, when you join (tools/join.mjs); what passed here isn't tested again there. A module has pictures when it
// has a pictures.txt.
import { execFileSync, spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import readline from 'node:readline'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { modules, ONLY_WINDOWS, onWindows, picked, runsHere } from './affected.mjs'
import { remember, sum } from './passed.mjs'
import { programs, unpack } from './built.mjs'
import { note } from './times.mjs'
import { alike } from './test/png.mjs'
import { asked, onGithub, stopGithub } from './github.mjs'
import { compiled, devbox, onDevbox, programsFor } from './devbox.mjs'
import { looks, wrong } from './ready.mjs'
import { SAYS, keep as keepShaky, said as shakyIn } from './shaky.mjs'
import { args as scriptArgs, failed as failedOf, runnerTests } from './script-tests.mjs'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const LIMIT = 60
/** For join.mjs, which names them at its end. */
const heardShaky = names => { if (names.length && process.env.WOKE_HEARD) fs.appendFileSync(process.env.WOKE_HEARD, names.map(n => n + '\n').join('')) }
const s = ms => (ms / 1000).toFixed(1).padStart(5) + ' s'

/** A test that says nothing for so long hangs, however busy the machine is: a test that is slow but goes on is named after a minute. */
const HANGS = 10 * 60_000
/** Ends a program and all it started. */
function stopAll (pid) {
  if (process.platform === 'win32') return void spawnSync('taskkill', ['/T', '/F', '/PID', String(pid)], { windowsHide: true, stdio: 'ignore' })
  const all = execFileSync('ps', ['-eo', 'pid=,ppid='], { encoding: 'utf8' }).trim().split('\n').map(l => l.trim().split(/\s+/).map(Number)), tree = [pid]
  for (const up of tree) tree.push(...all.filter(p => p[1] === up).map(p => p[0]))
  for (const p of tree) try { process.kill(p, 'SIGKILL') } catch {}
}
/** A program's end and what it wrote. `each` hears every line of it. `quiet`: after so long without a word it is stopped, and `hung`. */
export function run (file, args, { each, quiet, ...how } = {}) {
  const from = Date.now()
  return new Promise(resolve => {
    const p = spawn(file, args, { cwd: native, windowsHide: true, ...how, stdio: ['ignore', 'pipe', 'pipe'] }), out = []
    for (const stream of [p.stdout, p.stderr]) readline.createInterface({ input: stream }).on('line', l => { if (!each?.(l)) out.push(l) })
    p.on('error', e => resolve({ code: 1, out: [String(e)], ms: Date.now() - from }))
    let timer
    const heard = () => { clearTimeout(timer); timer = setTimeout(() => { stopAll(p.pid); for (const s of [p.stdout, p.stderr]) s.destroy(); p.unref(); resolve({ code: 1, hung: true, out, ms: Date.now() - from }) }, quiet) }
    if (quiet) { heard(); for (const stream of [p.stdout, p.stderr]) stream.on('data', heard) }
    p.on('close', code => { clearTimeout(timer); resolve({ code: code ?? 1, out, ms: Date.now() - from }) })
  })
}

/** Test programs at a time: each starts as many tests at once as there are processors. */
const AT_ONCE = Math.max(2, Math.round(os.cpus().length / 5))
/** So many at a time, in this order. */
export async function inTurn (list, n, f) {
  const left = [...list.entries()], got = []
  await Promise.all(Array.from({ length: n }, async () => { for (let x; (x = left.shift());) got[x[0]] = await f(x[1]) }))
  return got
}


/** Only the errors of what the compiler said: a block each, up to its empty line. */
export const errors = lines => lines.join('\n').split(/\n(?=(?:error|warning)[:[])/).filter(b => /^error[:[]/.test(b)).map(b => b.split('\n\n')[0].trimEnd())

/** Which tests failed, as the program ends its output: their names, each on a line. */
export const failures = out => { const at = out.lastIndexOf('failures:'); return at < 0 ? [] : out.slice(at + 1).filter(l => /^ {4}\S+$/.test(l)).map(l => l.trim()) }

/** A test program's run: what it wrote without the tests that passed, and which were still going when it hung. */
export async function testRun (file, cwd, quiet = HANGS) {
  const ended = new Set(), r = await run(file, [], { cwd, quiet, each: l => { const t = l.match(/^test (.+?)(?: - should panic)? \.\.\. (?:ok|ignored)\b/)?.[1]; if (t) ended.add(t); return !!t } })
  if (!r.hung) return r
  const going = r.out.flatMap(l => l.match(/^test (.+) has been running for over/)?.[1] ?? []).filter(t => !ended.has(t))
  return { ...r, going, out: [`IT HANGS: no word for ${Math.round(quiet / 60_000)} minutes, so it was stopped. Still going: ${going.join(', ') || 'it doesn\'t say which test'}`, ...r.out] }
}

/** The pictures that aren't what they were, and the new ones. */
export function changedPictures (names, before, after) {
  return names.filter(n => fs.existsSync(path.join(after, n + '.png')) && !alike(path.join(before, n + '.png'), path.join(after, n + '.png')))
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
  await run(process.execPath, ['tools/assets/pack.mjs', '--if-changed'])
  const r = await run(program.file, ['--ignored', '--exact', 'pictures::draw', '--nocapture', '--test-threads=1'], { cwd: program.dir, quiet: HANGS, env: { ...process.env, WOKE_NATIVE_KEPT: kept(), WOKE_PICTURES: [now, ...only].join('|') } })
  const names = fs.readdirSync(now).filter(f => f.endsWith('.png')).map(f => f.slice(0, -4))
  // Those not drawn this time keep the picture they had, to compare with the next time.
  if (fs.existsSync(last)) for (const f of fs.readdirSync(last)) if (!fs.existsSync(path.join(now, f))) fs.copyFileSync(path.join(last, f), path.join(now, f))
  return { ...r, names, now, last, changed: changedPictures(names, last, now) }
}

/** Two machines at once, each with its part. `one` runs a check there, `stop` ends the one on GitHub. `need`: the modules
    that need Windows, by name: if GitHub worked them out itself and found none, it would pass without testing anything. */
export async function both (one, stop, need, nothing, passed = () => {}) {
  if (!need.length) { const code = await one('--devbox', ...(nothing ? ['--compile'] : [])); return code === 3 ? one('--github') : code }
  // It counts for the next try, also when the other half fails.
  const windows = one('--github', `--windows=${need}`).then(code => { if (!code) passed(need); return code }), linux = await one('--devbox', '--linux')
  // No way to the devbox: GitHub does it all.
  if (linux) stop()
  const there = await windows
  return linux === 3 ? one('--github') : linux || there
}

/** On GitHub the commit says what to do. Its parent is what it is compared with, whatever the workflow thinks. */
export const there = (argv, message) => { const rest = [...argv, ...asked(message)], at = rest.indexOf('--base'); if (at >= 0 && message.startsWith('Check of ')) rest[at + 1] = 'HEAD^'; return rest }

/** The modules of which no test program failed. */
export const passing = (modules, bad) => modules.filter(m => !bad.some(t => path.basename(t.dir) === m))

/** What a merge still has to test. `need`: the modules among it that need Windows. `skip`: those that passed already, on
    whatever machine, and that nothing since could change: a second round because somebody else merged in between tests
    only what theirs reaches of ours. */
export function left (which, was, all = modules()) {
  const { files, a, done, base } = picked(which, all, was)
  const skip = a.tests.filter(m => done.has(m) || (ONLY_WINDOWS.includes(m) && done.has(`${m}@windows`)))
  return { base, need: onWindows(files, a.tests).filter(m => !done.has(m) && !done.has(`${m}@windows`)), skip, nothing: skip.length > 0 && skip.length === a.tests.length && !looks(files).length && !runnerTests(files).length }
}

async function main (argv) {
  // A clone made for another branch only hasn't got it, and everything below compares with it.
  const git = (...a) => execFileSync('git', a, { cwd: native, stdio: 'ignore' }), RELEASE = 'refs/remotes/origin/native-release-prep'
  if (!process.env.GITHUB_ACTIONS && !process.env.WOKE_CHECK_AWAY) try { git('rev-parse', '-q', '--verify', RELEASE) } catch { git('fetch', '-q', 'origin', `+refs/heads/native-release-prep:${RELEASE}`) }
  const at = argv.indexOf('--onto'), [, onto] = at < 0 ? [] : argv.splice(at, 2)
  if (argv.includes('--both')) {
    const was = sum(native), from = Date.now(), { need, skip, nothing, base } = left(['--base', onto ?? execFileSync('git', ['merge-base', 'origin/native-release-prep', 'HEAD'], { cwd: native, encoding: 'utf8' }).trim()], was)
    const rest = [...argv.filter(a => a !== '--both'), ...(skip.length ? [`--skip=${skip}`] : [])]
    if (skip.length) console.log(`Passed before, and nothing since could change it: ${skip.join(', ')}${nothing ? '. No test is left, only whether the whole compiles.' : ''}`)
    // There once the devbox's half failed: then the other, which may still have its programs compiled, needn't start.
    const ended = path.join(os.tmpdir(), `woke-stop-${process.pid}`), stop = () => { fs.writeFileSync(ended, ''); stopGithub(native, rest) }
    const one = async (...a) => (await run(process.execPath, [fileURLToPath(import.meta.url), ...a, ...rest, ...(onto ? ['--onto', onto] : [])], { env: { ...process.env, WOKE_NO_NOTES: '1', WOKE_HEARD: '', WOKE_STOP: a.includes('--github') && a.length > 1 ? ended : '' }, each: l => { heardShaky(shakyIn(l)); console.log(`${a[0] === '--github' ? 'GitHub' : 'devbox'} | ${l}`); return true } })).code
    const code = devbox(native) ? await both(one, stop, need, nothing, need => remember(native, was, need.map(m => `${m}@windows`), base)) : await one('--github')
    fs.rmSync(ended, { force: true })
    note(native, 'build', from, Date.now(), { waited: 0, command: 'check on two machines' })
    if (!code && rest.includes('--joined')) remember(native, was, undefined, base)
    return code
  }
  const away = (where, args, packet) => {
    const from = Date.now(), code = where(native, { args, onto, packet, to: path.join(native, 'out/away') })
    if (code < 3) note(native, 'check', from)
    return code
  }
  if (argv.includes('--github')) {
    // Only those that need Windows: the devbox compiles them, and GitHub's machine only runs them.
    const need = argv.find(a => a.startsWith('--windows='))?.slice(10), dir = need && fs.mkdtempSync(path.join(os.tmpdir(), 'woke-programs-'))
    const was = sum(native)
    try {
      const packet = need && programsFor(native, need, { onto, to: path.join(dir, 'windows-tests.tgz') })
      // Else the programs would be of other files than those that go along.
      if (fs.existsSync(process.env.WOKE_STOP ?? '')) { console.log('Not sent: the devbox found something meanwhile.'); return 3 }
      if (packet && sum(native) !== was) { console.log('NOTHING WAS CHECKED. The files changed while their programs were compiled.'); return 3 }
      return away(onGithub, argv.filter(a => a !== '--github'), packet)
    } finally { if (dir) fs.rmSync(dir, { recursive: true, force: true }) }
  }
  if (argv.includes('--devbox')) return away(onDevbox, argv.filter(a => a !== '--devbox'))
  if (!process.env.GITHUB_ACTIONS && !process.env.WOKE_CHECK_AWAY) {
    const box = devbox(native), based = argv.includes('--base'), cold = box?.host && !based && !compiled(native)
    if (cold) console.log('Nothing is compiled in this worktree yet: the devbox checks it, where everything is.')
    const code = box && !based && (!box.host || cold) ? 3 : await check(argv)
    if (![3, 4].includes(code) || based) return code
    const there = away(onDevbox, argv)
    if (there === 3 && cold) return check(argv)
    if (there === 3) console.log('NOTHING WAS CHECKED. Commit, then node tools/check.mjs --github does it there.')
    return there
  }
  // This is another machine: what is printed goes back in a file. On GitHub the commit says what to do.
  const from = Date.now(), text = [], log = console.log
  // Without the pictures' names: they are looked at, and compared, where they are sent to.
  console.log = (...a) => { const l = a.join(' '); if (/^ {11}(?!slowest:)\S/.test(l)) return; text.push(l.replace(/, \d+ look different from last time/, '')); log(text.at(-1)) }
  const last = () => execFileSync('git', ['log', '-1', '--format=%B'], { cwd: native, encoding: 'utf8' })
  const code = await check(process.env.WOKE_CHECK_AWAY ? argv : there(argv, last()))
  fs.mkdirSync(path.join(native, 'out/check'), { recursive: true })
  fs.writeFileSync(path.join(native, 'out/check/check.json'), JSON.stringify({ code, ms: Date.now() - from, platform: process.platform, text: text.join('\n') }))
  return code
}

async function check (argv) {
  const from = Date.now(), at = argv.indexOf('--base'), base = at < 0 ? [] : argv.splice(at, 2)
  const names = flag => argv.find(a => a.startsWith(flag))?.slice(flag.length).split(',').filter(Boolean), joined = argv.includes('--joined'), windows = names('--windows='), skip = names('--skip='), was = sum(native)
  const only = argv.filter(a => !a.startsWith('--')), all = modules(), { files, a, done, base: onto } = picked(base, all, joined ? was : null)
  // They passed on another machine, and are the same here.
  if (skip?.length) { remember(native, was, skip, onto); for (const m of skip) done.add(m) }
  // For joining all that a merge tests, in one go. Not what passed here before and nothing since could change.
  const wanted = !joined && a.changed.length ? a.changed : a.tests, here = (windows ?? wanted).filter(runsHere), which = here.filter(m => !done.has(m))
  if (!windows && here.length < wanted.length) console.log(`Not tested here: ${wanted.filter(m => !runsHere(m)).join(', ')}, whose tests need Windows. join.mjs has them run there.`)
  // What a release would stop for.
  const look = windows ? [] : looks(files, joined), first = await wrong(look.filter(l => l.before), run)
  if (first) { console.log(first); return 1 }
  const end = new AbortController(), seen = wrong(look.filter(l => !l.before), (file, args, how) => run(file, args, { ...how, signal: end.signal })).then(bad => ({ bad, ms: Date.now() - from }))
  const amiss = async () => { const { bad } = await seen; if (bad) console.log(`\n${bad}`); return bad ? 1 : 0 }
  const scripts = windows ? [] : runnerTests(files)
  if (scripts.length) {
    const r = await run(process.execPath, scriptArgs(scripts))
    console.log(`${r.code ? `${failedOf(r.out) || r.out.slice(-30).join('\n')}\nFAILED` : 'Fine'} in ${Math.round(r.ms / 1000)} s: ${scripts.join(', ')}`)
    if (r.code) { end.abort(); return 1 }
  }
  if (windows && (!here.length || here.some(m => !all[m]))) { console.log(`NOTHING WAS TESTED: --windows needs modules by name, not "${windows}".`); return 1 }
  if (!wanted.length && !windows) { console.log(`No module changed: nothing to ${look.length ? `compile. Looked at: ${look.map(l => l.name).join(', ')}` : 'check'}.`); return amiss() }
  if (which.length < here.length) console.log(`Passed already: ${here.filter(m => done.has(m)).join(', ')}`)
  // Compiled on the devbox already (built.mjs).
  const ready = windows && unpack(native)
  if (ready && which.some(m => !ready.some(p => path.basename(p.dir) === m))) { console.log(`NOTHING WAS TESTED: the packet has no program of ${which.filter(m => !ready.some(p => path.basename(p.dir) === m))}.`); return 1 }
  const lines = [], said = [], build = !which.length || ready ? { code: 0, out: [], ms: 0 } : await run('cargo', ['test', '--profile', 'quick', '--tests', '--no-run', '--message-format=json-render-diagnostics', ...which.flatMap(m => ['-p', all[m].package])], { env: { ...process.env, WOKE_TURN_PATIENCE: '2', WOKE_TURN_NO_WAIT: '1' }, each: l => { (l.startsWith('{') ? lines : said).push(l); return true } })
  if (build.code) end.abort()
  if ([3, 4].includes(build.code)) { console.log(said.filter(l => /Path of Exile|for the PC/.test(l)).at(-1) ?? 'The PC is busy.'); return build.code }
  if (build.out.some(l => l.includes('ENOENT'))) { console.log('cargo was not found: source env.sh first.'); return 1 }
  if (build.code) { console.log(errors(said).join('\n\n') || said.slice(-20).join('\n')); console.log(`\nThe build FAILED after ${s(build.ms).trim()}.`); return 1 }
  const found = ready ? ready.filter(p => which.includes(path.basename(p.dir))) : programs(lines), draws = found.filter(p => p.lib && (a.changed.length ? a.changed : a.tests).includes(path.basename(p.dir)) && fs.existsSync(path.join(p.dir, 'pictures.txt')))
  const testing = Date.now(), size = p => fs.statSync(p.file).size, drawing = Promise.all(draws.map(p => pictures(p, only)))
  const one = async p => ({ ...p, ...await testRun(p.file, p.dir) })
  const tested = await inTurn(found.sort((a, b) => size(b) - size(a)), AT_ONCE, one), drawn = await drawing, alone = []
  // Some measure time, and fail when the machine is too busy: each of a few that failed once more, with nothing beside it.
  const failed = tested.filter(t => t.code && !t.hung)
  if (failed.length < 7) for (const t of failed) { const r = await one(t); if (!r.code) { alone.push(...(failures(t.out).length ? failures(t.out) : [t.name]).map(n => `${path.basename(t.dir)}: ${n}`)); tested[tested.indexOf(t)] = r } }
  const tests = Date.now() - testing
  const bad = tested.filter(t => t.code), count = tested.reduce((n, t) => n + Number(t.out.join('\n').match(/(\d+) passed/)?.[1] ?? 0), 0)
  for (const t of bad) console.log(`\n${t.name} FAILED\n${t.out.join('\n')}`)
  // Not lost when all is well in the end: into the list, and heard by whoever joins.
  for (const n of alone) console.log(SAYS + n)
  keepShaky(native, alone, process.env.WOKE_CHECK_AWAY ? 'devbox' : 'this PC'); heardShaky(alone)
  const old = await amiss(), took = Date.now() - from
  note(native, 'check', from)
  // These aren't run again as long as nothing they need is changed, also when others failed.
  const good = passing(here, bad)
  if (which.length && good.length) remember(native, was, good, onto)
  console.log(`\n${old || bad.length || drawn.some(d => d.code) ? 'FAILED' : 'Fine'} in ${s(took).trim()}${took > LIMIT * 1000 ? `: more than ${LIMIT} s, say so to Guy with these times` : ''}`)
  console.log(`  build    ${s(build.ms)}  ${which.join(', ')}`)
  console.log(`  tests    ${s(tests)}  ${count} passed${alone.length ? `, only when run alone: ${alone.join(', ')}` : ''}${bad.length ? `, FAILED: ${bad.map(t => t.name).join(', ')}` : ''}`)
  const slow = tested.filter(t => t.ms > 15000).sort((a, b) => b.ms - a.ms).slice(0, 4)
  if (slow.length) console.log(`           slowest: ${slow.map(t => `${path.basename(t.dir)} ${t.name} ${Math.round(t.ms / 1000)} s`).join(', ')}`)
  if (look.length) console.log(`  release  ${s((await seen).ms)}  ${old ? 'FAILED, see above' : look.map(l => l.name).join(', ')}`)
  for (const d of drawn) {
    console.log(`  pictures ${s(d.ms)}  ${d.names.length} drawn, ${d.changed.length} look different from last time`)
    for (const n of d.changed) console.log(`           ${path.join(d.now, n + '.png')}`)
    if (d.code) console.log(d.out.join('\n'))
  }
  if (old || bad.length || drawn.some(d => d.code)) return 1
  // Beside it the devbox compiles all of it for Windows.
  if (!joined || windows) return 0
  // --no-check: the devbox compiles all of it for Windows meanwhile.
  const rest = await run(process.execPath, ['tools/affected.mjs', '--run', '--profile', 'quick', ...base, ...argv.filter(a => a === '--no-check')])
  console.log(`  joined   ${s(rest.ms)}  ${rest.code ? 'FAILED: what uses it' : 'what uses it compiles, and its tests pass'}`)
  if (rest.code) console.log(errors(rest.out).join('\n\n') || rest.out.slice(-40).join('\n'))
  return rest.code ? 1 : 0
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) process.exitCode = await main(process.argv.slice(2))
