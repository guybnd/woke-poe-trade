// The whole rollout on this PC, with 100 players whose apps ask as today's does: its own updater
// (electron-updater, from main/node_modules), one place in the line each. Nothing is installed.
//   node packaging/release/try.mjs <main/node_modules> <folder of packaging/today.sh with 2.0.0, 2.0.1 and 2.0.2> <folder with today's setup and latest.yml>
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
const A = '2.0.0', B = '2.0.1', C = '2.0.2', set = (v) => path.join(sets, v)
try {
  await reaches('before anything', A, 0)
  const state = () => ['state.json', 'native.json'].map(f => fs.existsSync(path.join(at, f)) ? fs.readFileSync(path.join(at, f), 'utf8') : '').join() + fs.readdirSync(path.join(at, 'releases'))
  const was = state(), dry = roll('testers', set(A))
  check('without the words nothing changes, and it says what it would do', dry.status === 0 && dry.stdout.includes('Nothing was changed') && state() === was, dry.stdout + dry.stderr)
  refuses('the wrong words', 'testers', set(A), '--word', 'publish'); refuses("another version's words", 'testers', set(A), '--word', `publish native ${B}`)
  check('nor with the wrong words', state() === was)
  fs.writeFileSync(path.join(at, 'unsigned.txt'), 'Woke-PoE-Trade-Setup-2.0.0.exe')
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
  does(C, 'testers', set(C)); fs.writeFileSync(path.join(at, 'releases', `v${C}`, 'notes.txt'), 'The notes'); await reaches('the third, hidden', B, 100)
  does(C, 'everybody', C); await reaches('the third', C, 100); check('and all who have native', feed() === `${C} for 100`, feed())
  // The brake, cut off after each of its steps: nobody gets it from the first on, and the same line finishes it.
  const full = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-full-')); fs.cpSync(at, full, { recursive: true })
  const back = () => { fs.rmSync(at, { recursive: true }); fs.cpSync(full, at, { recursive: true }) }
  const brake = (...a) => roll('withdraw', C, '--word', `publish native ${C}`, ...a)
  const parts = roll('withdraw', C).stdout.split('\n').filter(l => l.startsWith('would do')).length
  check('the brake has six steps, and says them first', parts === 6 && feed() === `${C} for 100`, String(parts))
  for (let n = 1; n < parts; n++) {
    back(); const c = brake('--cut', String(n)); await reaches(`the brake cut off after ${n}`, C, 0)
    const r = brake(); check(`  and the same line again does the rest`, c.status === 3 && r.status === 0 && (r.stdout.match(/^done/gm) ?? []).length === parts - n && r.stdout.includes('Nobody gets it any more'), r.stdout + r.stderr)
  }
  back(); fs.rmSync(path.join(at, 'native.json'))
  check('without a feed it works too', brake().status === 0)
  back(); fs.writeFileSync(path.join(at, 'breaks.txt'), 'putFeed'); let r = brake()
  check('one step fails: the rest is done, and it says so', r.status === 1 && /FAILED: native's own feed/.test(r.stderr) && /NOT RIGHT: native's own feed/.test(r.stderr) && (r.stdout.match(/^done/gm) ?? []).length === parts - 1, r.stdout + r.stderr)
  fs.rmSync(path.join(at, 'breaks.txt')); r = brake(); check('and the same line again finishes it', r.status === 0, r.stdout + r.stderr)
  r = brake(); check('once more changes nothing and reads it back again', r.status === 0 && r.stdout.includes('withdrawn already') && (r.stdout.match(/right after/g) ?? []).length === 4, r.stdout + r.stderr)
  await reaches('withdrawn', C, 0); refuses('a withdrawn one again', 'everybody', C); refuses('nor by its share', 'today', C, '100')
  check('the release page says so first', fs.readFileSync(path.join(at, 'releases', `v${C}`, 'notes.txt'), 'utf8').startsWith('**This version is withdrawn.'))
  fs.rmSync(full, { recursive: true })
  check("today's app is the latest again, native's feed gives nothing out", JSON.parse(fs.readFileSync(path.join(at, 'state.json'))).latest === '1.330.47' && feed() === `${C} for 0`, feed())
  console.info(roll('status').stdout.trim())
} finally { server.kill(); fs.rmSync(path.dirname(at), { recursive: true }) }
console.info(bad ? `${bad} FAILED` : 'All of it passed.')
process.exit(bad ? 1 : 0)
