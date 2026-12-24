// The fake app (testing/fake-host) with today's main process taken out of the
// pages' way: files, settings, calls, the game log and what a page saves all go
// to the native side (host/, one process a start). Left to today's code are the
// parts the native app draws or presses itself: hotkeys, focus, the mouse over
// the dock, the loot filter's files, and the test's own stand-ins.
//
// build.mjs puts it where the specs look for the fake app, so they run as they are.
import fs from 'fs'
import path from 'path'
import { spawn, type ChildProcessWithoutNullStreams } from 'child_process'
import { EventEmitter } from 'events'
import type { IncomingMessage, ServerResponse } from 'http'
import { WebSocketServer } from 'ws'
import { eventPipe, httpRoutes, server } from '../../../../main/src/server'
import { runWokeHandler } from '../../../../main/src/woke'
import { activeGame } from '../../../../main/src/woke/game'
import { shellCalls, site } from 'electron'
import { game, startFakeApp as startToday, type FakeApp, type FakeAppOptions } from '../../../../testing/fake-host/app'

export { game }

const HOST = process.env.WOKE_NATIVE_HOST!
const PAGE = process.env.WOKE_NATIVE_PAGE!
const MODEL = process.env.WOKE_NATIVE_MODEL!
const RECORD = process.env.WOKE_NATIVE_RECORD
const SHIM = process.env.WOKE_NATIVE_SHIM !== '0'

// Not for the pages crate: the native loot filter and setup window have these,
// and the fake app answers them with what a spec sets.
const today = (op: string) => op.startsWith('filter-') || /^(setup-prefs|setup-prefs-set|setup-game-logs|setup-finish|draw-mode|game)$/.test(op)
// Sent by today's code for what the native side now does.
const doubled = new Set(['MAIN->CLIENT::game-log', 'MAIN->CLIENT::game-log-opened', 'MAIN->CLIENT::config-changed', 'MAIN->CLIENT::config-flush', 'MAIN->CLIENT::log-entry'])
const doubledTopics = new Set(['personal', 'stash-reader', 'character-sync', 'trade-history', 'poe2-stash', 'trade-allowance', 'essence-scan', 'runeshape-scan', 'tree-overlay', 'atlas-overlay'])

const heard = new EventEmitter()
heard.setMaxListeners(0)
const wss = new WebSocketServer({ noServer: true })
const toPage = (text: string) => { for (const c of wss.clients) c.send(text) }

const byteText = (b: Uint8Array) => Buffer.from(b).toString('latin1')
const record = (what: object) => { if (RECORD) fs.appendFileSync(RECORD, JSON.stringify(what) + '\n') }

class Native {
  private readonly proc: ChildProcessWithoutNullStreams
  private rest = ''
  private readonly waiting = new Map<number, (a: any) => void>() // eslint-disable-line @typescript-eslint/no-explicit-any
  private count = 0
  private flushes: Array<() => void> = []
  script = ''
  readonly ready: Promise<void>
  private readonly asked = new Map<number, { op: string, at: number }>()

  constructor (readonly app: FakeApp) {
    this.proc = spawn(HOST, [], { stdio: 'pipe' })
    this.proc.stdin.on('error', () => {})
    this.proc.stderr.on('data', (d: Buffer) => { process.stderr.write(`[native] ${d.toString()}`); record({ stderr: d.toString() }) })
    let ready = () => {}
    this.ready = new Promise(resolve => { ready = resolve })
    this.proc.on('exit', (code) => { if (code) record({ died: code }); ready(); this.flushes.forEach(f => { f() }) })
    this.proc.stdout.setEncoding('utf8')
    this.proc.stdout.on('data', (d: string) => {
      const lines = (this.rest + d).split('\n')
      this.rest = lines.pop()!
      for (const l of lines) {
        const m = JSON.parse(l)
        if (m.ready) { this.script = m.script; ready() } else this.hear(m)
      }
    })
    this.tell({ kept: app.opts.userData, page: PAGE, model: MODEL, poe2: activeGame() === 'poe2', key: 'Shift + Space' })
    this.world(true)
  }

  tell (m: object) { if (this.proc.stdin.writable) this.proc.stdin.write(JSON.stringify(m) + '\n') }

  private screen: string | null = null
  world (first = false) {
    const b = game.bounds
    const fresh = first || this.screen !== game.screenFile
    this.screen = game.screenFile
    this.tell({ world: { x: b.x, y: b.y, w: b.width, h: b.height, focused: game.focused, cx: game.cursor.x, cy: game.cursor.y, screen: fresh ? game.screenFile : undefined } })
  }

  words (text: string) {
    const m = /^\{"name":"CLIENT->MAIN::woke-request"/.test(text) ? JSON.parse(text) : null
    if (m) this.asked.set(m.payload.id, { op: m.payload.op, at: performance.now() })
    this.tell({ hear: text })
  }

  ask (req: object): Promise<any> { // eslint-disable-line @typescript-eslint/no-explicit-any
    const id = ++this.count
    return new Promise(resolve => { this.waiting.set(id, resolve); this.tell({ ask: { id, ...req } }) })
  }

  async flush () {
    if (this.proc.exitCode != null) return
    await new Promise<void>(resolve => { this.flushes.push(resolve); this.tell({ flush: true }) })
  }

  async quit () {
    await this.flush()
    this.proc.stdin.end()
  }

  private hear (m: any) { // eslint-disable-line @typescript-eslint/no-explicit-any
    if (m.say != null) {
      const r = /^\{"name":"MAIN->CLIENT::woke-response","payload":\{"id":(\d+),"ok":(true|false)/.exec(m.say)
      if (r) {
        const asked = this.asked.get(+r[1])
        this.asked.delete(+r[1])
        if (asked) record({ op: asked.op, game: activeGame(), ok: r[2] === 'true', ms: Math.round(performance.now() - asked.at), ...(r[2] === 'false' ? { error: JSON.parse(m.say).payload.error } : {}) })
      }
      toPage(m.say)
    } else if (m.answer) {
      this.waiting.get(m.answer.id)?.(m.answer)
      this.waiting.delete(m.answer.id)
    } else if (m.request) {
      const r = m.request
      this.tell({ reply: { id: r.id, ...reply(this.app, r) } })
    } else if (m.shell) {
      shellCalls.push(m.shell)
    } else if (m.copy != null) {
      game.clipboard = m.copy
    } else if ('flushed' in m) {
      for (const op of m.missing) record({ missing: op, game: activeGame() })
      this.flushes.splice(0).forEach(f => { f() })
    } else if (m.log) {
      this.app.logLines.push(m.log)
    } else if (m.said) {
      record({ said: m.said, game: activeGame() })
    }
  }
}

// What the sites answer: the recorded pages for what a page asks through the
// app, the spec's own pathofexile.com for what the app itself asks.
function reply (app: FakeApp, r: { signed: boolean, method: string, host: string, path: string, body: string | null }): object {
  const url = `https://${r.host}${r.path}`
  const latest = r.host === 'api.github.com' && /\/releases/.test(r.path)
  if (latest) {
    const release = { tag_name: 'v9.9.9', html_url: 'https://github.com/guybnd/woke-poe-trade/releases/tag/v9.9.9', draft: false, prerelease: false, body: '' }
    return { status: 200, headers: { 'content-type': 'application/json' }, body: JSON.stringify(/latest/.test(r.path) ? release : [release]) }
  }
  if (r.signed || !['www.pathofexile.com', 'poe.ninja', 'api.poeplanner.com'].includes(r.host)) {
    const a = site.reply?.(url, r.body ?? undefined) ?? null
    if (!a) return { error: 'No network in the fake app' }
    site.requests.push(url)
    return { status: a.status, headers: a.headers ?? {}, body: typeof a.body === 'string' ? byteText(Buffer.from(a.body)) : byteText(a.body) }
  }
  const target = `${r.host}${r.path}`.split('?')[0]
  const base = path.join(app.opts.httpFixtures, ...target.split('/').map(decodeURIComponent))
  const any = path.join(path.dirname(base), '_any')
  const method = r.method.toLowerCase()
  const file = [`${base}.${method}.json`, `${base}.json`, `${any}.${method}.json`, `${any}.json`].find(f => fs.existsSync(f))
  app.requests.push({ method: r.method, url: `${r.host}${r.path}`, body: r.body ?? '', mocked: Boolean(file) })
  if (!file) return { status: 404, headers: { 'content-type': 'application/json' }, body: JSON.stringify({ error: { message: `No recorded response for ${r.method} ${target}` } }) }
  return {
    status: 200,
    headers: { 'content-type': 'application/json', ...(target.includes('/api/trade') ? { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' } : {}) },
    body: byteText(fs.readFileSync(file))
  }
}

// WebView2's message channel, over a socket. A page has one shim, so one line.
// The page draws its icon row beside what it tells the app of it: specs look at
// the row, and the harness holds the two together (`toldIcons`).
const CHANNEL = `(() => {
  window.__wokePageDock = true
  const ws = new WebSocket('ws://' + location.host + '/native')
  const to = [], late = []
  ws.onmessage = e => { for (const f of to) f({ data: e.data }) }
  ws.onopen = () => { for (const m of late.splice(0)) ws.send(m) }
  window.chrome = Object.assign(window.chrome ?? {}, { webview: {
    postMessage: m => { ws.readyState === 1 ? ws.send(m) : late.push(m) },
    addEventListener: (_, f) => { to.push(f) }
  } })
})();
`

// WOKE_HIDDEN=1: as a page in a hidden window has it (measured in Chromium): no
// frames, repeating timers once a second at most, and nothing comes into view.
const HIDDEN = `(() => {
  for (const [k, v] of [['hidden', true], ['visibilityState', 'hidden']]) Object.defineProperty(document, k, { get: () => v })
  window.requestAnimationFrame = () => 0
  const every = window.setInterval
  window.setInterval = (f, ms, ...a) => every(f, Math.max(1000, ms ?? 0), ...a)
  window.IntersectionObserver = class { observe () {} unobserve () {} disconnect () {} takeRecords () { return [] } }
})();
`

export async function startFakeApp (opts: FakeAppOptions): Promise<FakeApp> {
  if (!HOST) throw new Error('Start this through run.sh')
  // Before today's parts take hold of them.
  let app: FakeApp | null = null
  let native: Native | null = null
  let every = 0
  let clock: NodeJS.Timeout | undefined
  let saves = 0
  eventPipe.onEventAnyClient = ((name: string, cb: (p: unknown) => void) => {
    // The first to listen is the fake app's own record; the store must not save too.
    if (name === 'CLIENT->MAIN::save-config' && saves++) return
    if (name === 'CLIENT->MAIN::woke-request' && saves > 0 && heard.listenerCount(name)) return
    heard.on(name, cb)
  }) as typeof eventPipe.onEventAnyClient
  eventPipe.sendEventTo = ((_: string, event: { name: string, payload: any }) => { // eslint-disable-line @typescript-eslint/no-explicit-any
    if (doubled.has(event.name) || event.name === 'MAIN->CLIENT::woke-event' && doubledTopics.has(event.payload?.topic)) return
    toPage(JSON.stringify(event))
  }) as typeof eventPipe.sendEventTo

  app = await startToday(opts)
  const fake = app
  httpRoutes.removeAllListeners('request')
  server.removeAllListeners('upgrade')

  const start = async () => {
    await native?.quit()
    native = new Native(fake)
    await native.ready
  }
  httpRoutes.on('request', (req: IncomingMessage, res: ServerResponse) => {
    const chunks: Buffer[] = []
    req.on('data', (c: Buffer) => { chunks.push(c) })
    req.on('end', () => { void answer(req, Buffer.concat(chunks), res) })
  })
  async function answer (req: IncomingMessage, body: Buffer, res: ServerResponse) {
    const bare = req.url!.split('?')[0]
    // Every load is a start of the app.
    if (bare === '/index.html' || bare === '/') await start()
    const a = await native!.ask({ method: req.method, path: req.url, headers: req.headers, body: byteText(body) })
    for (const h of a.headers as string[]) res.setHeader(h.slice(0, h.indexOf(':')), h.slice(h.indexOf(':') + 1).trim())
    let out = Buffer.from(a.body, 'latin1')
    if (SHIM && (bare === '/index.html' || bare === '/')) {
      // Today's app takes Escape before the page hears it, and so does the page
      // script; the fake app doesn't, and specs close menus with it.
      const script = (process.env.WOKE_HIDDEN ? HIDDEN : '') + CHANNEL + native!.script.replace("code === 'Escape' || code === 'Ctrl + W' || ", '').replace("'wss://woke.invalid/events'", "'ws://' + location.host + '/events'")
      out = Buffer.from(out.toString('utf8').replace(/<head[^>]*>/, h => `${h}<script>${script.replaceAll('</script', '<\\/script')}</script>`))
    }
    res.statusCode = a.status
    res.end(out)
  }
  server.on('upgrade', (req, socket, head) => {
    wss.handleUpgrade(req, socket, head, (ws) => {
      if (!SHIM) native!.tell({ hear: '!{"line":true}' })
      ws.on('message', (bytes) => {
        const text = bytes.toString('utf8')
        if (text[0] === '!') { native!.tell({ hear: text }); return }
        const event = JSON.parse(text)
        const { name, payload } = event
        if (name === 'CLIENT->MAIN::woke-request' && today(payload.op)) {
          heard.emit(name, payload)
          runWokeHandler(payload.op, payload.args)
            .then(data => ({ ok: true, data }), e => ({ ok: false, error: e instanceof Error ? e.message : String(e) }))
            .then(r => { toPage(JSON.stringify({ name: 'MAIN->CLIENT::woke-response', payload: { id: payload.id, ...r } })) })
          return
        }
        // The app's clock (dock/src/play/view.rs): it runs the page's while one is asked for.
        if (name === 'OVERLAY->MAIN::woke-dock' && !payload.kind && payload.every !== every) {
          every = payload.every
          clearInterval(clock)
          if (every >= 100) clock = setInterval(() => { toPage('{"name":"MAIN->OVERLAY::woke-dock","payload":{"do":"tick"}}') }, every)
        }
        if (name === 'CLIENT->MAIN::update-host-config') {
          // The fake game's log, under the game's own folder name.
          let log = fake.clientLogPath
          if (activeGame() === 'poe2') {
            const own = path.join(opts.userData, 'Path of Exile 2')
            if (!fs.existsSync(own)) fs.symlinkSync(path.join(opts.userData, 'Path of Exile'), own)
            log = log.replace(path.join(opts.userData, 'Path of Exile'), own)
          }
          native!.tell({ hear: JSON.stringify({ name, payload: { ...payload, clientLog: log } }) })
        } else native!.words(text)
        heard.emit(name, payload)
      })
    })
  })

  const wrap = <K extends 'moveMouse' | 'pressMouse' | 'releaseMouse' | 'dragMouse' | 'showScreen' | 'focusGame' | 'pressKey'>(name: K, after: (...a: unknown[]) => void) => {
    const was = (fake[name] as (...a: unknown[]) => void).bind(fake)
    ;(fake as any)[name] = (...a: unknown[]) => { was(...a); after(...a) } // eslint-disable-line @typescript-eslint/no-explicit-any
  }
  const input = (kind: string, button: unknown = 1) => { native?.tell({ input: { kind, x: game.cursor.x, y: game.cursor.y, button } }) }
  wrap('moveMouse', () => { input('move') })
  wrap('pressMouse', (_x, _y, button) => { input('down', button) })
  wrap('releaseMouse', button => { input('up', button) })
  wrap('pressKey', key => { input(key === 'Escape' ? 'esc' : 'key') })
  for (const n of ['dragMouse', 'showScreen', 'focusGame'] as const) wrap(n, () => { native?.world() })
  const write = fake.writeConfig.bind(fake)
  fake.writeConfig = async (config) => { await native?.flush(); await write(config) }
  // A new start forgets prices; the files go as today.
  const out = fake.signOut.bind(fake)
  fake.signOut = async () => { await native?.flush(); await out() }
  process.on('exit', () => { clearInterval(clock); native?.tell({ flush: true }) })
  return fake
}
