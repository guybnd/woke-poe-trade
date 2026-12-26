// The whole rollout on this PC, with 100 players whose apps ask as today's does: its own updater
// (electron-updater, from main/node_modules), one place in the line each. Nothing is installed.
//   node packaging/release/try.mjs <main/node_modules> <folder of packaging/today.sh with 1.900.0, 1.900.1 and 1.900.2> <folder with today's setup and latest.yml>
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import Module, { createRequire } from 'node:module'
import { spawn, spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
const [modules, sets, todays] = process.argv.slice(2).map(p => path.resolve(p))
const here = path.dirname(fileURLToPath(import.meta.url)), who = path.join(here, '../today.json')
const at = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'woke-try-')), 'github')
const node = (...a) => spawnSync(process.execPath, a, { encoding: 'utf8' })
let bad = 0
const check = (what, ok, more = '') => { if (!ok) bad++; console.info(`${ok ? 'PASS' : 'FAIL'}  ${what}${ok ? '' : `: ${more}`}`) }

// Electron isn't here; the updater only asks it for its name and for the web.
const load = Module._load
Module._load = (id, ...rest) => id === 'electron' ? { app: { on () {}, whenReady: async () => {} }, session: {}, net: {}, Notification: class {} } : load(id, ...rest)
const require = createRequire(path.join(modules, 'x.js'))
const { NsisUpdater } = require('electron-updater'), { HttpExecutor } = require('builder-util-runtime'), http = createRequire(import.meta.url)('node:http')
class Web extends HttpExecutor { createRequest (o, cb) { return http.request({ ...o, protocol: 'http:', agent: false }, cb) } }
const uuid = (place) => { const b = Buffer.from('6ba7b8109dad11d180b400c04fd430c8', 'hex'); b.writeUInt32BE(Math.floor(place * 4294967295), 12); return b.toString('hex').replace(/(.{8})(.{4})(.{4})(.{4})(.{12})/, '$1-$2-$3-$4-$5') }
/** One player's check: the version it would download, or null. */
async function asks (i) {
  const dir = path.join(at, '../players', String(i)); fs.mkdirSync(dir, { recursive: true }); fs.writeFileSync(path.join(dir, '.updaterId'), uuid((i + 0.5) / 100))
  const u = new NsisUpdater(null, { version: '1.330.47', name: 'woke-poe-trade', isPackaged: true, appUpdateConfigPath: '', userDataPath: dir, baseCachePath: dir, whenReady: async () => {}, onQuit () {}, quit () {}, relaunch () {} })
  u.httpExecutor = new Web(); u._testOnlyOptions = { platform: 'win32' }; u.setFeedURL({ provider: 'generic', url: 'http://127.0.0.1:8799/', channel: 'latest' }); u.autoDownload = false; u.logger = null
  const r = await u.checkForUpdates()
  return r?.isUpdateAvailable ? r.updateInfo.version : null
}
const all = async () => Promise.all(Array.from({ length: 100 }, (_, i) => asks(i)))
/** They get it: those below the share and nobody else. */
const reaches = async (what, version, n) => { const got = await all(); check(`${what}: ${n} of 100 today's apps get ${n ? version : 'anything'}`, got.every((g, i) => g === (i < n ? version : null)), got.map((g, i) => g ? i : '').join(' ')) }
const roll = (...a) => node(path.join(here, 'rollout.mjs'), ...a, '--at', at)
const does = (v, ...a) => { const r = roll(...a, '--word', `publish native ${v}`); check(`rollout.mjs ${a.map(x => x.startsWith(sets) ? '<folder>' : x).join(' ')}`, r.status === 0, r.stderr + r.stdout); return r.stdout }
const refuses = (why, ...a) => { const r = roll(...a); check(`refused: ${why}`, r.status === 1 && r.stderr.includes('STOPPED'), r.stdout + r.stderr) }
const feed = () => { const f = JSON.parse(fs.readFileSync(path.join(at, 'native.json'))); return `${f.version} for ${f.share}` }

const made = node(path.join(here, 'stand-in.mjs'), 'new', at, who, todays)
if (made.status) { console.error(made.stderr); process.exit(1) }
const server = spawn(process.execPath, [path.join(here, 'stand-in.mjs'), 'serve', at], { stdio: 'inherit' })
await new Promise(r => setTimeout(r, 800))
const A = '1.900.0', B = '1.900.1', C = '1.900.2', set = (v) => path.join(sets, v)
try {
  await reaches('before anything', A, 0)
  const state = () => ['state.json', 'native.json'].map(f => fs.existsSync(path.join(at, f)) ? fs.readFileSync(path.join(at, f), 'utf8') : '').join() + fs.readdirSync(path.join(at, 'releases'))
  const was = state(), dry = roll('testers', set(A))
  check('without the words nothing changes, and it says what it would do', dry.status === 0 && dry.stdout.includes('Nothing was changed') && state() === was, dry.stdout + dry.stderr)
  refuses('the wrong words', 'testers', set(A), '--word', 'publish'); refuses("another version's words", 'testers', set(A), '--word', `publish native ${B}`)
  check('nor with the wrong words', state() === was)
  fs.writeFileSync(path.join(at, 'unsigned.txt'), 'Woke-PoE-Trade-Setup-1.900.0.exe')
  refuses('a file GitHub has no build record of', 'testers', set(A), '--word', `publish native ${A}`); check('nor then', state() === was)
  fs.rmSync(path.join(at, 'unsigned.txt'))
  refuses('a version that isn\'t out', 'today', A, '20', '--word', `publish native ${A}`)
  refuses('today\'s app by its number', 'native', '1.330.47', '20')
  does(A, 'testers', set(A)); await reaches('with testers', A, 0)
  refuses('the same version twice', 'testers', set(A)); refuses('the post while nobody has it', 'announce', A)
  does(A, 'today', A, '5'); await reaches('5', A, 5)
  for (const n of [20, 50]) { does(A, 'today', A, String(n)); await reaches(String(n), A, n) }
  refuses('the post at 50', 'announce', A)
  does(A, 'stop', A); await reaches('stopped', A, 0)
  does(A, 'today', A, '50'); await reaches('on again', A, 50)
  // The first version turns out bad: a better one, under a higher number.
  does(A, 'stop', A)
  does(B, 'testers', set(B)); await reaches('the better one with testers', B, 0)
  check('players who have native hear nothing of it yet', feed() === `${A} for 0`, feed())
  refuses('today\'s players before native\'s own', 'today', B, '20')
  does(B, 'native', B, '20'); check('20 of 100 who have native get it', feed() === `${B} for 20`, feed())
  does(B, 'native', B, '100'); does(B, 'today', B, '50'); await reaches('the better one', B, 50)
  refuses('the bad one again, for today\'s players', 'today', A, '50'); refuses('and for native\'s', 'native', A, '50')
  does(B, 'today', B, '100'); await reaches('everybody', B, 100)
  does(B, 'announce', B); check('one post', fs.readFileSync(path.join(at, 'discord.txt'), 'utf8') === `${B}\n`)
  // A bad one that has reached everybody.
  does(C, 'testers', set(C)); does(C, 'native', C, '20'); does(C, 'today', C, '100'); await reaches('the third', C, 100)
  does(C, 'withdraw', C); await reaches('withdrawn', C, 0)
  check("today's app is the latest again, native's feed gives nothing out", JSON.parse(fs.readFileSync(path.join(at, 'state.json'))).latest === '1.330.47' && feed() === `${C} for 0`, feed())
  console.info(roll('status').stdout.trim())
} finally { server.kill(); fs.rmSync(path.dirname(at), { recursive: true }) }
console.info(bad ? `${bad} FAILED` : 'All of it passed.')
process.exit(bad ? 1 : 0)
