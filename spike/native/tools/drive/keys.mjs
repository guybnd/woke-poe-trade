// The key test's points, by the page's own places, so any screen scale works.
import fs from 'node:fs'
import { start, sleep } from './drive.mjs'
const g = process.argv[2], S = 'C:/GitHub/woke/scratch/native-test'
// Places on the laptop's screen, 2560x1440 at 150 %, put on this one: the dock's grow with the scale, those beside everything with the screen.
const [W, H, DPI] = (process.env.DRIVE_SCREEN ?? '2560 1440 144').split(' ').map(Number)
const at = (x, y) => `${Math.round(x * W / 2560)} ${Math.round(y * H / 1440)}`, dock = (x, y) => `${Math.round(x * DPI / 144)} ${Math.round(y * DPI / 144)}`
const items = process.env.DRIVE_ITEMS ?? `C:/GitHub/woke/wt/native-spike/spike/native/out/kit/items/poe${g}`
const a = await start({ game: g, kept: `C:\\GitHub\\woke\\scratch\\native-test\\kept-${g}-c396`, shots: S + '/k' + g, wait: 6000 })
await a.look(); let fine = true
const say = (what, ok, more = '') => { fine &&= ok; console.log(`${ok ? 'PASS' : 'FAIL'} poe${g} ${what} ${ok ? '' : more}`) }
const front = async () => await a.act('front') === 'true'
const got = () => a.act('got')
const T = 'woke-regex-library'
const see = () => a.js(`(()=>{const e=document.querySelector('[data-wm-type="${T}"]');if(!e||document.visibilityState!=='visible')return null;const b=[...e.querySelectorAll('button')].find(b=>/^(close|hide)/i.test(b.title||'')&&b.getBoundingClientRect().width);const i=[...e.querySelectorAll('input,textarea')].find(x=>x.getBoundingClientRect().width>40);const m=r=>r&&[(r.x+r.width/2)*devicePixelRatio|0,(r.y+r.height/2)*devicePixelRatio|0];return {shut:m(b?.getBoundingClientRect()),box:m(i?.getBoundingClientRect()),text:i?.value,focus:document.activeElement===i,n:e.innerText.length}})()`)
await got()
await a.act('key Shift+Space'); await sleep(700); say('Shift + Space opens the overlay', !await front())
await a.act('key Shift+Space'); await sleep(700); say('and shuts it', await front())
await a.act('key Shift+Space'); await sleep(700); await a.act('click ' + dock(27, 270)); await sleep(450); await a.act('shot all-tools'); await a.act('key Escape'); await sleep(400); say('Escape shuts All tools, not the overlay', !await front())
await a.act('key Escape'); await sleep(600); say('Escape again goes back to the game', await front())
await a.act('key Shift+Space'); await sleep(700); await a.act('click ' + at(1280, 1300)); await sleep(500); say('a click beside everything goes back to the game', await front())
await a.act('key Shift+Space'); await sleep(700); await a.act('click ' + dock(27, 270)); await sleep(450); await a.act('type regex library'); await sleep(350); await a.act('key Enter'); await sleep(1500)
let s = await see(); say('the Regex library opens', !!s?.n, JSON.stringify(s)); await a.act('shot tool')
await got(); await a.act('click ' + at(1900, 1300)); await sleep(700); say('a click beside it goes back to the game', await front()); say('and it is out of sight', !await see()); await a.act('shot away'); console.log('     the game got:', await got())
await a.act('key Shift+Space'); await sleep(900); s = await see(); say('Shift + Space brings it back', !!s?.n)
if (s?.box) { await a.act('click ' + s.box.join(' ')); await sleep(300); await a.act('type flec'); await sleep(500); s = await see(); say('its box takes typing', /flec/i.test(s?.text ?? ''), JSON.stringify(s)); await a.act('shot typed') } else say('its box is there', false)
await a.act('key Escape'); await sleep(700); const f1 = await front(); await a.act('shot escaped'); say('Escape in it goes back to the game', f1)
if (await front()) { await a.act('key Shift+Space'); await sleep(900) }
s = await see(); if (s?.shut) { await a.act('click ' + s.shut.join(' ')); await sleep(900) } say('its × closes it', !(await see())?.n)
if (!await front()) { await a.act('key Shift+Space'); await sleep(700) }
const stray = await got(); say('the game got none of those keys', !stray, stray)
await a.act('key F5'); await sleep(900); console.log('     F5 gave the game:', await got())
await a.act('move ' + at(1920, 720)); await a.act('down Ctrl'); await sleep(120); await a.act('wheel -120'); await sleep(200); await a.act('wheel 120'); await sleep(200); await a.act('up Ctrl'); await sleep(200); console.log('     Ctrl + wheel gave the game:', await got())
await a.act(`item ${items}/${fs.readdirSync(items).find(f => (g === '1' ? /^rare-fractured/ : /rare/i).test(f))}`)
await a.act('move ' + at(1920, 720)); await a.act('key Ctrl+D'); await sleep(1500); await a.act('shot check'); console.log('     Ctrl + D gave the game:', await got(), '| the game in front:', await front())
await a.act('key Escape'); await sleep(600); if (!await front()) { await a.act('key Escape'); await sleep(600) } say('Escape after the check: the game is in front', await front())
await a.act('move ' + at(1920, 720)); await a.act('key Alt+]'); await sleep(2000); await a.act('shot stricter'); say('Alt + ] keeps the game in front', await front()); console.log('     and gave the game:', await got())
await a.act('key Alt+['); await sleep(2000); await a.act('shot looser'); say('Alt + [ keeps the game in front', await front()); console.log('     and gave the game:', await got())
console.log(a.log.filter(l => /hotkey|filter|strict/i.test(l)).slice(-12).join('\n')); console.log('page errors:', a.errors.length, a.errors.slice(0, 3))
await a.end(); process.exit(fine ? 0 : 1)
