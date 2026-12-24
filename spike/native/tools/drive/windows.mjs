import { start, sleep } from './drive.mjs'
import fs from 'node:fs'
const g = process.argv[2], only = process.argv[3]
const d = JSON.parse(fs.readFileSync('C:/GitHub/woke/wt/native-app/spike/native/crates/settings/data/poe' + g + '.json'))
const ready = [...fs.readFileSync('C:/GitHub/woke/wt/native-app/spike/native/crates/app/src/tools.rs', 'utf8').match(/READY[^=]*= \[([\s\S]*?)\];/)[1].matchAll(/"([^"]+)"/g)].map(m => m[1])
const list = [{ type: 'settings', name: 'Settings' }, ...d.tools.filter(t => t.offered && ready.includes(t.type))].filter(t => !only || only.split(',').includes(t.type))
const a = await start({ game: g, kept: 'C:\\GitHub\\woke\\scratch\\native-test\\kept-' + g + '-' + (process.env.KEPT ?? 'c396'), shots: 'C:/GitHub/woke/scratch/native-test/w/p' + g, wait: 6000 })
await a.look()
const see = t => a.js(`(()=>{const e=document.querySelector('[data-wm-type="${t}"]');if(!e)return null;let best=null;for(const x of [e,...e.querySelectorAll('*')]){const r=x.getBoundingClientRect();if(r.width>90&&r.height>18&&getComputedStyle(x).visibility!=='hidden'){best=r;break}}if(!best)return null;const c=[...e.querySelectorAll('button')].find(b=>/^(close|hide)/i.test(b.title||b.getAttribute('aria-label')||'')&&b.getBoundingClientRect().width);const k=c?.getBoundingClientRect();return {vis:document.visibilityState,x:best.x|0,y:best.y|0,w:best.width|0,h:best.height|0,text:e.innerText.trim().length,head:e.innerText.trim().replace(/\\s+/g,' ').slice(0,60),busy:/loading/i.test(e.innerText),close:k?[(k.x+k.width/2)*devicePixelRatio|0,(k.y+k.height/2)*devicePixelRatio|0]:null}})()`)
async function open(t) {
  if (await a.act('front') === 'true') { await a.act('key Shift+Space'); await sleep(700) }
  if (t.type === 'settings') await a.act('click 40 365')
  else { await a.act('click 27 270'); await sleep(450); await a.act('type ' + t.name.toLowerCase().split("'")[0]); await sleep(350); await a.act('key Enter') }
  const from = Date.now(); let s
  while (Date.now() - from < 10000) { s = await see(t.type); if (s && s.vis === 'visible' && s.text > 0) break; await sleep(15) }
  return { s, ms: Date.now() - from }
}
for (const t of list) {
  const e0 = a.errors.length, l0 = a.log.length
  try {
    const one = await open(t); await sleep(2500)
    const s = await see(t.type); await a.act('shot ' + t.type)
    let shut = '-', two = null
    if (s?.close) { await a.act(`click ${s.close.join(' ')}`); await sleep(700); shut = await see(t.type) ? 'STILL THERE' : 'closed'; two = await open(t); await sleep(800); const s2 = await see(t.type); two.ok = !!s2 && s2.text > 0; if (s2?.close) { await a.act(`click ${s2.close.join(' ')}`); await sleep(500) } }
    console.log(`${s && s.text > 0 && two?.ok && shut === 'closed' ? 'ok  ' : 'LOOK'} poe${g} ${t.name}: ${one.ms} ms, again ${two?.ms} ms ${two?.ok ? '' : 'NOT BACK'}, ${shut}, ${s ? `${s.w}x${s.h} at ${s.x},${s.y}, ${s.text} letters${s.busy ? ', LOADING' : ''}: ${s.head}` : 'NOT SHOWN'}`)
  } catch (e) { console.log('LOOK', t.name, e.message) }
  for (const x of [...a.errors.slice(e0), ...a.log.slice(l0).filter(l => !/hotkey|Zones|HostConfig/.test(l))].slice(0, 6)) console.log('       ' + x.replace(/\s+/g, ' ').slice(0, 230))
}
console.log('memory', await a.act('memory'), '| keys the game got:', await a.act('got'))
await a.end(); process.exit()
