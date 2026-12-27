// The test programs for Windows, compiled on the devbox: GitHub's Windows machine only runs them. It took 6 minutes to compile
// there what the devbox has in 20 seconds after a small change, as it keeps what it compiled.
//
//   devbox.sh --programs=app,pages   compiles them and packs them, with a list of what is what
//   github.mjs                       sends them along with the files to be checked, in one commit that is gone after, once
//                                    nothing is in them that says who built them or where (private.mjs)
//   check.mjs --windows=… there      finds the packet, and runs what is in it instead of compiling
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { ON_WINDOWS, modules } from './affected.mjs'
import { traces } from './private.mjs'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')

/** All with tests on Windows are compiled together, whichever are asked for: another set has other settings, and starts over. */
export const together = asked => [...new Set([...ON_WINDOWS, ...asked])]
export const PACKET = 'spike/native/windows-tests.tgz'
/** What goes along beside test programs, as tests start it. Nothing else does: it goes to a public repository, and the app is 70 MB. */
const ALONG = ['woke-reader']

/** What cargo said it built, a test program each. */
export function programs (lines) {
  const found = new Map()
  for (const l of lines) {
    if (!l.startsWith('{')) continue
    const m = JSON.parse(l)
    if (m.reason === 'compiler-artifact' && m.profile.test && m.executable) found.set(m.executable, { file: m.executable, dir: path.dirname(m.manifest_path), name: m.target.name, lib: m.target.kind.includes('lib') })
  }
  return [...found.values()]
}
/** The programs that this module's tests start. */
const starts = m => modules()[m].files.flatMap(t => [...t.matchAll(/CARGO_BIN_EXE_([\w-]+)/g)].map(x => x[1]))
/** On the devbox: the list for the packet, and the files that go in, from what cargo said. */
export function packing (lines, asked, root, started = asked.flatMap(starts)) {
  const at = f => path.posix.relative(`${root}/spike/native`, f.replaceAll('\\', '/')), of = programs(lines).filter(p => asked.includes(path.posix.basename(p.dir)))
  const unknown = started.filter(s => !ALONG.includes(s)); if (unknown.length) throw Error(`Tests start ${unknown}, which isn't among the programs that may go along (ALONG in built.mjs).`)
  const others = lines.filter(l => l.startsWith('{')).map(l => JSON.parse(l)).filter(m => m.reason === 'compiler-artifact' && !m.profile.test && m.executable && started.includes(m.target.name)).map(m => at(m.executable))
  return { list: { root, programs: of.map(p => ({ ...p, file: at(p.file), dir: at(p.dir) })) }, files: [...of.map(p => at(p.file)), ...new Set(others)] }
}
/** The names of all test programs there can be. */
const named = () => new Set([...ALONG.map(n => n.replaceAll('-', '_')), ...Object.entries(modules()).flatMap(([m, { package: p }]) => {
  const own = fs.readFileSync(path.join(native, 'crates', m, 'Cargo.toml'), 'utf8'), tests = path.join(native, 'crates', m, 'tests')
  return [p, ...[...own.matchAll(/^\s*name\s*=\s*"([\w-]+)"/gm)].map(x => x[1]), ...(fs.existsSync(tests) ? fs.readdirSync(tests).map(f => f.replace(/\.rs$/, '')) : [])].map(n => n.replaceAll('-', '_'))
})])
/** Why this packet mustn't go to the public repository, in words: something in it that isn't a test program, or that says who
    built it. Empty when it may. */
export function unfit (packet, who, names = named()) {
  let tar; try { tar = zlib.gunzipSync(fs.readFileSync(packet)) } catch { return ['it can\'t be read'] }
  const why = []
  for (let i = 0; i + 512 <= tar.length && tar[i];) {
    const text = (from, to) => tar.toString('latin1', i + from, i + to).split('\0')[0], name = [text(345, 500), text(0, 100)].filter(Boolean).join('/'), size = parseInt(text(124, 136), 8), [, program, test] = name.match(/([\w-]+?)(-[0-9a-f]{16})?\.exe$/) ?? []
    if (!'0\0'.includes(tar.toString('latin1', i + 156, i + 157)) || !(size >= 0)) return [...why, `${name || 'something'} is no plain file`]
    if (name !== 'windows-tests.json' && !(test ? names.has(program.replaceAll('-', '_')) : ALONG.includes(program))) why.push(`${name} is no test program`)
    why.push(...traces(tar.subarray(i, i + 512 + size), who).map(t => `${t} is in ${name}`))
    i += 512 + Math.ceil(size / 512) * 512
  }
  return why
}
/** On GitHub's machine: unpacks them, and puts this checkout where they were compiled too, as they look for their files there. */
export function unpack (native) {
  const packet = path.join(native, path.basename(PACKET)); if (!fs.existsSync(packet)) return null
  execFileSync('tar', ['-xzf', path.basename(packet)], { cwd: native, stdio: 'inherit' })
  const { root, programs } = JSON.parse(fs.readFileSync(path.join(native, 'windows-tests.json'), 'utf8')), top = path.resolve(native, '../..'), there = path.resolve(root)
  if (there !== top && !fs.existsSync(there)) { fs.mkdirSync(path.dirname(there), { recursive: true }); fs.symlinkSync(top, there, 'junction') }
  return programs.map(p => ({ ...p, file: path.join(native, p.file), dir: path.join(native, p.dir) }))
}

if (process.argv[2] === '--packages') { const all = modules(); console.log(together(process.argv[3].split(',')).map(m => `-p ${all[m].package}`).join(' ')) }
if (process.argv[2] === '--pack') {
  const [asked, said, root] = process.argv.slice(3), { list, files } = packing(fs.readFileSync(said, 'utf8').split('\n'), asked.split(','), root)
  const missing = asked.split(',').filter(m => !list.programs.some(p => path.posix.basename(p.dir) === m)); if (missing.length) { console.error(`No test program of ${missing}`); process.exit(1) }
  fs.writeFileSync('windows-tests.json', JSON.stringify(list)); process.stdout.write(['windows-tests.json', ...files].join('\n') + '\n')
}
