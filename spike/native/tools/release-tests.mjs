// Every test there is, for a release (native-release.yml). Compiled from nothing on Linux, where that takes a third of
// the time, and only run on Windows.
//
//   release-tests.mjs pack <what cargo said> <packet>   on Linux: the test programs, a list of them, and what they start
//   release-tests.mjs run <packet>                      on Windows: runs them one after another, as some measure time
//
// The short check does the same with a few modules (built.mjs). It keeps to gzip there, this is four times as much.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawn } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { modules } from './affected.mjs'
import { packing } from './built.mjs'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), LIST = 'windows-tests.json'

/** Modules without a test program: none may be missing without a word. */
export const missing = (list, all) => all.filter(m => !list.programs.some(p => path.posix.basename(p.dir) === m))
/** The lines where a comment's code has to be run as a test. Nothing here could: it says no_run, text or ignore. */
export function toRun (source) {
  let open = false; const at = []
  source.split(/\r?\n/).forEach((l, i) => {
    const m = /^\s*\/\/[/!]\s*```(.*)$/.exec(l); if (!m) return
    if (!open && !/\b(no_run|text|ignore|compile_fail|json|sh|toml)\b/.test(m[1])) at.push(i + 1)
    open = !open
  })
  return at
}
/** What the programs said, counted. A program that says nothing of the kind counts as failed. */
export function counted (outs) {
  const n = { passed: 0, failed: 0, ignored: 0, silent: 0 }
  for (const o of outs) {
    const m = [...o.matchAll(/^test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored/gm)]
    if (!m.length) n.silent++
    for (const [, p, f, i] of m) { n.passed += +p; n.failed += +f; n.ignored += +i }
  }
  return n
}

function pack (said, packet) {
  const all = Object.keys(modules()), { list, files } = packing(fs.readFileSync(said, 'utf8').split('\n'), all, path.resolve(native, '../..'))
  const rust = fs.readdirSync(path.join(native, 'crates'), { recursive: true }).filter(f => /^[\w-]+[\\/]src[\\/].*\.rs$/.test(f))
  const run = rust.flatMap(f => toRun(fs.readFileSync(path.join(native, 'crates', f), 'utf8')).map(n => `crates/${f.replaceAll('\\', '/')}:${n}`))
  if (run.length) throw Error(`Tests in comments that nothing would run. Make them no_run, or tests of their own: ${run.join(', ')}`)
  const without = missing(list, all); if (without.length) throw Error(`No test program of ${without.join(', ')}`)
  fs.writeFileSync(path.join(native, LIST), JSON.stringify(list))
  execFileSync('tar', ['-I', 'zstd -T0 -3', '--format=ustar', '-cf', path.resolve(packet), LIST, ...files], { cwd: native, stdio: 'inherit' })
  console.log(`${list.programs.length} test programs of ${all.length} modules, ${Math.round(fs.statSync(packet).size / 1e6)} MB`)
}
const one = p => new Promise(done => {
  const from = Date.now(), out = [], c = spawn(path.join(native, p.file), [], { cwd: path.join(native, p.dir), stdio: ['ignore', 'pipe', 'pipe'] })
  for (const s of [c.stdout, c.stderr]) s.on('data', d => out.push(d))
  c.on('error', e => done({ ...p, code: 1, ms: 0, out: String(e) }))
  c.on('close', code => done({ ...p, code, ms: Date.now() - from, out: Buffer.concat(out).toString() }))
})
async function run (packet) {
  // Git's own tar has no zstd to call: it is unpacked in two steps.
  execFileSync('zstd', ['-dqf', packet, '-o', path.join(native, 'windows-tests.tar')], { stdio: 'inherit' })
  execFileSync('tar', ['-xf', 'windows-tests.tar'], { cwd: native, stdio: 'inherit' }); fs.rmSync(path.join(native, 'windows-tests.tar'))
  const { root, programs } = JSON.parse(fs.readFileSync(path.join(native, LIST), 'utf8')), top = path.resolve(native, '../..'), there = path.resolve(root)
  // They look for their files where they were compiled: this checkout is there too.
  if (there !== top) { fs.mkdirSync(path.dirname(there), { recursive: true }); fs.symlinkSync(top, there, 'junction') }
  // What cargo makes before it runs tests, for those that write there.
  for (const d of ['target/tmp', 'target/x86_64-pc-windows-gnullvm/tmp']) fs.mkdirSync(path.join(native, d), { recursive: true })
  const did = [], from = Date.now(), name = p => `${path.posix.basename(p.dir)}, ${p.name}`
  for (const p of programs) {
    const r = await one(p); did.push(r)
    console.log(`${r.code ? 'FAILED' : 'ok    '} ${(r.ms / 1000).toFixed(1).padStart(6)} s  ${name(r)}`)
    if (r.code) console.log(r.out)
  }
  const n = counted(did.map(d => d.out)), bad = did.filter(d => d.code)
  console.log(`\n${n.passed} passed, ${n.failed} failed, ${n.ignored} left out, in ${Math.round((Date.now() - from) / 1000)} s`)
  if (n.silent) console.log(`${n.silent} programs ended without a result`)
  if (bad.length) console.log(`FAILED: ${bad.map(name).join('; ')}`)
  return bad.length || n.failed || n.silent || !n.passed ? 1 : 0
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const [what, a, b] = process.argv.slice(2)
  if (what === 'pack') pack(a, b); else if (what === 'run') process.exitCode = await run(path.resolve(a)); else { console.error('pack or run'); process.exitCode = 1 }
}
