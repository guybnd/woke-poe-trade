import { start, sleep } from './drive.mjs'
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
const [app, g, how = '-', rounds = '3'] = process.argv.slice(2), S = 'C:/GitHub/woke/scratch/native-test', dir = `${S}/mem/${app}-${g}-${how}-${Date.now()}`
if (app === 'native' && fs.existsSync(S + '/skip-native')) { console.log('skipped native ' + g); process.exit() }
if (g === '2' && (how === 'gpu64' || how === 'ingpu')) { console.log('skipped ' + how); process.exit() }
const title = `Woke window test ${g}`
// Both start from the same copy of the settings, each in a folder of its own.
const data = app === 'today' ? `${dir}/appdata/woke-poe-trade` : dir
fs.mkdirSync(`${data}/apt-data`, { recursive: true })
for (const f of fs.readdirSync(`${S}/real-backup`)) if (f.startsWith('woke-')) fs.cpSync(`${S}/real-backup/${f}`, `${data}/${f}`, { recursive: true })
const c = JSON.parse(fs.readFileSync(`${S}/real-backup/apt-data/config.json`)); c.windowTitle = title
for (const w of c.widgets) if (w.wmType !== 'menu') w.wmWants = 'hide'
fs.writeFileSync(`${data}/apt-data/config.json`, JSON.stringify(c))
fs.writeFileSync(`${data}/apt-data/woke-app.json`, JSON.stringify({ ...JSON.parse(fs.readFileSync(`${S}/real-backup/apt-data/woke-app.json`)), wizardShown: true, autoUpdate: false, crashPrompt: false, game: 'poe' + g, gameChosen: true }))
if (app === 'today') fs.mkdirSync(`${dir}/documents/My Games/${g === '2' ? 'Path of Exile 2' : 'Path of Exile'}`, { recursive: true })
const T = 'C:/GitHub/woke/wt/native-spike/spike/native/out/kit/today/Woke PoE Trade.exe'
const d = JSON.parse(fs.readFileSync(`C:/GitHub/woke/wt/native-app/spike/native/crates/settings/data/poe${g}.json`))
const list = d.tools.filter(t => t.offered && !['woke-campaign', 'woke-net-worth', 'woke-trades', 'woke-trade-log'].includes(t.type))
const a = await start({ game: g, kept: dir.replace(/\//g, '\\'), shots: `${dir}/shots`, wait: 4000, today: app === 'today' ? { exe: T, profile: dir.replace(/\//g, '\\') } : null })
const t0 = Date.now()
function split (when) {
  const all = JSON.parse(execFileSync('powershell', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,CommandLine,PrivatePageCount,WorkingSetSize | ConvertTo-Json -Compress"], { maxBuffer: 1 << 28 }).toString())
  const all0 = all.filter(p => /woke|msedgewebview2/i.test(p.Name)); const ours = all0.filter(p => p.ParentProcessId === a.pid)
  for (let i = 0; i < ours.length; i++) ours.push(...all0.filter(p => p.ParentProcessId === ours[i].ProcessId && !ours.includes(p)))
  const sum = {}; let total = 0, set = 0
  for (const p of ours) {
    const l = p.CommandLine ?? '', is = k => l.includes('--type=' + k)
    const kind = is('renderer') ? 'page' : is('gpu') ? 'graphics' : is('utility') ? (/Network/.test(l) ? 'network' : /Storage/.test(l) ? 'storage' : 'other') : is('crashpad') ? 'crash' : /--woke-reader|woke-reader/.test(l) ? 'reader' : /msedgewebview2/.test(p.Name) ? 'browser' : 'app'
    sum[kind] = (sum[kind] ?? 0) + p.PrivatePageCount / 1048576; total += p.PrivatePageCount / 1048576; set += p.WorkingSetSize / 1048576
  }
  console.log(`MEMORY ${app} ${how} poe${g} ${when}: ${Math.round(total)} MB private (${Object.entries(sum).map(([k, v]) => k + ' ' + Math.round(v)).join(', ')}), ${ours.length} processes, working set ${Math.round(set)}`)
}
const see = t => a.js(`(()=>{const e=document.querySelector('[data-wm-type="${t}"]');if(!e)return null;const c=[...e.querySelectorAll('button')].find(b=>/^(close|hide)/i.test(b.title||b.getAttribute('aria-label')||'')&&b.getBoundingClientRect().width);const k=c?.getBoundingClientRect();return k?[(k.x+k.width/2)*devicePixelRatio|0,(k.y+k.height/2)*devicePixelRatio|0].join(' '):null})()`)
async function round (n) {
  const seen = [], not = [], times = []
  for (const t of list) {
    if (await a.act('front') === 'true') { await a.act('key Shift+Space'); await sleep(600) }
    await a.act('click 27 270'); await sleep(450); await a.act('type ' + t.name.toLowerCase().split("'")[0]); await sleep(350); const t1 = Date.now(); await a.act('key Enter')
    let x; for (let i = 0; i < 150 && !((x = await see(t.type)) && await a.js('document.visibilityState') === 'visible'); i++) await sleep(10); const took = Date.now() - t1
    if (x) { seen.push(t.name); times.push(took); await sleep(900); if (n === 1) await a.act('shot ' + t.type); x = await see(t.type) ?? x; await a.act('click ' + x); await sleep(500) } else { not.push(t.name); await a.act('key Escape'); await sleep(300) }
  }
  if (await a.act('front') !== 'true') { await a.act('key Shift+Space'); await sleep(500) }
  times.sort((p, q) => p - q); console.log(`round ${n}: a window visible after ${times[times.length >> 1]} ms typically, ${times.at(-1)} at most; opened and closed ${seen.length}${not.length ? ', not seen: ' + not.join(', ') : ''}`)
}
try {
  await a.look()
  await sleep(Math.max(0, 75000 - (Date.now() - t0))); split('75 s after launch, nothing opened')
  await round(1)
  if (app === 'native' || app === 'today') { await a.act('key Shift+Space'); await sleep(600); await a.act('click 27 270'); await sleep(450); await a.act('type map mods'); await sleep(350); await a.act('key Enter'); await sleep(8000); split('with Map mods open'); const x = await see('woke-map-mods'); if (x) await a.act('click ' + x); await sleep(400); if (await a.act('front') !== 'true') await a.act('key Shift+Space') }
  await sleep(75000); split('75 s after every window was opened and closed')
  if (rounds === '3') { await round(2); await round(3) } else throw new Error('one round only, done'); await sleep(75000); split('75 s after the third round')
} catch (e) { console.log('FAILED', e.message) }
for (const l of a.log) if (/memory|holds|tools: (drawn|still empty)|panic|Nobody|exit|ended by itself/.test(l)) console.log('  ' + l.slice(0, 260))
await a.end(); process.exit()
