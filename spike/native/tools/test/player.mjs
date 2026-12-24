// A player over the stand-in game: `press.exe ... drive` does the keys and clicks, and
// the tools' page is asked by its debug port. Starts through ctx.start, as all do.
import fs from 'node:fs'
import net from 'node:net'
import path from 'node:path'
import { Picture } from './png.mjs'
import { NotReached } from './runner.mjs'
import { sleep } from './session.mjs'

const free = () => new Promise((resolve, reject) => { const s = net.createServer(); s.on('error', reject); s.listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => resolve(port)) }) })

/**
 * @param {object} o  `run`: the list's name; `title`: the stand-in's; `also`: other titles the app waits for;
 *   `change`: the settings; `saved`: answers of testing/fixtures in place of none; `flags`, `keys`: the app's.
 */
export async function player (ctx, { run, title, also = [], change, saved = false, flags = [], keys = [], env = {} }) {
  const kept = ctx.folder(ctx.name), shots = path.join(kept, 'shots'), items = path.join(kept, 'items'), port = await free()
  fs.mkdirSync(shots); fs.mkdirSync(items)
  ctx.settings(kept, ctx.game, change)
  const s = ctx.start({
    run, kept, program: ctx.tool('examples/press'),
    app: ['--log', ...(saved ? [] : ['--offline']), '--title', [title, ...also].join('|'), ...flags, ...keys.flatMap(k => ['--key', k])],
    args: app => [title, items, shots, 'drive', '1000', '--', ...app],
    env: {
      WOKE_CLICKS: '1', ...(saved ? { WOKE_SAVED_WEB: path.join(ctx.repo, 'testing/fixtures') } : {}),
      // No site of the internet is ever asked: only this PC answers.
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"`, ...env
    }
  })
  ctx.opened(s)
  const p = new Player(s, port, shots, ctx)
  s.player = p
  const up = await s.until(l => (l === null ? 'ended' : l === '  app: ready' ? 'ready' : undefined))
  if (up === 'ended') throw new Error('the app ended before it was ready')
  await p.wait(async () => await p.front(), 5000)
  await p.look()
  // The page draws a tool unseen once: over after that.
  await sleep(2500)
  return s
}

export class Player {
  errors = []; #ws = null; #id = 0; #asks = new Map(); #where = {}; #from = 0
  constructor (session, port, shots, ctx) {
    Object.assign(this, { session, port, shots, ctx })
    session.until(l => {
      const m = l && /^ {2}app: (dock|overlay) where (\{.*\})$/.exec(l)
      if (m) try { this.#where[m[1]] = JSON.parse(m[2]) } catch {}
      return l === null ? null : undefined
    })
  }
  async wait (what, ms = 5000, each = 60) {
    const end = Date.now() + ms
    for (;;) { const v = await what(); if (v || Date.now() > end || this.session.over) return v; await sleep(each) }
  }
  async act (line) {
    const word = line.split(' ')[0]
    const did = this.session.until(l => (l === null ? 'gone' : l.startsWith(`did ${word} `) || l === `did ${word}` ? l.slice(5 + word.length) : undefined))
    this.session.send(line)
    const told = await did
    if (told === 'gone') throw new Error(`the test program ended at "${line}"`)
    if (told === '?') throw new NotReached(`press doesn't know "${word}": it's from another build`)
    return told
  }
  key (k) { return this.act(`key ${k}`) }
  async click ([x, y]) { await this.act(`click ${Math.round(x)} ${Math.round(y)}`) }
  async front () { return await this.act('front') === 'true' }
  got () { return this.act('got') }
  /** Lines of the app since `mark()`. */
  mark () { this.#from = this.session.log.length; return this }
  said (part) { return this.session.log.slice(this.#from).some(l => l.includes(`app: ${part}`)) }
  async shot (name) {
    const file = `${this.ctx.name}-${name}`.replace(/[^\w-]/g, '_')
    // It begins at the corner of the stand-in's window: what is measured in it needs that at the screen's.
    const at = await this.act(`shot ${file}`)
    if (at !== '0 0') throw new NotReached(at === 'none' ? `no picture ${name} to measure: ${this.session.log.findLast(l => l.includes(`no picture ${file}.png: `))?.split('.png: ')[1] ?? 'no reason'}` : `the stand-in is at ${at}, not in the screen's corner`)
    return Picture.read(path.join(this.shots, `${file}.png`))
  }
  /** One to look at only. Why there's none is in the results. */
  async keep (name) { await this.act(`shot ${`${this.ctx.name}-${name}`.replace(/[^\w-]/g, '_')}`) }

  // ---- the page ----
  async pages () { return await (await fetch(`http://127.0.0.1:${this.port}/json`)).json() }
  async look () {
    const t = await this.wait(async () => { try { return (await this.pages()).find(t => t.type === 'page' && t.url.includes('woke.invalid')) } catch { return null } }, 30000, 300)
    if (!t) throw new Error("the tools' page never came up")
    this.#ws?.close()
    const ws = this.#ws = new WebSocket(t.webSocketDebuggerUrl)
    await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new Error("the tools' page can't be asked")) })
    const gone = () => { for (const f of this.#asks.values()) f({}); this.#asks.clear() }
    ws.onclose = gone
    ws.onmessage = m => {
      const d = JSON.parse(m.data)
      if (d.id) { this.#asks.get(d.id)?.(d.result ?? {}); this.#asks.delete(d.id) } else if (d.method === 'Runtime.exceptionThrown') this.errors.push((d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text).slice(0, 300))
    }
    this.#tell('Runtime.enable')
  }
  #tell (method, params = {}) {
    return new Promise(resolve => { if (this.#ws?.readyState !== 1) return resolve({}); this.#asks.set(++this.#id, resolve); this.#ws.send(JSON.stringify({ id: this.#id, method, params })) })
  }
  async js (code) {
    const r = await this.#tell('Runtime.evaluate', { expression: code, returnByValue: true, awaitPromise: true })
    if (r.exceptionDetails) throw new Error(`the page: ${(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text).slice(0, 300)}`)
    return r.result?.value
  }
  /** `[x, y, w, h]` in real pixels of the first element that shows, or null. `inside`: a tool's type. */
  box (selector, inside = null, words = null) {
    return this.js(`(() => {
      if (document.visibilityState !== 'visible') return null
      const top = ${inside ? `document.querySelector('#overlay-window > [data-wm-type="${inside}"]')` : 'document'}
      for (const e of top?.querySelectorAll(${JSON.stringify(selector)}) ?? []) {
        const r = e.getBoundingClientRect(), z = devicePixelRatio
        if (r.width < 1 || r.height < 1 || getComputedStyle(e).visibility === 'hidden') continue
        if (${JSON.stringify(words)} !== null && !e.textContent.includes(${JSON.stringify(words)})) continue
        return [r.x * z, r.y * z, r.width * z, r.height * z].map(Math.round)
      }
      return null })()`)
  }
  async press (selector, inside, words) {
    const b = await this.wait(() => this.box(selector, inside, words), 3000)
    if (!b) throw new NotReached(`${words ?? selector} isn't on the page`)
    await this.click(middle(b))
    return b
  }

  // ---- the overlay ----
  async overlay (on) {
    if (await this.front() === !on) return true
    await this.key('Shift+Space')
    return this.wait(async () => await this.front() === !on, 3000)
  }
  /** Areas and words of the dock over the game, or of the overlay: `[name, [x, y, w, h]]`. */
  places (of, kind = 'areas') { return this.#where[of]?.[kind] ?? [] }
  place (of, name, kind = 'areas') { return this.places(of, kind).find(a => a[0] === name)?.[1] ?? null }
  tools () { return this.js(`document.visibilityState !== 'visible' ? [] : [...document.querySelectorAll('#overlay-window > [data-wm-type]')].filter(e => getComputedStyle(e).display !== 'none' && [...e.querySelectorAll('*')].some(x => { const r = x.getBoundingClientRect(); return r.width > 90 && r.height > 18 })).map(e => e.dataset.wmType)`) }
  async shows (type) { return (await this.tools() ?? []).includes(type) }
  /** All tools' icon on the bar, by where it is on a new player's. */
  async allTools () {
    const z = this.ctx.screen.dpi / 144
    await this.click([27 * z, 270 * z])
    await sleep(450)
  }
  /** As a player does: All tools, its name, Enter. */
  async open (type, name) {
    await this.overlay(true)
    if (await this.shows(type)) return true
    await this.allTools()
    await this.act(`type ${name}`)
    await sleep(350)
    await this.key('Enter')
    const up = await this.wait(() => this.shows(type), 10000)
    await sleep(500)
    return up
  }
  async must (type, name) { if (!await this.open(type, name)) throw new NotReached(`${name} didn't open`) }
  /** By its title bar, the corner of the page to go to in real pixels. */
  async moveTo (type, x, y) {
    const bar = await this.box('[data-widget-drag]', type)
    if (!bar) throw new NotReached(`${type} has no title bar to drag`)
    const from = [bar[0] + 90, bar[1] + Math.round(bar[3] / 2)]
    await this.act(`drag ${from.join(' ')} ${Math.round(x + 90)} ${Math.round(y + bar[3] / 2)}`)
    await sleep(500)
    return this.box('[data-widget-drag]', type)
  }
  /** Shuts what is open, without a click: setting up, not a test. */
  async tidy () {
    await this.act('move 5 5')
    for (const k of ['Alt', 'Ctrl', 'Shift']) await this.act(`up ${k}`)
    await this.overlay(true)
    await sleep(300)
    for (let i = 0; i < 12 && (await this.tools())?.length; i++) {
      await this.js(`(() => { for (const e of document.querySelectorAll('#overlay-window > [data-wm-type]')) { if (getComputedStyle(e).display === 'none') continue; const b = [...e.querySelectorAll('button')].find(b => /^(close|hide)/i.test(b.title || b.getAttribute('aria-label') || '')); if (b) { b.click(); return } } })()`)
      await sleep(250)
      if (i === 5) await this.key('Escape')
      await this.overlay(true)
    }
    const left = await this.tools()
    await this.overlay(false)
    await this.act('move 5 5')
    await this.got()
    return left?.length ? `still open: ${left.join(', ')}` : await this.front() ? 'rested' : 'the game is not in front'
  }
}
export const middle = ([x, y, w, h]) => [x + w / 2, y + h / 2]
