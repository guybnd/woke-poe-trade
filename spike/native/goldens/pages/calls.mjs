// Asks today's code and the native code the same calls and compares every
// answer, every address asked, what was opened or copied, and the files left:
// node calls.mjs [cases]
import { spawn } from 'child_process'
import { createHash } from 'crypto'
import fs from 'fs'
import path from 'path'
import { createInterface } from 'readline'
import { createRequire } from 'module'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const repo = path.join(here, '../../../..')
const out = path.join(here, 'out/calls')
fs.rmSync(out, { recursive: true, force: true })
fs.mkdirSync(out, { recursive: true })
const esbuild = createRequire(path.join(repo, 'testing/package.json'))('esbuild')
fs.writeFileSync(path.join(out, 'os.cjs'), `const os = process.getBuiltinModule('os'); module.exports = { ...os, default: undefined, homedir: () => 'C:\\\\Users\\\\Some One', userInfo: () => ({ username: 'Some One' }), release: () => '10.0.26100' }`)
await esbuild.build({
  entryPoints: [path.join(here, 'calls-today.ts')], bundle: true, platform: 'node', format: 'cjs', target: 'node22', outfile: path.join(out, 'today.cjs'),
  nodePaths: [path.join(repo, 'main/node_modules'), path.join(repo, 'testing/node_modules')],
  plugins: [{ name: 'stubs', setup (b) {
    b.onResolve({ filter: /^electron$/ }, () => ({ path: path.join(repo, 'testing/fake-host/stubs/electron.ts') }))
    b.onResolve({ filter: /^os$/ }, a => a.importer.endsWith('crash-reports.ts') ? { path: path.join(out, 'os.cjs') } : undefined)
  } }],
  banner: { js: "Object.defineProperty(process, 'platform', { value: 'win32' });Object.defineProperty(process.versions, 'electron', { value: 'E' });" }, logLevel: 'warning'
})
function side (cmd, args) {
  const p = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'inherit'] })
  const waiting = []
  createInterface({ input: p.stdout }).on('line', l => waiting.shift()(JSON.parse(l)))
  p.on('exit', c => { if (c) { console.error(cmd, 'ended with', c); process.exit(1) } })
  return { ask: m => new Promise(resolve => { waiting.push(resolve); p.stdin.write(JSON.stringify(m) + '\n') }), end: () => p.stdin.end() }
}
const today = side(process.execPath, [path.join(out, 'today.cjs')])
const native = side(path.join(here, 'out/world/target/debug/calls'), [])

// The same every run.
let seed = 7
const rnd = () => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed / 2147483648 }
const int = (n) => Math.floor(rnd() * n)
const pick = a => a[int(a.length)]
const some = (n, f) => Array.from({ length: int(n + 1) }, f)

const bad = new Map()
let count = 0
// "(Electron E, ...)" is "(native, ...)" there on purpose.
// What follows a # in the Lab picture's address never leaves the app.
const same = s => s.replaceAll('(Electron E,', '(native,').replaceAll('%28Electron+E%2C', '%28native%2C').replace(/(poelab\.com[^"\\#]*)#[^"\\]*/g, '$1')
function check (kind, asked, a, b) {
  count++
  // Told apart by nobody: how a broken version file is worded in the log, and
  // which of the other files were already on their way when one failed.
  if (a.got?.error && b.got?.error && asked.op === 'live-data-check') {
    if (/not valid JSON|Unexpected/.test(a.got.error)) a.got.error = b.got.error
    a.asked = b.asked = []
    if (/ answered |doesn't match/.test(a.got.error) && / answered |doesn't match/.test(b.got.error)) a.got.error = b.got.error
  }
  const [x, y] = [same(JSON.stringify(sorted(a))), same(JSON.stringify(sorted(b)))]
  if (x === y) return
  const all = bad.get(kind) ?? bad.set(kind, []).get(kind)
  const at = [...x].findIndex((c, i) => c !== y[i])
  all.push({ asked: JSON.stringify(asked).slice(0, 600), today: x.slice(Math.max(0, at - 80), at + 200), native: y.slice(Math.max(0, at - 80), at + 200) })
}
const sorted = v => Array.isArray(v) ? v.map(sorted) : v && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map(k => [k, sorted(v[k])])) : v

// ---- links for reports ----
const bits = ['C:\\Users\\Some One\\Documents', 'c:/users/some one/AppData', 'D:\\Users\\Other\\x', '/home/guy/x', '/Users/me/y', 'POESESSID=0123456789abcdef0123', 'poesessid: "ABCDEF0123456789abcd"', 'Some One', 'some one', 'xSome One', 'Some One_', 'Łukasz', 'łukasz', 'Łukaszek', 'Tester#1234', 'Tester', '#Tester', 'Bug',
  'Bug in price check', '日本語のテキスト', '🙂', '```', '``` ```', '<b>', '&amp;', '%', '+', '\n', '\n\n', '\r\n', ' ', '  ', '\t', "it's", '"', '*', '-', '_', '.', '~', '!', '(x)', 'é', '\u00a0', '\u200b', 'x'.repeat(40), 'İ', 'ß', 'ſ', 'K']
const words = n => some(n, () => pick(bits)).join(pick(['', ' ', ' ', '\n']))
const names = () => pick([{}, { home: 'C:\\Users\\Some One', user: 'Some One', names: some(4, () => pick(['Tester#1234', 'Tester', 'Bug', 'Łukasz', ' x ', 'ab', '日本語', 'a.b*c', 'İx1'])) }, { home: '/home/guy/', user: 'guy' }, { home: 'C:\\', user: 'me' }, { home: 'C:/Users/Łukasz', user: 'Łukasz', names: ['ŁUKASZ'] }])
const cases = Number(process.argv[2] ?? 4000)
for (let i = 0; i < cases; i++) {
  const big = pick([1, 1, 1, 5, 40])
  const d = { kind: pick(['bug', 'idea', 'crash']), title: words(4 * big), text: words(12 * big), info: some(15, () => words(6)), log: some(30 * big, () => words(6)).join('\n') }
  if (rnd() < 0.3) Object.assign(d, { prompt: 'What went wrong?', hint: 'e.g. this' })
  if (rnd() < 0.4) Object.assign(d, { error: words(20 * big), overlayErrors: words(10 * big) })
  const m = { issue: d, names: names(), limit: pick([7500, 7500, 2000, 700]) }
  check('issue link', m, ...await Promise.all([today.ask(m), native.ask(m)]))
}

// ---- the calls ----
let folder = 0
let dirs
const put = (name, text) => { for (const d of dirs) { const f = path.join(d, name); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, text) } }
async function start (poe2) {
  dirs = ['today', 'native'].map(s => path.join(out, `${s}-${folder}`))
  folder++
  for (const d of dirs) fs.mkdirSync(d, { recursive: true })
  await Promise.all([today, native].map((s, i) => s.ask({ start: dirs[i], poe2 })))
}
const tree = d => Object.fromEntries(fs.readdirSync(d, { recursive: true, withFileTypes: true }).filter(e => e.isFile()).map(e => { const f = path.join(e.parentPath, e.name); return [path.relative(d, f), fs.readFileSync(f, 'utf8')] }).filter(([n]) => !n.endsWith('session.json')))
async function op (kind, name, args, web = {}) {
  const m = { op: name, args, web }
  const [a, b] = await Promise.all([today.ask(m), native.ask(m)])
  check(kind, m, { ...a, files: tree(dirs[0]) }, { ...b, files: tree(dirs[1]) })
  return a
}

for (const poe2 of [false, true]) {
  const game = poe2 ? 'poe2' : 'poe1'
  const of = k => `${k}, ${poe2 ? 'PoE 2' : 'PoE 1'}`
  // Reports left by earlier runs.
  await start(poe2)
  await op(of('crash reports'), 'crash-pending', null)
  for (let i = 0; i < 25; i++) {
    const id = `2026-12-${String(i + 1).padStart(2, '0')}T01-02-03-004Z-${pick(['main-error', 'overlay-gone'])}`
    put(`crash-reports/${id}.json`, i === 4 ? '{broken' : JSON.stringify({ id, at: 1797000000000 + i * 1e6, kind: id.slice(25), title: `T${i} ${words(3)}`, detail: words(20), version: '1.0.0', electron: 'E', os: 'Windows 10 x64', log: some(80, () => words(4)).join('\n'), rendererErrors: some(3, () => words(5)), session: i, seen: rnd() < 0.3, ...(rnd() < 0.5 ? { game } : {}) }, null, 2))
  }
  put('crash-reports/session.json', '{}')
  const first = await op(of('crash reports'), 'crash-pending', null)
  await op(of('crash reports'), 'crash-report', { id: first.got.data.id, context: 'Modules: a, b', names: ['Tester#1234', 'Bug'] })
  await op(of('crash reports'), 'crash-pending', null)
  for (const id of ['../x', 'nope', 'a b', '2026-12-05T01-02-03-004Z-main-error']) await op(of('crash reports'), 'crash-report', { id })
  await op(of('crash reports'), 'crash-dismiss', null)
  await op(of('crash reports'), 'crash-pending', null)
  await op(of('crash reports'), 'crash-folder', null)
  // The player's own report, with the log.
  for (let i = 0; i < 40; i++) {
    await op(of('own report'), pick(['renderer-error', 'ui-trace']), { text: words(10) + 'y'.repeat(pick([0, 0, 400, 2500])) })
    if (i % 4 === 0) await op(of('own report'), 'issue-report', { kind: pick(['bug', 'idea', 'other']), title: words(4), text: words(20), includeInfo: rnd() < 0.7, info: [...some(4, () => words(3)), 5], includeLog: false, names: ['Tester#1234'], open: rnd() < 0.5 })
  }

  // Game data.
  const RAW = 'https://raw.githubusercontent.com/guybnd/woke-poe-trade/master/renderer/public/data'
  const src = fs.readFileSync(path.join(repo, 'main/src/woke/live-data.ts'), 'utf8')
  const listOf = n => [...new RegExp(`${n} = \\[([\\s\\S]*?)\\]`).exec(src)[1].matchAll(/'([^']+)'/g)].map(m => m[1])
  const shared = listOf('SHARED_FILES'); const own = listOf('POE2_FILES')
  const real = JSON.parse(fs.readFileSync(path.join(repo, 'renderer/public/data/data-version.json'), 'utf8'))
  const hash = t => createHash('sha256').update(t.replace(/\r\n/g, '\n')).digest('hex')
  const items = poe2 ? 'poe2/en' : 'en'
  for (let i = 0; i < 60; i++) {
    if (i % 6 === 0) await start(poe2)
    const files = {}
    const text = n => files[n] ??= `${n} ${int(3)}${pick(['\n', '\r\n'])}`
    const v = { ...real, format: pick([1, 1, 1, 1, 1, 2]), version: real.version + pick([1, 1, 2, 0]), files: {}, shared: {}, formats: pick([undefined, { poe2: 1 }, { poe2: 1 }, { poe2: 2 }]) }
    for (const lang of Object.keys(real.files)) { v.files[lang] = {}; for (const n of ['items', 'stats']) v.files[lang][n] = hash(text(`${lang}/${n}.ndjson`)) }
    const extra = poe2 ? own : shared
    const map = {}
    for (const n of extra) if (rnd() < 0.8) map[n] = hash(text(n))
    v.shared = map
    const web = {}
    if (rnd() < 0.95) web[`${RAW}/data-version.json`] = { status: pick([200, 200, 200, 200, 200, 500]), body: pick([JSON.stringify(v), JSON.stringify(v), JSON.stringify(v), JSON.stringify(v), '<html>']) }
    for (const [n, t] of Object.entries(files)) web[`${RAW}/${n}`] = { status: rnd() < 0.003 ? 404 : 200, body: rnd() < 0.003 ? 'wrong' : t }
    const bundledShared = Object.fromEntries(extra.filter(() => rnd() < 0.5).map(n => [n, map[n] ?? 'x']))
    const bundled = real.version + pick([0, 0, 0, 0, 1])
    await op(of('game data'), 'live-data-check', { bundled, bundledShared: pick([bundledShared, bundledShared, undefined, 'x']), bundledFiles: pick([undefined, v.files[items], {}]), game }, web)
    await op(of('game data'), 'live-data-cached', { bundled: real.version + pick([0, 0, 1, 3]), game: pick([game, undefined]) })
  }

  // Updates and the Lab picture.
  await start(poe2)
  const L = 'https://api.github.com/repos/guybnd/woke-poe-trade/releases/latest'
  for (const status of [200, 201, 304, 403, 404, 429, 500]) for (const tag of ['v1.330.48', '1.330.47', ' v1.330.46', 'v1.331', 'vv2.0.0', 'v01.2.3', 'v2.0.0-beta', '', 7, 'v99999999999999999999.0.0', '1.330.47 ', 'V2.0.0']) {
    for (const html_url of [undefined, 'https://github.com/guybnd/woke-poe-trade/releases/tag/x', 'https://evil.example/']) await op(of('update check'), 'update-check', null, { [L]: { status: status === 304 ? 500 : status, body: JSON.stringify({ tag_name: tag, html_url }) } })
  }
  for (const body of ['', 'x', 'null', '[]', '5']) await op(of('update check'), 'update-check', null, { [L]: { status: 200, body } })
  await op(of('update check'), 'update-check', null)
  const urls = ['https://www.poelab.com/abc', 'https://www.poelab.com/abc/', 'https://poelab.com', 'https://POELAB.com/a/b?x=1#y', 'https://www.poelab.com/a b/ü', 'http://www.poelab.com/', 'https://evil.example/', 'https://poelab.com.evil.example/', 'https://evilpoelab.com', 'nonsense', '']
  const srcs = ['https://www.poelab.com/labfiles/a.jpg?a=1&amp;b=2', '/labfiles/a b.jpg', 'labfiles/x.jpg', './labfiles/x.jpg', '../labfiles/x.jpg', '../../../labfiles/x.jpg', '//cdn.x/labfiles/x.jpg', 'http://x/labfiles/x.jpg', 'javascript:labfiles', '?labfiles', '#labfiles', 'https://X.com/LabFiles', '/labfiles/ü.jpg', ' /labfiles/x.jpg ', 'logo.png', 'https://a/./b/../labfiles/x.jpg', '\\labfiles\\x.jpg', 'https:labfiles/x.jpg', "/labfiles/x'.jpg"]
  for (const u of urls) for (const s of srcs) {
    const tag = pick([`<img src="${s}">`, `<IMG class=x id="notesImg" SRC="${s}">`, `<img src="logo.png"><img id='notesImg'><img\nsrc='${s}'>`, `<img data-src="no/labfiles" src = "${s}" />`])
    let key; try { const x = new URL(u); x.hash = ''; key = x.href } catch { key = u }
    const web = { [key]: { status: pick([200, 200, 200, 503]), body: tag } }
    web[u.split('#')[0]] = web[key]
    if (/^https:\/\/poelab.com$/.test(u)) web['https://poelab.com/'] = web[key]
    await op(of('Lab picture'), 'lab-layout-image', { url: u }, web)
  }
}
today.end(); native.end()
let wrong = 0
for (const [kind, all] of bad) { wrong += all.length; console.log(`\n${kind}: ${all.length} differ`); for (const b of all.slice(0, 3)) console.log('  asked ', b.asked, '\n  today ', b.today, '\n  native', b.native) }
console.log(`\n${count} compared, ${wrong} differ`)
process.exitCode = wrong ? 1 : 0
