// The page's looks: written by today's real page code in today's real Electron,
// read by crates/setup, and put back into a fresh browser for the page to use.
// storage.mjs <looks> <work folder> [--keep]: keep writes the tests' folders anew.
import { execFileSync, spawn } from 'child_process'
import crypto from 'crypto'
import fs from 'fs'
import path from 'path'
import readline from 'readline'
import { createRequire } from 'module'
import { isDeepStrictEqual } from 'util'

const [looks, work] = process.argv.slice(2).map(p => path.resolve(p))
const at = (p) => new URL(p, import.meta.url).pathname
const root = at('../../../../')
const { build } = createRequire(root + 'renderer/package.json')('esbuild')
const electron = createRequire(root + 'main/package.json')('electron')
fs.rmSync(work, { recursive: true, force: true })
fs.mkdirSync(work, { recursive: true })
const page = path.join(work, 'page.js')
await build({
  entryPoints: [at('storage-page.ts')], bundle: true, format: 'iife', outfile: page, logLevel: 'error', charset: 'ascii',
  alias: { '@': root + 'renderer/src', '@ipc': root + 'ipc' }, define: { 'import.meta.env': '{}' }, nodePaths: [root + 'renderer/node_modules'],
  loader: Object.fromEntries(['.vue', '.css', '.svg', '.png', '.woff', '.woff2'].map(e => [e, 'empty']))
})

const HOME = 'http://localhost:8585/index.html'
class Browser {
  constructor (data) {
    this.proc = spawn(electron, ['--no-sandbox', '--ozone-platform=headless', '--disable-gpu', at('storage-app.cjs'), page, data], { stdio: ['pipe', 'pipe', process.env.LOUD ? 'inherit' : 'ignore'] })
    this.waiting = []
    readline.createInterface({ input: this.proc.stdout }).on('line', (l) => { if (l[0] === '>') this.waiting.shift()(JSON.parse(l.slice(1))) })
    this.proc.once('exit', (code) => { if (code || this.waiting.length) { console.log(`Electron stopped: ${code}`); process.exit(1) } })
  }

  do (m) { return new Promise(resolve => { this.waiting.push(resolve); this.proc.stdin.write(JSON.stringify(m) + '\n') }) }
  async end () { this.proc.stdin.end(); await new Promise(resolve => this.proc.once('exit', resolve)) }
}

let bad = 0
let checks = 0
function same (what, a, b) {
  checks++
  if (isDeepStrictEqual(a, b)) return
  bad++
  console.log(`DIFFERENT ${what}\n  ${JSON.stringify(a)?.slice(0, 1500)}\n  ${JSON.stringify(b)?.slice(0, 1500)}`)
}
const hash = (dir) => fs.readdirSync(dir).sort().map(f => [f, fs.statSync(path.join(dir, f)).mtimeMs, crypto.createHash('sha1').update(fs.readFileSync(path.join(dir, f))).digest('hex')])
const native = (from) => JSON.parse(execFileSync(looks, [from, path.join(work, 'copy')], { maxBuffer: 1 << 28 }).toString())
// Everything the page has stored but what is left behind on purpose.
const LEFT = ['woke.panel-heights', 'woke.lastLeaguePrices', 'session-token', 'woke.atlasTree', 'woke.broughtOver']
const ours = (all) => Object.fromEntries(Object.entries(all).filter(([k]) => !LEFT.includes(k)))

async function round (name, game, rounds) {
  const data = path.join(work, name)
  const files = path.join(data, 'Local Storage/leveldb')
  let b = new Browser(data)
  // Another site a tool showed, and this app's page under another port.
  for (const other of ['https://www.pathofexile.com/', 'http://localhost:9999/', 'http://localhost:8586/']) {
    await b.do({ open: other })
    await b.do({ run: "localStorage.setItem('woke.uiSize','MADE-UP-SECRET');localStorage.setItem('login','MADE-UP-SECRET')" })
  }
  await b.do({ open: HOME })
  if (rounds) await b.do({ run: `look.churn(${rounds})` })
  await b.do({ run: `look.set('${game}')` })
  const all = await b.do({ run: 'look.dump()' })
  // As the page finds them at its next start.
  await b.do({ open: HOME })
  const seen = await b.do({ run: `look.see('${game}')` })
  await b.do({ flush: true })
  const running = native(data)
  same(`${name}: while the app runs`, running.values, ours(all))
  same(`${name}: no problem while it runs`, running.problem, null)
  await b.end()

  const before = hash(files)
  const got = native(data)
  same(`${name}: after it closed`, got.values, ours(all))
  same(`${name}: no problem`, [got.problem, got.copyLeft], [null, false])
  same(`${name}: the files are as they were`, hash(files), before)
  console.log(`  ${name}: ${Object.keys(got.values).length} kept, files ${fs.readdirSync(files).filter(f => /ldb|log$/.test(f)).join(' ')}`)

  // Opened and closed once more, as LevelDB tidies up then.
  b = new Browser(data)
  await b.do({ open: HOME })
  await b.end()
  same(`${name}: after another start`, native(data).values, ours(all))
  if (process.argv.includes('--keep')) {
    const to = at(`../../crates/setup/tests/storage/${name}`)
    fs.rmSync(to, { recursive: true, force: true })
    fs.mkdirSync(to, { recursive: true })
    for (const f of fs.readdirSync(files)) if (/^(CURRENT|MANIFEST-\d+|\d+\.(ldb|log))$/.test(f)) fs.copyFileSync(path.join(files, f), path.join(to, f))
    fs.writeFileSync(path.join(to, 'expected.json'), JSON.stringify(ours(all), null, 1) + '\n')
  }

  // In a browser that never saw the page: the same looks before it first draws.
  b = new Browser(path.join(work, name + '-new'))
  await b.do({ first: got.script, open: HOME })
  same(`${name}: the page with them`, await b.do({ run: `look.see('${game}')` }), seen)
  await b.do({ run: 'look.change()' })
  const changed = await b.do({ run: `look.see('${game}')` })
  await b.do({ open: HOME })
  same(`${name}: a later change stays`, await b.do({ run: `look.see('${game}')` }), changed)
  same(`${name}: it was a change`, [changed.colors, changed.uiSize], [null, 100])
  await b.end()
}

// Reading again and again while the page writes and LevelDB packs its files.
async function busy () {
  const data = path.join(work, 'busy')
  const b = new Browser(data)
  await b.do({ open: HOME })
  await b.do({ run: "look.set('poe1')" })
  await b.do({ flush: true })
  const all = ours(await b.do({ run: 'look.dump()' }))
  const writing = b.do({ run: 'look.churn(400)' })
  let over = false
  void writing.then(() => { over = true })
  let reads = 0
  const steady = (v) => Object.fromEntries(Object.entries(v).filter(([k]) => k !== 'woke.uiSize' && !k.startsWith('woke.fold.passing-')))
  while (!over) {
    const got = await new Promise((resolve, reject) => {
      const p = spawn(looks, [data, path.join(work, 'copy')], { stdio: ['ignore', 'pipe', 'inherit'] })
      let text = ''
      p.stdout.on('data', d => { text += d }).on('end', () => { try { resolve(JSON.parse(text)) } catch (e) { reject(e) } })
    })
    reads++
    same('busy: read while it writes', [got.problem, steady(got.values)], [null, steady(all)])
  }
  await b.end()
  console.log(`  busy: ${reads} reads`)
}

await round('poe1', 'poe1', 0)
await round('poe2', 'poe2', 0)
await round('poe1-packed', 'poe1', 150)
await round('poe2-packed', 'poe2', 150)
await busy()
console.log(`${checks} checks, ${bad} different`)
process.exit(bad ? 1 : 0)
