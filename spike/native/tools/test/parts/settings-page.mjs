// What the parts of settings.mjs and import.mjs share: a price check, the Settings pages, what is
// saved, and a file another program holds.
import fs from 'node:fs'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { NotReached } from '../runner.mjs'
import { middle, start } from '../player.mjs'
import { sleep } from '../session.mjs'

export const show = v => JSON.stringify(v)
export const pct = v => `${Math.round(v * 100)} %`
/** Items of each game: files of testing/fixtures, or a text of its own where there's none. `itself`: one that is searched without a click. */
export const ITEMS = {
  1: { itself: 'items/viscera-ghostly-claw.txt', ring: 'items/rare-ring.txt', belt: 'items/rare-belt-catalysed.txt', map: 'items/map-rare-t16.txt', money: 'items/currency-divine.txt' },
  2: { itself: 'poe2/MagicRelic.txt', ring: 'poe2/RareRingResLife.txt', belt: 'poe2/RareAmuletInstilled.txt', map: 'poe2/RareWaystoneT15Corrupted.txt', money: 'Item Class: Stackable Currency\r\nRarity: Currency\r\nDivine Orb\r\n--------\r\nStack Size: 3/10\r\n--------\r\nRandomises the numeric values of modifiers on an item\r\n--------\r\nRight click this item then left click a magic, rare or unique item to apply it.\r\nShift click to unstack.\r\n' }
}

// ---- the price check ----

export const names = p => [...new Set(p.places('overlay').map(a => a[0]))].slice(0, 60).join(', ')
export const within = (box, b) => { const [x, y] = middle(b); return x >= box[0] && x < box[0] + box[2] && y >= box[1] && y < box[1] + box[3] }
export const windowUp = p => p.place('overlay', 'name') && p.place('overlay', 'filters')
export const cardUp = p => p.place('overlay', 'instant-price')
export async function shut (p) {
  // The one of the quick key goes with the mouse, once it is far from where it was then.
  await p.act('move 300 500')
  await p.act('move 5 5')
  for (let i = 0; i < 4 && (windowUp(p) || cardUp(p)); i++) { await p.key('Escape'); await p.wait(() => !windowUp(p) && !cardUp(p), 1200) }
  await p.overlay(false)
  await p.act('move 5 5')
  if (windowUp(p) || cardUp(p)) throw new NotReached('the price check before this one stays open')
}
/** Ctrl + D on an item, from the game. `window`, `card`, or null when nothing came. */
export async function check (p, ctx, item, key = 'Ctrl+D') {
  await shut(p)
  const what = ITEMS[ctx.game][item] ?? item
  if (what.includes('\n')) {
    const file = path.join(p.shots, `item-${ctx.game}-${item}.txt`)
    fs.writeFileSync(file, what)
    await p.act(`item ${file}`)
  } else await p.item(what)
  p.mark()
  await p.key(key)
  const up = await p.wait(() => (windowUp(p) ? 'window' : cardUp(p) ? 'card' : null), 6000)
  await sleep(700)
  return up || null
}
export async function mustCheck (p, ctx, item) {
  if (await check(p, ctx, item) !== 'window') throw new NotReached(`no price check window for the ${item}: ${names(p) || 'nothing is up'}`)
}
/** The mod rows on the screen: `{ id, box, text, on }`. One that isn't ticked has a place for its words. */
export function rows (p) {
  const words = p.places('overlay', 'words')
  return p.places('overlay').flatMap(([name, box]) => {
    const id = /^row-(\d+)$/.exec(name)?.[1]
    const text = id && words.find(w => within(box, w[1]))?.[0]
    return text ? [{ id, box, text, on: !p.place('overlay', `words-${id}`) }] : []
  })
}
export const said = l => l.map(r => `${r.on ? '[x]' : '[ ]'} ${r.text}`).join(' | ') || 'no rows'
export const row = (p, text) => rows(p).find(r => r.text === text)
/** Always or Never from a mod's own menu. */
export async function tickAlways (p, r, word) {
  await p.act(`right ${middle(r.box).map(Math.round).join(' ')}`)
  await p.tap('overlay', word)
  await sleep(200)
  await p.key('Escape')
  await p.gone('overlay', 'menu', 1500)
}
export const listed = (p, ms = 6000) => p.wait(() => p.place('overlay', 'listing-0'), ms)
/** Its listings, for one that waits for Search too: a rare does, so that its mods can be picked first. */
export async function search (p) {
  if (!p.place('overlay', 'listing-0') && p.place('overlay', 'search')) await p.tap('overlay', 'search')
  return listed(p)
}

// ---- the pages ----

export const IN = 'settings', TOP = `document.querySelector('#overlay-window > [data-wm-type="${IN}"]')`
/** The settings as saved, or null in the middle of a write. */
export const config = s => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')) } catch { return null } }
export const widget = (c, type) => c?.widgets.find(w => w.wmType === type)
export const looks = s => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'looks.json'), 'utf8')) } catch { return {} } }
/** Waits until what is saved is as `f` wants it. Saves come a moment after a change. */
export const saved = (s, f) => s.wait(() => { const c = config(s.s); return !!c && !!f(c) }, 6000, 150)

/** By its button on the toolbar: while it has one, All tools doesn't list it. */
async function openSettings (p) {
  const id = widget(config(p.session), IN)?.wmId, own = id && await p.at('overlay', `tool-${id}`, 1500)
  if (!own) return p.must(IN, 'settings')
  await p.click(middle(own))
  if (!await p.wait(() => p.shows(IN), 10000)) throw new NotReached("its button on the toolbar didn't open Settings")
  await sleep(500)
}
/** One of the Settings pages, by its name at the left. */
export async function page (p, name) {
  // A check that has the keyboard looks like the open overlay from here, and the toolbar isn't there under one.
  if (windowUp(p) || cardUp(p)) await shut(p)
  await p.overlay(true)
  if (!await p.wait(() => p.shows(IN), 1200)) await openSettings(p)
  await p.js(`(() => { const e = [...${TOP}.querySelectorAll('nav [role="button"]')].find(e => e.textContent.trim().startsWith(${show(name)})); e?.scrollIntoView({ block: 'center' }); return !!e })()`)
  await sleep(150)
  await p.press('nav [role="button"]', IN, name)
  if (!await p.wait(() => p.js(`${TOP}?.querySelector('[data-page-head]')?.textContent.includes(${show(name)}) ?? false`), 4000)) throw new NotReached(`the page ${name} didn't open`)
  await sleep(500)
}
/** Brings it into view: `first` picks from what fits the selector, by its words. */
export async function seen (p, selector, words = null) {
  const there = await p.wait(() => p.js(`(() => { const e = [...(${TOP}?.querySelectorAll(${show(selector)}) ?? [])].find(e => ${show(words)} === null || e.textContent.includes(${show(words)})); e?.scrollIntoView({ block: 'center' }); return !!e })()`), 4000)
  if (!there) throw new NotReached(`${words ?? selector} isn't on the page`)
  await sleep(200)
}
export async function press (p, selector, words = null) { await seen(p, selector, words); return p.press(selector, IN, words) }
export const of = label => `[data-setting="${label}"]`
export const isOn = (p, selector) => p.js(`(() => { const e = ${TOP}?.querySelector(${show(selector)}); return e ? e.getAttribute('aria-checked') === 'true' || e.classList.contains('on') : null })()`)
/** A switch put on or off with a click, if it isn't already. */
export async function turn (p, selector, on) {
  await seen(p, selector)
  if (await isOn(p, selector) !== on) { await p.press(selector, IN); await p.wait(async () => await isOn(p, selector) === on, 1500) }
  return await isOn(p, selector) === on
}
/** A slider clicked as near to `want` as the mouse gets. Answers what it stands at then. */
export async function slide (p, id, want) {
  await seen(p, id)
  const at = () => p.js(`(() => { const e = ${TOP}.querySelector(${show(id)}); return { min: +e.min, max: +e.max, now: +e.value, tall: Math.min(e.clientHeight, e.clientWidth) * devicePixelRatio } })()`)
  const r = await at(), b = await p.box(id, IN), knob = Math.min(16, r.tall), part = (want - r.min) / (r.max - r.min)
  await p.click([b[0] + knob / 2 + (b[2] - knob) * part, b[1] + b[3] / 2])
  await sleep(500)
  return (await at()).now
}
export const text = p => p.js(`${TOP}?.querySelector('main')?.innerText ?? ''`)

// ---- a start ----

export const without = { done: ['price-check-tour', 'loot-filter-tour'] }
export const area = (name, parts, more = {}) => {
  const { change = c => { c.woke.hints = without }, ...o } = more
  return { name, page: true, start: 60000, open: start(ctx => ({ run: 'settings', title: `Woke settings ${ctx.game}`, saved: true, change: c => change(c, ctx.game), ...o })), parts }
}
/** `run(p, finds, ctx, s)`, with the player's own wait and folder in one for `saved`. */
export const files = (p, s) => ({ s, wait: (...a) => p.wait(...a) })

/**
 * Another program that has a file open. `share`: 'Read' lets others read it, 'None' nobody. It ends by itself after
 * `seconds`, or with `kill()`.
 */
export function hold (file, seconds, share = 'Read') {
  const busy = () => { try { fs.closeSync(fs.openSync(file, share === 'None' ? 'r' : 'r+')); return false } catch { return true } }
  // The script's own tests have no Windows: nobody may read it is all the same there.
  if (process.platform !== 'win32') { const { mode } = fs.statSync(file); fs.chmodSync(file, share === 'None' ? 0 : 0o444); return { kill: () => fs.chmodSync(file, mode) } }
  const child = spawn('powershell.exe', ['-NoProfile', '-Command', `$f = [IO.File]::Open('${file.replaceAll("'", "''")}', 'Open', 'Read', '${share}'); Start-Sleep ${seconds}; $f.Close()`], { stdio: 'ignore', windowsHide: true })
  child.on('error', () => {})
  const nap = new Int32Array(new SharedArrayBuffer(4))
  for (let i = 0; i < 100; i++) {
    if (busy()) return child
    Atomics.wait(nap, 0, 0, 100)
  }
  child.kill()
  throw new NotReached(`${path.basename(file)} couldn't be held by another program`)
}

/** A page of the app by its address, asked by the debug port. */
export async function ask (p, which) {
  const t = await p.wait(async () => { try { return (await p.pages()).find(t => t.type === 'page' && which(t.url)) } catch { return null } }, 30000, 300)
  if (!t) return null
  const ws = new WebSocket(t.webSocketDebuggerUrl), waits = new Map()
  let id = 0
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new Error("the page can't be asked")) })
  ws.onmessage = m => { const d = JSON.parse(m.data); waits.get(d.id)?.(d.result); waits.delete(d.id) }
  ws.onclose = () => { for (const f of waits.values()) f(null) }
  return {
    close: () => ws.close(),
    js: code => new Promise(resolve => { if (ws.readyState !== 1) return resolve(undefined); waits.set(++id, r => resolve(r?.result?.value)); ws.send(JSON.stringify({ id, method: 'Runtime.evaluate', params: { expression: code, returnByValue: true, awaitPromise: true } })) }),
    /** One that gets no answer, such as the page's end. */
    tell: method => ws.send(JSON.stringify({ id: ++id, method }))
  }
}
