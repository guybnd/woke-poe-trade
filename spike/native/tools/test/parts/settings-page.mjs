// For parts that use Settings: a price check, the window of Settings, what is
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
// In both styles of the window: the item tooltip and the classic one.
export const windowUp = p => p.place('overlay', 'filters')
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

// ---- the window of Settings ----

// The app draws it itself: its rows are places called `row <label>`, with what each is set to in words
// (`= On`), its pages `page-<id>`, and `list` and `main` are what scrolls.
export const IN = 'settings'
/** The settings as saved, or null in the middle of a write. */
export const config = s => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')) } catch { return null } }
export const widget = (c, type) => c?.widgets.find(w => w.wmType === type)
export const looks = s => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'looks.json'), 'utf8')) } catch { return {} } }
/** Waits until what is saved is as `f` wants it. Saves come a moment after a change. */
export const saved = (s, f) => s.wait(() => { const c = config(s.s); return !!c && !!f(c) }, 6000, 150)

/** Its window: the one with a cross. A tool's gear goes by the same name, and other windows have a `list` too. */
export const win = p => p.places('overlay').find(a => a[0] === IN && p.inside('overlay', a[1], 'close'))?.[1] ?? null
const area_ = (p, name) => there(p, win(p), name)[0]?.[1] ?? null
export const up = p => !!win(p)
/** What lies in a box, not what the box lies in. */
const there = (p, box, name, kind = 'areas') => (box ? p.places('overlay', kind).filter(a => within(box, a[1]) && a[1][2] <= box[2] + 2 && a[1][3] <= box[3] + 2 && (typeof name === 'string' ? a[0] === name : name.test(a[0]))) : [])
/** A row by its label, and by other words of it where two have the same. A test of the window's own reads these: each has to be one of its rows. */
export const of = (label, has = null) => ({ name: `row ${label}`, has, toString: () => label })

/** By its button on the toolbar: while it has one, All tools doesn't list it. */
async function openSettings (p) {
  const id = widget(config(p.session), IN)?.wmId, own = id && await p.at('overlay', `tool-${id}`, 1500)
  if (own) await p.click(middle(own))
  else {
    await p.allTools()
    await p.act('type settings')
    await sleep(350)
    await p.key('Enter')
  }
  if (!await p.wait(() => up(p), 10000)) throw new NotReached("Settings didn't open")
  await sleep(500)
}
/** How long a turn of the wheel glides for this player, where a part makes movements longer. */
export const glides = new WeakMap()
/**
 * Scrolls `list` or `main` until `find` answers a box that isn't cut off there. Null: it isn't on it,
 * from top to bottom.
 */
async function reach (p, area, find) {
  const box = () => area_(p, area)
  const fits = b => { const m = box(); return b && m && b[1] > m[1] + 2 && b[1] + b[3] < m[1] + m[3] - 2 ? b : null }
  if (!await p.wait(box, 3000)) throw new NotReached(`Settings has no "${area}": ${names(p)}`)
  if (fits(find())) return find()
  const now = () => show(p.places('overlay').filter(a => within(box(), a[1])))
  // The edge of what scrolls: nothing there takes the wheel or shows a tooltip.
  const turnTo = async by => {
    const was = now(), [x, y, , h] = box()
    await p.act(`move ${Math.round(x + 6)} ${Math.round(y + h / 2)}`)
    await p.act(`wheel ${by}`)
    const moved = await p.wait(() => now() !== was, 400, 30)
    // It glides there, and a press on its way stops it where it is seen.
    await sleep(glides.get(p) ?? 230)
    return moved
  }
  for (let i = 0; i < 80; i++) if (!await turnTo(1200)) break
  for (let i = 0; i < 200; i++) {
    if (fits(find())) return find()
    if (!await turnTo(-240)) return find()
  }
  return null
}
/** One of the Settings pages, by its name at the left. */
export async function page (p, name) {
  // A check that has the keyboard looks like the open overlay from here, and the toolbar isn't there under one.
  if (windowUp(p) || cardUp(p)) await shut(p)
  // What was shut just now gives the front back to the game, and its hotkeys are there a moment later.
  await sleep(400)
  await p.overlay(true)
  if (!await p.wait(() => up(p), 1200)) await openSettings(p)
  const b = await reach(p, 'list', () => there(p, area_(p, 'list'), name, 'words')[0]?.[1])
  if (!b) throw new NotReached(`Settings has no page ${name}`)
  await p.click(middle(b))
  if (!await p.wait(() => p.place('overlay', `page ${name}`, 'words'), 4000)) throw new NotReached(`the page ${name} didn't open`)
  await sleep(300)
}
const find = (p, { name, has }) => reach(p, 'main', () => there(p, area_(p, 'main'), name).find(r => !has || there(p, r[1], has, 'words').length)?.[1])
/** Brings a row into view, and answers where it is. */
export async function seen (p, label) {
  const b = await find(p, label)
  if (!b) throw new NotReached(`${label} isn't on the page`)
  return b
}
/** What a row is set to, as it says it: `On`, `125%`, `Ctrl + D`. Null without that row. */
export async function valueOf (p, label) { const b = await find(p, label); return there(p, b, /^= /, 'words')[0]?.[0].slice(2) ?? null }
export async function isOn (p, label) { const v = await valueOf(p, label); return v === null ? null : v === 'On' }
/** What of a row takes the mouse, but for its help and the mark that puts it back. */
const works = (p, b) => there(p, b, /./).filter(a => !/^row |^reset-|-hint$|^help-|^also-/.test(a[0]))
/** A click in a row: on these words of it, or on the control itself. A list that opens is picked from. */
export async function press (p, label, words = null) {
  const b = await seen(p, label), word = t => p.places('overlay', 'words').filter(w => within(t, w[1])).find(w => w[0] === words)?.[1]
  const at = words === null ? works(p, b)[0]?.[1] : word(b)
  if (at) { await p.click(middle(at)); await sleep(150); return at }
  const opens = words !== null && works(p, b)[0]
  if (!opens) throw new NotReached(`${label} has no ${words ?? 'control'}: ${there(p, b, /./).map(a => a[0]).join(', ')}`)
  await p.click(middle(opens[1]))
  const menu = await p.at('overlay', 'menu'), one = menu && await p.wait(() => word(menu), 1500)
  if (!one) throw new NotReached(`${label} doesn't list ${words}: ${menu ? there(p, menu, /./, 'words').map(a => a[0]).join(', ') : 'no list opened'}`)
  await p.click(middle(one))
  await p.gone('overlay', 'menu', 1500)
  return one
}
/** A button of the page by its words, outside a row or in one. */
export async function button (p, words) {
  const b = await reach(p, 'main', () => there(p, area_(p, 'main'), words, 'words')[0]?.[1])
  if (!b) throw new NotReached(`the page has no button ${words}`)
  await p.click(middle(b))
}
/** Whether these words are anywhere on the page. */
export const onPage = async (p, words) => !!await reach(p, 'main', () => there(p, area_(p, 'main'), words, 'words')[0]?.[1])
/** A switch put on or off with a click, if it isn't already. */
export async function turn (p, label, on) {
  if (await isOn(p, label) !== on) { await press(p, label); await p.wait(async () => await isOn(p, label) === on, 1500) }
  return await isOn(p, label) === on
}
/** A slider clicked as near to `want` as the mouse gets. Answers what it stands at then. */
export async function slide (p, label, want) {
  const b = await seen(p, label), ends = there(p, b, /^-?[\d.]+ to -?[\d.]+$/, 'words')[0]?.[0].split(' to ').map(Number), at = works(p, b)[0]?.[1]
  if (!ends || !at) throw new NotReached(`${label} is no slider: ${there(p, b, /./).map(a => a[0]).join(', ')}`)
  const was = parseFloat(await valueOf(p, label))
  // The last pixel is the end of it already.
  await p.click([at[0] + 1 + (at[2] - 3) * (want - ends[0]) / (ends[1] - ends[0]), at[1] + at[3] / 2])
  // The window may be drawn anew at another size first.
  await p.wait(async () => parseFloat(await valueOf(p, label)) !== was, 2500)
  await sleep(500)
  return parseFloat(await valueOf(p, label))
}
/** Typed into a row's box, and left with Tab. */
export async function write (p, label, words) {
  await press(p, label)
  await p.key('Ctrl+A')
  await p.act(`type ${words}`)
  await p.key('Tab')
}
/** The words of the page that are in view now. A long text, as the log, has its own: `text ...`. */
export const text = p => there(p, area_(p, 'main'), /./, 'words').map(a => a[0]).join('\n')
/** Shut by its own cross. */
export async function shutSettings (p) {
  const cross = there(p, win(p), 'close')[0]
  if (!cross) throw new NotReached('Settings has no cross')
  await p.click(middle(cross[1]))
  return p.wait(() => !up(p), 3000)
}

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
