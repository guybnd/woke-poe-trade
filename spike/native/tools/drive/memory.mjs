// Memory and processor time of one app after rounds of every window, for the native app and today's by the same
// presses, settings and list (../test/rounds.mjs): node tools/drive/memory.mjs <native or today> <1 or 2> [-] [rounds]
import { start, sleep } from './drive.mjs'
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { before, check, round, settings, windowsOf } from '../test/rounds.mjs'
import { ITEM } from '../test/parts/memory-rounds.mjs'
/** Minutes at rest that the processor time is taken over. */
const REST = Number(process.env.MEMORY_REST ?? 5)
const [app, g, how = '-', rounds = '10'] = process.argv.slice(2), S = 'C:/GitHub/woke/scratch/native-test', dir = `${S}/mem/${app}-${g}-${how}-${Date.now()}`
if (app === 'native' && fs.existsSync(S + '/skip-native')) { console.log('skipped native ' + g); process.exit() }
if (g === '2' && (how === 'gpu64' || how === 'ingpu')) { console.log('skipped ' + how); process.exit() }
const title = `Woke window test ${g}`, N = 'C:/GitHub/woke/wt/native-app/spike/native'
// Both start with the same made-up settings, every tool in them, each in a folder of its own: never the player's.
const data = app === 'today' ? `${dir}/appdata/woke-poe-trade` : dir
fs.mkdirSync(`${data}/apt-data`, { recursive: true })
const c = JSON.parse(fs.readFileSync(new URL(`../../crates/settings/data/poe${g}.json`, import.meta.url))).default
c.woke = { ...c.woke, setupDone: true }; c.windowTitle = title
before(data)
settings(c, +g)
// The game's own files, of neither game the player's.
fs.mkdirSync(`${dir}/game`)
for (const [at, n] of [[c, 1], [(c.woke.poe2 ??= {}), 2]]) {
  at.clientLog = path.resolve(dir, `game/Client${n}.txt`); at.gameConfig = path.resolve(dir, `game/game${n}.ini`)
  fs.writeFileSync(at.clientLog, '')
  fs.writeFileSync(at.gameConfig, '[DISPLAY]\r\nborderless_windowed_fullscreen=true\r\nfullscreen=false\r\n')
}
// Both get today's prices and league list from the internet, as at a player's start, signed in nowhere. No item is searched for.
process.env.WOKE_NO_SEARCH = '1'
for (const w of c.widgets) { if (w.wmType === 'price-check') w.smartInitialSearch = w.lockedInitialSearch = false; if (w.wmType !== 'menu') w.wmWants = 'hide' }
fs.writeFileSync(`${data}/apt-data/config.json`, JSON.stringify(c))
fs.writeFileSync(`${data}/apt-data/woke-app.json`, JSON.stringify({ wizardShown: true, autoUpdate: false, crashPrompt: false, game: 'poe' + g, gameChosen: true }))
// The made-up game's folder, where each looks for it: without one the filter only says so.
fs.mkdirSync(`${dir}/${app === 'today' ? 'documents' : 'user/Documents'}/My Games/${g === '2' ? 'Path of Exile 2' : 'Path of Exile'}`, { recursive: true })
const T = 'C:/GitHub/woke/wt/native-spike/spike/native/out/kit/today/Woke PoE Trade.exe'
// Any other copy of today's app would open the player's own settings and filters.
if (app === 'today' && !fs.readFileSync(path.join(path.dirname(T), 'resources/app.asar')).includes('if (!own) process.exit(3)')) throw new Error(`${T} isn't the comparison's own copy (tools/compare/own-folder.js in it): not started.`)
const a = await start({ game: g, kept: dir.replace(/\//g, '\\'), shots: `${dir}/shots`, wait: 4000, today: app === 'today' ? { exe: T, profile: dir.replace(/\//g, '\\') } : null })
const t0 = Date.now()
/** Its processes, the first one first. */
function own () {
  const all = JSON.parse(execFileSync('powershell', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,CommandLine,PrivatePageCount,WorkingSetSize | ConvertTo-Json -Compress"], { maxBuffer: 1 << 28 }).toString())
  const all0 = all.filter(p => /woke|msedgewebview2/i.test(p.Name)); const ours = all0.filter(p => p.ParentProcessId === a.pid)
  for (let i = 0; i < ours.length; i++) ours.push(...all0.filter(p => p.ParentProcessId === ours[i].ProcessId && !ours.includes(p)))
  return ours
}
function split (when) {
  const ours = own()
  const sum = {}; let total = 0, set = 0
  for (const p of ours) {
    const l = p.CommandLine ?? '', is = k => l.includes('--type=' + k)
    const kind = is('renderer') ? 'page' : is('gpu') ? 'graphics' : is('utility') ? (/Network/.test(l) ? 'network' : /Storage/.test(l) ? 'storage' : 'other') : is('crashpad') ? 'crash' : /--woke-reader|woke-reader/.test(l) ? 'reader' : /msedgewebview2/.test(p.Name) ? 'browser' : 'app'
    sum[kind] = (sum[kind] ?? 0) + p.PrivatePageCount / 1048576; total += p.PrivatePageCount / 1048576; set += p.WorkingSetSize / 1048576
  }
  console.log(`MEMORY ${app} ${how} poe${g} ${when}: ${Math.round(total)} MB private (${Object.entries(sum).map(([k, v]) => k + ' ' + Math.round(v)).join(', ')}), ${ours.length} processes, working set ${Math.round(set)}`)
}
/** Processor time at rest, by the same yardstick for both (crates/app/examples/cost.rs). */
function cost (when) {
  try { console.log(`PROCESSOR ${app} ${how} poe${g} ${when}, a minute of ${REST}:\n${execFileSync(`${N}/target/release/examples/cost.exe`, [String(own()[0].ProcessId), String(REST)]).toString().trimEnd()}`) } catch (e) { console.log(`PROCESSOR ${app} ${when}: not measured, ${e.message}`) }
}
/** Memory and then processor time, from 3 minutes after the last window shut: by then the native app's new page is up. */
async function rests (when) { await sleep(180000); split(`3 minutes after ${when}`); cost(when); if (await a.act('front') !== 'true') console.log(`  the game wasn't in front ${when}: this one doesn't count`) }
const DPI = Number((process.env.DRIVE_SCREEN ?? '2560 1440 144').split(' ')[2])
let gone = false
const hand = {
  act: a.act, dpi: DPI,
  // The native app's page can be another after a rest, or none: an old one never answers, and is asked no more till the next round.
  js: async code => {
    if (gone) return null
    const v = await Promise.race([a.js(code).then(v => v ?? null, () => null), sleep(app === 'today' ? 20000 : 2000)])
    if (v === undefined) gone = app === 'native'
    return v ?? null
  },
  places: () => { const l = app === 'native' && a.log.findLast(l => /^ *(app: )?overlay where \{/.test(l)); return l ? JSON.parse(l.slice(l.indexOf('{'))).areas : [] }
}
const item = path.resolve(import.meta.dirname, '../../../../testing/fixtures', ITEM[g])
async function one (n) {
  gone = !await a.look().then(() => true, () => false)
  const { opened, times, wrong } = await round(hand, +g, async t => { if (n === 1) await a.act('shot ' + t.type) })
  await a.act('item ' + item)
  await check(hand)
  if (await a.act('front') !== 'true') { await a.act('key Shift+Space'); await sleep(500) }
  console.log(`round ${n}: a window visible after ${times[times.length >> 1]} ms typically, ${times.at(-1)} at most; opened ${opened} of ${windowsOf(+g).length}${wrong.length ? `. NOT THE SAME ROUND: ${wrong.join(', ')}` : ''}`)
}
try {
  await a.look()
  await sleep(Math.max(0, 180000 - (Date.now() - t0))); split('3 minutes after launch, nothing opened'); cost('launch')
  for (let n = 1; n <= +rounds; n++) { await one(n); if (n === 1 || n === 3 || n === +rounds) await rests(`${n} rounds of every window`) }
} catch (e) { console.log('FAILED', e.message) }
for (const l of a.log) if (/memory|holds|tools: (drawn|still empty)|panic|Nobody|exit|ended by itself/.test(l)) console.log('  ' + l.slice(0, 260))
await a.end(); process.exit()
