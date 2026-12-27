#!/usr/bin/env node
// What a release looks at before it compiles anything, and stops for. Seconds each and nothing is compiled, so a check and a
// join look too, at those that a change can put wrong: 2.0.3 stopped for one long line of help.
//   node tools/ready.mjs     all of it, on this checkout: before a release is started. Needs renderer/node_modules and cargo
// Always looked at, by every join: the script tests that read the source (script-tests.mjs), ready.test.mjs among them.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { args, failed, scriptTests } from './script-tests.mjs'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const renderer = path.resolve(native, '../../renderer')
export const canRun = () => fs.existsSync(path.join(renderer, 'node_modules/vitest'))

const TOOLBAR = ['node_modules/vitest/vitest.mjs', 'run', '--config', '../spike/native/goldens/dock/dock.config.mts']
const last = (r, which, n) => { const l = r.out.filter(x => which.test(x)).slice(0, 4); return (l.length ? l : r.out.slice(-n)).join('\n') }

/** What GitHub can't read in a workflow file: then nothing of it starts at all. */
export function unread (text, parse = createRequire(path.join(renderer, 'x.js'))('yaml').parse) {
  let jobs
  try { jobs = parse(text)?.jobs ?? {} } catch (e) { return String(e.message).split('\n')[0] }
  if (!Object.keys(jobs).length) return 'it has no jobs'
  return Object.entries(jobs).flatMap(([name, job]) => [job.needs ?? []].flat().filter(n => !jobs[n]).map(n => `${name} needs ${n}, which isn't there`)).join(', ')
}

/** `when`: a change of this file can put it wrong. `look`: what is wrong, or nothing. `run` as in check.mjs. `joining`: not in a
    check while somebody works. `before`: not beside a build, the others are. */
export const LOOKS = [
  // crates/dock/data is made from the website's code: one new What's new line there and it is out of date. 8 s.
  { name: 'the toolbar\'s data',
    when: f => /^(renderer\/src|spike\/native\/goldens\/dock|spike\/native\/crates\/dock\/data)\//.test(f),
    async look (run) {
      const r = await run(process.execPath, TOOLBAR, { cwd: renderer, env: { ...process.env, WOKE_CHECK: '1' } })
      return r.code ? `The toolbar's data doesn't match the website's code it is made from.\n${last(r, /out of date|Error/, 15)}\nFrom renderer/, this makes it anew: node ${TOOLBAR.join(' ')}` : ''
    } },
  // Every crate and package has a licence, and Cargo.lock fits the modules: a release compiles with --locked. 1 s. A build beside
  // it puts Cargo.lock right in its own copy, and nobody hears that it was left out of the commit.
  { name: 'the licences and Cargo.lock', joining: true, before: true,
    when: f => /^(spike\/native\/(Cargo\.(toml|lock)|crates\/[^/]+\/Cargo\.toml|vendor\/.*Cargo\.toml|packaging\/notices\.mjs)|renderer\/package(-lock)?\.json|main\/build\/notices\.mjs)$/.test(f),
    async look (run) {
      const r = await run(process.execPath, ['packaging/notices.mjs', '--check'], { cwd: native })
      return r.code ? `The licences can't be written.\n${last(r, /error|licence|--locked/i, 15)}\nIs it Cargo.lock? "cargo metadata" puts it right: commit it too.` : ''
    } },
  // GitHub's own files for the native app. 0.1 s.
  { name: 'the workflows',
    when: f => /^\.github\/workflows\/native-[\w-]+\.yml$/.test(f),
    async look () {
      const dir = path.resolve(native, '../../.github/workflows')
      return fs.readdirSync(dir).filter(f => /^native-.*\.yml$/.test(f)).flatMap(f => { const why = unread(fs.readFileSync(path.join(dir, f), 'utf8')); return why ? `GitHub can't read .github/workflows/${f}: ${why}` : [] }).join('\n')
    } },
  // The website's pages, which the app shows. What's new lines and data can't break them. 30 s.
  { name: 'the website\'s pages', joining: true,
    when: f => /^renderer\/(src\/.*\.(ts|mts|js|vue|css|html)|index\.html|package(-lock)?\.json|(vite|tailwind)\.config\.\w+|tsconfig(\.node)?\.json)$/.test(f) && !/\/tab-bar\/news\/|\.(test|spec)\.ts$/.test(f),
    async look (run) {
      const out = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-page-'))
      try {
        const r = await run(process.execPath, ['node_modules/vite/bin/vite.js', 'build', '--logLevel', 'error', '--emptyOutDir', '--outDir', out], { cwd: renderer })
        return r.code ? `The website's pages don't build.\n${last(r, /error/i, 15)}` : ''
      } finally { fs.rmSync(out, { recursive: true, force: true, maxRetries: 5 }) }
    } }
]
/** Those that these files can put wrong. `files` as git names them. */
export const looks = (files, joining = true) => LOOKS.filter(l => (joining || !l.joining) && files.some(l.when))
/** All at once. What is wrong, or nothing. */
export async function wrong (which, run) {
  if (which.length && !canRun()) return `This has to be looked at, and renderer/node_modules isn't here: ${which.map(l => l.name).join(', ')}. node tools/check.mjs --devbox does it.`
  return (await Promise.all(which.map(l => l.look(run)))).filter(Boolean).join('\n\n')
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const from = Date.now(), run = (file, a, how) => new Promise(resolve => {
    const p = spawn(file, a, { windowsHide: true, ...how, stdio: ['ignore', 'pipe', 'pipe'] }); let out = ''
    for (const s of [p.stdout, p.stderr]) s.setEncoding('utf8').on('data', d => { out += d })
    p.on('error', e => resolve({ code: 1, out: [String(e)] })); p.on('close', code => resolve({ code: code ?? 1, out: out.split(/\r?\n/) }))
  })
  const [bad, tests] = await Promise.all([wrong(LOOKS, run), run(process.execPath, args(scriptTests([])), { cwd: native })])
  const said = [bad, tests.code ? failed(tests.out) || tests.out.slice(-30).join('\n') : ''].filter(Boolean).join('\n\n')
  console.log(`${said ? `${said}\n\nNOT READY: a release would stop for this` : `Ready: ${LOOKS.map(l => l.name).join(', ')}, and the script tests`}. ${Math.round((Date.now() - from) / 1000)} s`)
  process.exitCode = said ? 1 : 0
}
