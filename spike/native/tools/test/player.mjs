// A player over the stand-in game: `press.exe ... drive` does the keys and clicks, and
// the app says itself where its windows are. Starts through ctx.start, as all do.
import fs from 'node:fs'
import net from 'node:net'
import path from 'node:path'
import { Picture } from './png.mjs'
import { Halt, NotReached, Shut } from './runner.mjs'
import { OPEN, TEST, hostRules, inside, real } from './safe.mjs'
import { sleep } from './session.mjs'

const free = () => new Promise((resolve, reject) => { const s = net.createServer(); s.on('error', reject); s.listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => resolve(port)) }) })

/**
 * @param {object} o  `run`: the list's name; `title`: the stand-in's; `also`: other titles the app waits for;
 *   `change`: the settings; `saved`: true for the answers of testing/fixtures in place of none, or a function
 *   that is given a copy of them (its folder and the game) to change; `before`: is given the app's folder before the
 *   start, and the made-up user's; `up`: the line that says it's up, if not `ready`; `prefs`: the app's own switches, for `desktop`; `flags`, `keys`: the app's; `page`: true starts the page of today's app with the app and keeps it, for parts that ask it; for a player it comes only for a site in a tool.
 *   `takes`: hotkeys another program has before the app starts, as 'Ctrl+Alt+J'.
 *   `sites`: real sites the tools' page may reach, only with --live; those of a part (`ctx.sites`) come on top.
 *   `kept` and `user` are only for `again`: the folders of the start before.
 * The runs of OPEN (safe.mjs) get `--test`, a made-up user's folder beside the app's, and no title for the app
 * where a player's own start has none: the stand-in has the game's then, unless `title` says otherwise.
 */
export async function player (ctx, o) {
  const rules = hostRules([...(o.sites ?? []), ...(ctx.sites ?? [])])
  if (o.sites?.length && !ctx.live) throw new Shut(`it needs ${o.sites.join(', ')}: only with --live`)
  const { run } = o, open = Object.hasOwn(OPEN, run), plain = open && !OPEN[run].title
  const { title = `Path of Exile${ctx.game === 2 ? ' 2' : ''}`, also = [], change, saved = false, before = () => {}, page = false, flags = [], keys = [], takes = [], env = {}, up = 'ready', prefs = {}, kept = ctx.folder(ctx.name) } = o
  const user = o.user ?? (open ? ctx.folder(`${ctx.name}-user`) : path.join(kept, 'user'))
  if (open && !saved) throw new Error(`"${run}" starts with \`saved\`: nothing of it asks the internet`)
  const shots = path.join(kept, 'shots'), items = path.join(kept, 'items'), web = path.join(kept, 'web'), port = await free()
  if (!o.kept) {
    fs.mkdirSync(shots); fs.mkdirSync(items)
    // It takes over what the made-up user has, only into a folder with nothing in it.
    if (run !== 'import') ctx.settings(kept, ctx.game, change)
    if (run === 'desktop') fs.writeFileSync(path.join(kept, 'apt-data/woke-app.json'), JSON.stringify({ wizardShown: true, game: `poe${ctx.game}`, ...prefs }))
  }
  if (typeof saved === 'function') {
    if (!o.kept) copyAnswers(path.join(ctx.repo, 'testing/fixtures'), web)
    saved(web, ctx.game)
  }
  if (open) ctx.put(user, () => before(kept, user)); else before(kept, user)
  // Both ways: on GitHub's machines the variable of Microsoft's own reached no browser. The app's stands in place of what it has.
  const web2 = `--remote-debugging-port=${port} --host-resolver-rules="${rules}"`, noCard = /^const NO_CARD: &str = "([^"]+)";/m.exec(fs.readFileSync(path.join(ctx.native, 'crates/web/src/loader.rs'), 'utf8'))[1]
  const s = ctx.start({
    run, kept, user, program: ctx.tool('examples/press'),
    app: ['--log', '--quits', ...(open ? [TEST] : []), ...(saved ? [] : ['--offline']), ...(plain ? [] : ['--title', [title, ...also].join('|')]), ...flags, ...keys.flatMap(k => ['--key', k])],
    args: app => [title, items, shots, 'drive', '1000', '--', ...app],
    env: {
      WOKE_CLICKS: '1', ...(takes.length ? { PRESS_TAKE: takes.join() } : {}), ...(saved ? { WOKE_SAVED_WEB: saved === true ? path.join(ctx.repo, 'testing/fixtures') : web } : {}),
      // No site of the internet is asked but those the part named: only this PC answers.
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: web2, WOKE_WEB_FLAGS: `${noCard} ${web2}`, ...(page ? { WOKE_BROWSER: 'loaded' } : {}), ...env
    }
  })
  ctx.opened(s)
  const p = new Player(s, port, shots, ctx)
  s.player = p
  /** Lines the game writes to its log. */
  s.lines = (...said) => ctx.logged(s.kept, ctx.game, said)
  s.quit = async () => await p.act('end') === 'true'
  // What was put there for the first start isn't put there again.
  s.redo = (opened, more = {}) => player({ ...ctx, opened }, { ...o, before: undefined, ...more, kept, user })
  const said = await s.until(l => (l === null ? 'ended' : l === `  app: ${up}` ? 'up' : undefined))
  if (said === 'ended') throw new Error('the app ended before it was ready')
  await p.wait(async () => await p.front(), 5000)
  if (page) await p.look()
  await sleep(page ? 2500 : 700)
  return s
}
/** What the app is answered in place of the internet, to be changed: every folder of testing/fixtures that crates/net/src/saved.rs reads. */
function copyAnswers (from, to) { for (const d of ['http', 'native', 'poe2-trade2', 'poe2-ninja', 'ninja-history']) fs.cpSync(path.join(from, d), path.join(to, d), { recursive: true }) }

/** The way to start the app for an area: `open: start(ctx => ({ run, title, ... }))`, as `player` takes them. */
export const start = o => ctx => player(ctx, o(ctx))
/**
 * A part over a `player`. `run(p, finds, ctx, s)` checks; what it left open is shut after it, and what can't be
 * shut gives the next part a start of its own. `ctx.again(more)` has the app quit and starts it on the same folder; with `crash: true` it's killed.
 * `started` is given the new start at once, before the app is up: to end it half way.
 */
export const part = (id, seconds, shows, not, run, more = {}) => ({
  id, limit: seconds * 1000, proves: { shows, not }, ...more,
  run: async (s, finds, ctx) => {
    let now = s, errors = s.player.errors.length
    const all = []
    const again = async more => { all.push(...now.player.errors.slice(errors)); now = await ctx.again(more); errors = 0; return now.player }
    await run(s.player, finds, { ...ctx, again }, s)
    all.push(...now.player.errors.slice(errors))
    // A start that never asked the page can't say this.
    if (now.player.asked) finds.check('the page threw no error', !all.length, all.join('; '))
    return now.player.tidy()
  }
})

export class Player {
  errors = []; /** The tools' page was reached. */ asked = false; #ws = null; #id = 0; #asks = new Map(); #where = {}; #from = 0; #scrolled = -Infinity
  constructor (session, port, shots, ctx) {
    Object.assign(this, { session, port, shots, ctx })
    this.mark()
    session.until(l => {
      const m = l && /^ {2}app: (dock|overlay|setup) where (\{.*\})$/.exec(l)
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
    // A list glides for up to 200 ms after it was scrolled, and a press stops it where it is: another row than meant.
    if (['click', 'right', 'drag'].includes(word)) { const left = this.#scrolled + 230 - performance.now(); if (left > 0) await sleep(Math.ceil(left) + 1) }
    try { return await this.#did(line, word) } finally { if (word === 'wheel' || /^key (.*\+)?Page(Up|Down)$/.test(line)) this.#scrolled = performance.now() }
  }
  async #did (line, word) {
    const did = this.session.until(l => (l === null ? 'gone' : l.startsWith(`did ${word} `) || l === `did ${word}` ? l.slice(5 + word.length) : undefined))
    this.session.send(line)
    const told = await did
    if (told === 'gone') throw new Error(`the test program ended at "${line}"`)
    if (told.startsWith('?? ')) throw new Error(`press knows no key for "${told.slice(3)}"`)
    if (told === '?') throw new NotReached(`press doesn't know "${word}": it's from another build`)
    return told
  }
  /**
   * The folder the app saves its loot filters to, by its own word. The first save of a part comes after this:
   * any other than the made-up game's ends the whole run.
   */
  async filters (mine) {
    const at = await this.wait(() => this.session.filters, 10000)
    if (!at) throw new Halt("the app didn't say where it saves loot filters, so none is saved.")
    if (!inside(this.session.user, at) || real(at) !== real(mine)) throw new Halt("the app would save loot filters in another folder than the made-up game's.")
    return at
  }
  /** What the game copies from now on: an item's text, by its file's name under testing/fixtures. */
  item (name) {
    const file = path.join(this.ctx.repo, 'testing/fixtures', name)
    if (!fs.existsSync(file)) throw new Error(`no item ${name} in testing/fixtures`)
    return this.act(`item ${file}`)
  }
  /** Another program has this hotkey from now on, till `give`. */
  async take (keys) { const told = await this.act(`take ${keys}`); if (told !== 'true') throw new NotReached(`${keys} can't be taken: ${told}`) }
  give () { return this.act('give') }
  key (k) { return this.act(`key ${k}`) }
  async click ([x, y]) { await this.act(`click ${Math.round(x)} ${Math.round(y)}`) }
  async front () { return await this.act('front') === 'true' }
  /** Another window has the keyboard. Between two of them nobody does for a moment, and what is typed then is lost. */
  async handed () { return await this.act('front') === 'false' }
  got () { return this.act('got') }
  /** The app dies as of a memory fault. In a run without a title its first process starts it again. */
  crash () { return this.act('crash') }
  /** The player starts it once more: `ended after 300 ms`, or `still runs` after 5 s, and is ended. */
  second () { return this.act('second') }
  /** Lines of the app since `mark()`. */
  mark () { this.#from = this.session.log.length; return this }
  /** The same lines, without the time in front of each. */
  since () { return this.session.log.slice(this.#from).map(l => l.replace(/^ *\d+\.\d\d  /, '')) }
  /**
   * Whether the app logged this since then, anywhere in a line: many begin with who says it (`tools: `).
   * A single word is the line's beginning, so `ready` isn't found in the middle of another.
   */
  said (part) {
    const word = !/\W/.test(part)
    return this.since().some(l => { const i = l.indexOf('app: '), said = l.slice(i + 5); return i >= 0 && (word ? said.startsWith(part) : said.includes(part)) })
  }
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
    this.asked = true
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

  // ---- the overlay ----
  async overlay (on) {
    // Looked at twice: a click that shuts the overlay takes a moment to bring the game back.
    if (await this.front() === !on) { await sleep(120); if (await this.front() === !on) return true }
    // And it may be on its way there: the key would turn it back.
    else if (await this.wait(async () => await this.front() === !on, 300, 50)) return true
    await this.key('Shift+Space')
    return this.wait(async () => await this.front() === !on, 3000)
  }
  /** Areas and words of the dock over the game, of the overlay, or of first setup's own window (`setup`): `[name, [x, y, w, h]]`. */
  places (of, kind = 'areas') { return this.#where[of]?.[kind] ?? [] }
  place (of, name, kind = 'areas') { return this.places(of, kind).find(a => a[0] === name)?.[1] ?? null }
  /** The place of a name within another box: the Undo of one note where several are up. */
  inside (of, box, name) { return this.places(of).find(a => { const [x, y] = middle(a[1]); return a[0] === name && x >= box[0] && x < box[0] + box[2] && y >= box[1] && y < box[1] + box[3] })?.[1] ?? null }
  /** Waits for a named place and answers where it is, or null. */
  async at (of, name, ms = 3000) { return await this.wait(() => this.place(of, name), ms) || null }
  /** Whether a place is gone. Only of one that was seen: a name spelt wrong is gone too. */
  async gone (of, name, ms = 3000) { return await this.wait(() => !this.place(of, name), ms) === true }
  /** A click on a named place. */
  async tap (of, name, ms = 3000) {
    const b = await this.at(of, name, ms)
    if (!b) throw new NotReached(`no "${name}" in "${of} where": ${this.places(of).map(a => a[0]).slice(0, 60).join(', ') || 'nothing is'}`)
    await this.click(middle(b))
    return b
  }
  /**
   * The windows that are up, the lowest first: `{ name, box, cross }`. A window tells of itself and then of what is in it, so its
   * cross is the next one, in the right end of its bar. Not the first within its box: that may be the cross of one it lies over.
   * All tools' own row of a tool goes by the same name and has no cross; a tool's gear is a `settings` too.
   */
  windows () {
    const all = this.places('overlay')
    return all.flatMap(([name, box], i) => {
      if (!/^(woke-.*|settings|item-check|loot-filter)$/.test(name) || box[2] < 200) return []
      const cross = all.slice(i + 1).find(([n, b]) => { const [x, y] = middle(b); return n === 'close' && x < box[0] + box[2] && x > box[0] + box[2] - 100 && y >= box[1] && y < box[1] + 100 })?.[1]
      return cross ? [{ name, box, cross }] : []
    })
  }
  /** The tools whose windows are up, the lowest first. The loot filter isn't one of them. */
  tools () { return this.windows().map(w => w.name).filter(n => n !== 'loot-filter') }
  /** All tools' icon on the bar, by where it is on a new player's. */
  async allTools () {
    const z = this.ctx.screen.dpi / 144
    await this.click([27 * z, 270 * z])
    await sleep(450)
  }
  /** Shuts what is open, by its cross. */
  async tidy () {
    await this.act('move 5 5')
    for (const k of ['Alt', 'Ctrl', 'Shift']) await this.act(`up ${k}`)
    await this.overlay(true)
    await sleep(300)
    for (let i = 0, before = '', stuck = 0; i < 12 && this.tools().length; i++) {
      // The one in front first, and another when that didn't help. The loot filter stays, unless it lies over the cross.
      const all = this.windows(), tools = all.filter(w => w.name !== 'loot-filter').reverse(), now = all.map(w => w.name).join()
      stuck = now === before ? stuck + 1 : 0
      before = now
      const one = tools[stuck % tools.length], [x, y] = middle(one.cross)
      const over = all.slice(all.indexOf(one) + 1).findLast(({ box: b }) => x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3])
      await this.click(middle((over ?? one).cross))
      await this.act('move 5 5')
      await sleep(250)
      if (i === 5) await this.key('Escape')
      await this.overlay(true)
    }
    const left = this.tools()
    await this.overlay(false)
    await this.act('move 5 5')
    await this.got()
    return left.length ? `still open: ${left.join(', ')}` : await this.front() ? 'rested' : 'the game is not in front'
  }
}
export const middle = ([x, y, w, h]) => [x + w / 2, y + h / 2]
