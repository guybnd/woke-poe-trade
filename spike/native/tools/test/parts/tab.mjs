// Today's page in a browser tab: Edge without a window, with a profile of the run's
// own, let in by the key the app keeps for `--listen`. Only this computer can reach
// the port. The link at the icon by the clock is the player's own browser, so it
// isn't pressed here.
import fs from 'node:fs'
import net from 'node:net'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { Session, sleep } from '../session.mjs'
import { played } from './looks.mjs'

const show = v => JSON.stringify(v)
/** A line of "Log keys": only hotkeys are named. */
const KEYS = /(a key|key \w+) (down|up)/
const LIB = 'woke-regex-library'
const free = () => new Promise((resolve, reject) => { const s = net.createServer(); s.on('error', reject); s.listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => resolve(port)) }) })

function edge () {
  const at = ['ProgramFiles(x86)', 'ProgramFiles', 'LOCALAPPDATA'].filter(v => process.env[v]).map(v => path.join(process.env[v], 'Microsoft/Edge/Application/msedge.exe')).find(f => fs.existsSync(f))
  if (!at) throw new NotReached("Edge isn't where Windows has it")
  return at
}
/** A tab, and every word the app sends it. */
export class Tab {
  heard = []; errors = []; #id = 0; #asks = new Map()
  static async open (ctx, kept, port) {
    const t = new Tab(), debug = await free()
    t.base = `http://127.0.0.1:${port}/`
    t.browser = new Session(ctx.tool('examples/guard'), edge(), ['--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-sync', '--window-size=1600,1000', `--remote-debugging-port=${debug}`, `--user-data-dir=${path.join(kept, 'edge')}`, '--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1', 'about:blank'], process.env, kept)
    try {
      let page = null
      for (let i = 0; i < 60 && !page && !t.browser.over; i++) { try { page = (await (await fetch(`http://127.0.0.1:${debug}/json`)).json()).find(p => p.type === 'page') } catch {} if (!page) await sleep(250) }
      if (!page) throw new NotReached("Edge didn't start")
      t.ws = new WebSocket(page.webSocketDebuggerUrl)
      await new Promise((resolve, reject) => { t.ws.onopen = resolve; t.ws.onerror = () => reject(new NotReached("Edge can't be asked")) })
      t.ws.onclose = () => { for (const f of t.#asks.values()) f({}); t.#asks.clear() }
      t.ws.onmessage = m => {
        const d = JSON.parse(m.data)
        if (d.id) { t.#asks.get(d.id)?.(d.result ?? { error: d.error }); t.#asks.delete(d.id) } else if (d.method === 'Network.webSocketFrameReceived') t.heard.push(d.params.response.payloadData)
        else if (d.method === 'Runtime.exceptionThrown') t.errors.push((d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text).slice(0, 300))
      }
      for (const m of ['Network.enable', 'Runtime.enable', 'Page.enable']) await t.tell(m)
    } catch (e) { await t.shut(); throw e }
    return t
  }
  tell (method, params = {}) { return new Promise(resolve => { if (this.ws.readyState !== 1) return resolve({}); this.#asks.set(++this.#id, resolve); this.ws.send(JSON.stringify({ id: this.#id, method, params })) }) }
  async js (code) {
    const r = await this.tell('Runtime.evaluate', { expression: code, returnByValue: true, awaitPromise: true })
    if (r.exceptionDetails) throw new Error(`the tab: ${(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text).slice(0, 300)}`)
    return r.result?.value
  }
  /** The address, and what the page is once it stands. */
  async go () { await this.tell('Page.navigate', { url: this.base }); for (let i = 0; i < 80; i++) { await sleep(250); if (await this.js('document.readyState === "complete"').catch(() => false)) break } }
  async letIn (key) {
    await this.tell('Network.setCookie', { name: `woke-tab-${new URL(this.base).port}`, value: key, url: this.base, httpOnly: true, sameSite: 'Strict' })
    await this.go()
    for (let i = 0; i < 80 && !await this.js("(document.querySelector('#app')?.childElementCount ?? 0) > 0").catch(() => false); i++) await sleep(250)
  }
  settings () { return this.js("fetch('/config').then(r => r.json()).then(c => JSON.parse(c.contents))") }
  /** The settings with a change, saved as the page saves them: over its own line. */
  save (change) {
    return this.js(`fetch('/config').then(r => r.json()).then(c => new Promise((resolve, reject) => {
      const all = JSON.parse(c.contents); (${change})(all)
      const line = new WebSocket('ws://' + location.host + '/events')
      line.onerror = () => reject(new Error('no line to the app'))
      line.onopen = () => { line.send(JSON.stringify({ name: 'CLIENT->MAIN::save-config', payload: { contents: JSON.stringify(all), isTemporary: false } })); setTimeout(() => { line.close(); resolve(true) }, 500) }
    }))`)
  }
  async shut () { try { await Promise.race([this.tell('Browser.close'), sleep(1500)]) } catch {} try { this.ws?.close() } catch {} await this.browser?.close() }
}

/** The app with its port open to this computer, and a tab in it. */
const withTab = (id, limit, shows, not, run) => ({
  id, limit: limit * 1000, proves: { shows, not },
  async run (s, finds, ctx) {
    const p = s.player, file = path.join(s.kept, 'browser-tab.key')
    if (!await p.wait(() => fs.existsSync(file), 5000)) throw new NotReached('the app kept no key: it never listened')
    const tab = await Tab.open(ctx, s.web, s.port), errors = p.errors.length
    try {
      await run({ p, s, tab, key: fs.readFileSync(file, 'utf8') }, finds, ctx)
      finds.check('neither page threw an error', !tab.errors.length && p.errors.length === errors, [...tab.errors, ...p.errors.slice(errors)].join('; '))
    } finally { await tab.shut() }
    return p.tidy()
  }
})

const list = ctx => `(c => ${ctx.game === 2 ? `c.widgets.find(w => w.wmType === '${LIB}').poe2.entries` : `c.widgets.find(w => w.wmType === '${LIB}').entries`})`
const parts = [
  withTab('app-in-a-browser-tab', 90, "A browser with the app's key loads the page with the player's settings, for the game that runs; without it, only a word on how to open it. What is changed there shows in the app.", "The link at the icon by the clock isn't pressed: it would open the player's own browser. The change is saved as the page does it, not by a click.", async ({ p, s, tab, key }, finds, ctx) => {
    await tab.go()
    finds.check('without the key it only says how to open it', /pick Open in Browser/.test(await tab.js('document.body.innerText') ?? '') && !await tab.js("!!document.querySelector('#app')"))
    const from = Date.now()
    await tab.letIn(key)
    if (!finds.check('with it the page is up', await tab.js("(document.querySelector('#app')?.childElementCount ?? 0) > 0"), `${Date.now() - from} ms`)) return
    const data = await tab.js("performance.getEntriesByType('resource').map(e => e.name).filter(n => n.includes('/data/')).map(n => n.includes('/data/poe2/'))")
    finds.check(`it runs for PoE ${ctx.game}`, data.length > 0 && data.some(Boolean) === (ctx.game === 2), `${data.length} data files, ${data.filter(Boolean).length} of PoE 2's`)
    finds.check("the page can't read its key", await tab.js('document.cookie') === '')
    const names = await tab.js(`fetch('/config').then(r => r.json()).then(c => ${list(ctx)}(JSON.parse(c.contents)).map(e => e.name))`)
    finds.check("it has the player's settings", show(names) === show(['Test 1', 'Test 2', 'Test 3']), show(names))
    await tab.save(`all => { ${list(ctx)}(all)[0].name = 'Named in a tab' }`)
    await p.must(LIB, 'regex library')
    finds.check('a change there shows in the app', await p.wait(() => p.js(`document.querySelector('[data-wm-type="${LIB}"]')?.textContent.includes('Named in a tab')`), 5000, 150))
    await p.keep('changed-in-a-tab')
    finds.check('and it is kept', await p.wait(() => { try { return fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8').includes('Named in a tab') } catch { return false } }, 5000, 150))
  }),
  withTab('app-in-a-browser-tab/log-keys', 90, "With Log keys on, no key typed in another program reaches a tab or the log file, while those in the game do. No start finds Log keys on.", "A tab on another device, which this PC can't be: crates/tab's tests have that one. That Settings › Debug does have them. The other program is a second window of the test's.", async ({ p, s, tab, key }, finds, ctx) => {
    await tab.letIn(key)
    // The settings of this start had it on.
    finds.check('it was on in the file, and the start turned it off', (await tab.settings()).logKeys === false)
    await tab.save('all => { all.logKeys = true }')
    if (!await p.wait(async () => (await tab.settings()).logKeys === true, 4000, 150)) throw new NotReached("Log keys can't be turned on from a tab of this PC")
    await sleep(600)
    const told = () => tab.heard.join('\n'), file = () => { try { return fs.readFileSync(path.join(s.kept, 'native-log.txt'), 'utf8') } catch { return '' } }
    if (!await p.front()) await p.overlay(false)
    await p.act('type kj')
    finds.check('keys in the game reach a tab on this PC', await p.wait(() => KEYS.test(told()), 3000), told().slice(-300))
        await p.act('leave')
    await p.act('enter Woke other program')
    // The game's own last keys are told by then: opening a window presses Alt and Ctrl.
    await sleep(1200)
    const before = tab.heard.length, size = file().length
    await p.act('type zqxv')
    await sleep(1200)
    const outside = /outside the game/i, own = l => KEYS.test(l) && !/sent by the app/.test(l)
    finds.check('keys typed in another program reach no tab', !tab.heard.slice(before).some(l => own(l) || outside.test(l)), tab.heard.slice(before).filter(own).join(' ').slice(0, 300))
    finds.check('nor the log file', !file().slice(size).split('\n').some(own) && !outside.test(file()), file().slice(size).slice(-300))
    await tab.go()
    await sleep(1000)
    finds.check('nor a tab that opens later', !tab.heard.some(l => outside.test(l)))
    await p.act('leave')
    await p.act(`enter Woke looks ${ctx.game}`)
    await p.wait(() => p.front(), 3000)
    finds.check('on the disk it is off, so no start finds it on', await p.wait(() => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')).logKeys === false } catch { return false } }, 4000, 150))
  })
]
export default [{
  name: 'tab', page: true, start: 90000, parts,
  open: async ctx => {
    const port = await free(), test = [1, 2, 3].map(id => ({ id, hotkey: null, name: `Test ${id}`, text: `"test ${id}"`, category: 'Test', tags: [], notes: '' }))
    const s = await played(ctx, {
      flags: [`--listen=127.0.0.1:${port}`],
      change: c => {
        const w = c.widgets.find(w => w.wmType === LIB)
        if (ctx.game === 1) w.entries = test
        w.poe2 = { entries: ctx.game === 2 ? test : [], starters: true }
        Object.assign(w, { poe2Starters: true, poe2StartersMoved: true })
        c.logKeys = true
      }
    })
    s.port = port
    return s
  }
}]
