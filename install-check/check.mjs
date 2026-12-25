// Installs the released app, then the test build over it, then the released one
// again, and looks at settings, updates and versions after each step.
import { spawn, execFileSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'

const wait = ms => new Promise(resolve => setTimeout(resolve, ms))
const OUT = 'out'; fs.mkdirSync(OUT, { recursive: true })
const find = d => path.resolve(d, fs.readdirSync(d).find(f => /Setup.*\.exe$/.test(f)))
const RELEASED = find('released'); const TEST = find('test-build')
const DATA = path.join(process.env.APPDATA, 'woke-poe-trade')
const CFG = path.join(DATA, 'apt-data/config.json')
const PREFS = path.join(DATA, 'apt-data/woke-app.json')
let wrong = 0
const check = (ok, what, more = '') => { if (!ok) wrong++; console.log(`${ok ? 'ok   ' : 'WRONG'} ${what}${more ? ` :: ${more}` : ''}`) }
const readCfg = () => JSON.parse(fs.readFileSync(CFG, 'utf8'))

function appDir () {
  const base = path.join(process.env.LOCALAPPDATA, 'Programs')
  for (const d of fs.existsSync(base) ? fs.readdirSync(base) : []) if (fs.existsSync(path.join(base, d, 'Woke PoE Trade.exe'))) return path.join(base, d)
  return null
}
const asarHash = () => crypto.createHash('sha256').update(fs.readFileSync(path.join(appDir(), 'resources/app.asar'))).digest('hex').slice(0, 12)
const running = () => /Woke PoE Trade\.exe/.test(execFileSync('tasklist', { encoding: 'utf8' }))
// Private MB of the app's own process (the one the browser processes belong to).
const mainMemory = () => Math.round(Number(execFileSync('powershell', ['-NoProfile', '-Command', "(Get-CimInstance Win32_Process -Filter \"Name='Woke PoE Trade.exe'\" | Where-Object { $_.CommandLine -notmatch '--type=' } | Measure-Object PrivatePageCount -Sum).Sum"], { encoding: 'utf8' })) / 1048576)
async function install (file) {
  execFileSync(file, ['/S'], { stdio: 'inherit', timeout: 240000 })
  await wait(3000)
  if (running()) { execFileSync('taskkill', ['/F', '/IM', 'Woke PoE Trade.exe']); await wait(1500) }
}
async function start (name) {
  const out = fs.openSync(path.join(OUT, 'app-output.txt'), 'a')
  spawn(path.join(appDir(), 'Woke PoE Trade.exe'), ['--remote-debugging-port=9333', '--enable-logging'], { detached: true, stdio: ['ignore', out, out] }).unref()
  return await attach(name)
}
async function attach (name) {
  const end = Date.now() + 45000
  let seen = ''
  while (Date.now() < end) {
    try {
      const pages = await (await fetch('http://127.0.0.1:9333/json')).json(); seen = JSON.stringify(pages.map(p => [p.type, p.url]))
      const page = pages.find(p => p.type === 'page' && /(127\.0\.0\.1|localhost):\d+/.test(p.url) && !/setup/.test(p.url))
      if (page) {
        const ws = new WebSocket(page.webSocketDebuggerUrl)
        await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject })
        let id = 0
        const send = (method, params = {}) => new Promise((resolve, reject) => {
          const me = ++id
          const t = setTimeout(() => reject(new Error(`${method}: no answer`)), 15000)
          const on = m => { const d = JSON.parse(m.data); if (d.id !== me) return; clearTimeout(t); ws.removeEventListener('message', on); resolve(d.result) }
          ws.addEventListener('message', on)
          ws.send(JSON.stringify({ id: me, method, params }))
        })
        const run = (expression) => new Promise((resolve, reject) => {
          const me = ++id
          const t = setTimeout(() => reject(new Error('page: no answer')), 15000)
          const on = m => { const d = JSON.parse(m.data); if (d.id !== me) return; clearTimeout(t); ws.removeEventListener('message', on); d.result?.exceptionDetails ? reject(new Error(JSON.stringify(d.result.exceptionDetails).slice(0, 500))) : resolve(d.result.result.value) }
          ws.addEventListener('message', on)
          ws.send(JSON.stringify({ id: me, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } }))
        })
        for (let i = 0; i < 60 && !(await run('(document.querySelector("#app")?.childElementCount ?? 0) > 0').catch(() => false)); i++) await wait(500)
        await wait(4000)
        const app = {
          run,
          // Hands the page a copied item the way a hotkey does, and waits for the price check to list its line.
          priceCheck: async (file, line) => {
            await send('Page.enable')
            await send('Page.addScriptToEvaluateOnNewDocument', { source: '{ const Real = WebSocket; window.WebSocket = class extends Real { constructor (...a) { super(...a); window.hostSocket ??= this } } }' })
            await send('Page.reload'); await wait(6000)
            const event = { name: 'MAIN->CLIENT::item-text', payload: { target: 'price-check', clipboard: fs.readFileSync(file, 'utf8'), position: { x: 300, y: 300 }, focusOverlay: false } }
            await run(`window.hostSocket.dispatchEvent(new MessageEvent('message', { data: ${JSON.stringify(JSON.stringify(event))} })); true`)
            let seen = ''
            for (let i = 0; i < 40; i++) {
              seen = await run(`(() => { const w = document.querySelector('#price-window'); if (!w?.checkVisibility()) return 'no price check'; return w.innerText.replace(/\\s+/g, ' ') })()`)
              if (seen.includes(line)) break
              await wait(300)
            }
            check(seen.includes(line), `${name}: a copied item opens the price check (${line})`, seen.slice(0, 400))
          },
          mounted: async () => await run('(document.querySelector("#app")?.childElementCount ?? 0) > 0'),
          state: async () => { const s = await run('fetch("/config").then(r => r.json())'); return s },
          ask: async (op) => await run(`new Promise((res, rej) => { const w = new WebSocket(location.origin.replace("http", "ws") + "/events"); const id = 777000 + Math.floor(Math.random() * 999); w.onopen = () => w.send(JSON.stringify({ name: "CLIENT->MAIN::woke-request", payload: { id, op: "${op}", args: null } })); w.onmessage = m => { const e = JSON.parse(m.data); if (e.name === "MAIN->CLIENT::woke-response" && e.payload.id === id) { res(e.payload); w.close() } }; w.onerror = () => rej(new Error("ws")); setTimeout(() => rej(new Error(op + ": no answer")), 12000) })`),
          reader: async () => {
            const before = mainMemory()
            const warm = await app.ask('ocr-warm')
            await wait(2000)
            const after = mainMemory()
            const grew = after - before
            // It set aside 256 MB before PR 1991.
            check(grew > 5 && grew < 120, `${name}: loading the screen reader takes under 120 MB of the app's own memory`, `${before} -> ${after} MB`)
            const load = (await app.ask('perf-stats')).data?.timings?.find(t => t.name === 'OCR worker load')
            check(warm.ok && warm.data?.ok, `${name}: the screen reader loads`, `${Math.round(load?.last)} ms`)
          },
          log: async () => await run('new Promise((res, rej) => { const w = new WebSocket(location.origin.replace("http", "ws") + "/events"); w.onmessage = m => { const e = JSON.parse(m.data); if (e.name === "MAIN->CLIENT::log-entry") { res(e.payload.message); w.close() } }; w.onerror = () => rej(new Error("ws")) })'),
          quit: async () => {
            await run('new Promise(res => { const w = new WebSocket(location.origin.replace("http", "ws") + "/events"); w.onopen = () => { w.send(JSON.stringify({ name: "CLIENT->MAIN::user-action", payload: { action: "quit" } })); res(1) } })').catch(() => {})
            for (let i = 0; i < 40 && running(); i++) await wait(500)
            const clean = !running()
            if (!clean) { execFileSync('taskkill', ['/F', '/IM', 'Woke PoE Trade.exe']); await wait(1000) }
            check(clean, `${name}: quits by itself`)
          }
        }
        return app
      }
    } catch (e) { seen += ` ${String(e?.cause ?? e).slice(0, 200)}`; seen = seen.slice(-600) }
    await wait(500)
  }
  console.log('pages seen:', seen)
  console.log('server:', await fetch('http://127.0.0.1:8585/config').then(async r => (await r.text()).slice(0, 300), e => String(e.cause ?? e)))
  const ps = c => { try { return execFileSync('powershell', ['-NoProfile', '-Command', c], { encoding: 'utf8' }) } catch (e) { return String(e) } }
  console.log(ps("Get-CimInstance Win32_Process -Filter \"Name='Woke PoE Trade.exe'\" | ForEach-Object { $_.ProcessId.ToString() + ' ' + $_.CommandLine }; Get-Process | Where-Object MainWindowTitle | ForEach-Object { $_.Name + ' | ' + $_.MainWindowTitle }; Get-WinEvent -LogName Application -MaxEvents 5 | ForEach-Object { $_.Message.Substring(0, [Math]::Min(300, $_.Message.Length)) }"))
  ps(`Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $b = New-Object Drawing.Bitmap 1024,768; [Drawing.Graphics]::FromImage($b).CopyFromScreen(0,0,0,0,$b.Size); $b.Save('${path.resolve(OUT, 'screen.png')}')`)
  console.log(fs.readFileSync(path.join(OUT, 'app-output.txt'), 'utf8').slice(-3000))
  throw new Error(`${name}: the page never came up`)
}
// Every leaf, by widget type instead of position.
function leaves (cfg) {
  const out = new Map()
  const walk = (v, p) => {
    if (v && typeof v === 'object') {
      for (const k of Object.keys(v)) {
        const key = p === 'widgets' && v[k]?.wmType ? `${v[k].wmType}#${v[k].wmId}` : k
        walk(v[k], p ? `${p}.${key}` : key)
      }
      if (!Object.keys(v).length) out.set(p, JSON.stringify(v))
    } else out.set(p, JSON.stringify(v))
  }
  walk(cfg, '')
  return out
}
function diff (before, after, file) {
  const a = leaves(before); const b = leaves(after)
  const lines = []
  for (const [k, v] of a) if (!b.has(k)) lines.push(`- ${k} = ${v}`); else if (b.get(k) !== v) lines.push(`~ ${k}: ${v} -> ${b.get(k)}`)
  for (const [k, v] of b) if (!a.has(k)) lines.push(`+ ${k} = ${v}`)
  fs.writeFileSync(path.join(OUT, file), lines.join('\n'))
  const gone = lines.filter(l => l[0] !== '+')
  console.log(`${file}: ${lines.length - gone.length} added, ${gone.length} removed or changed`)
  console.log(gone.slice(0, 60).join('\n').slice(0, 6000))
}
const updateLines = log => log.split('\n').filter(l => /AppUpdater|ConfigStore/.test(l)).join('\n')
const kept = (c) => {
  const by = t => c.widgets.find(w => w.wmType === t)
  return {
    overlayKey: c.overlayKey, fontSize: c.fontSize, leagueId: c.leagueId, accountName: c.accountName,
    command: c.commands.find(x => x.text === '/test-kept')?.hotkey, priceKey: `${by('price-check').hotkeyHold} + ${by('price-check').hotkey}`,
    regex: JSON.stringify(c).includes('kept-regex'), poe2: c.woke?.poe2?.leagueId, off: c.woke?.off?.includes('stacked-decks')
  }
}
const same = (x, y) => JSON.stringify(x) === JSON.stringify(y)

try {
  console.log('\n== 1. 1.330.47, with settings of its own')
  await install(RELEASED)
  fs.mkdirSync(path.dirname(PREFS), { recursive: true })
  fs.writeFileSync(PREFS, JSON.stringify({ wizardShown: true, game: 'poe1', gameChosen: true, autoUpdate: true }))
  let app = await start('47')
  const hashReleased = asarHash()
  await app.quit()
  const c = readCfg()
  c.overlayKey = 'Shift + F7'; c.fontSize = 18; c.leagueId = 'Standard'; c.accountName = 'kept#1234'
  c.commands.push({ text: '/test-kept', hotkey: 'Ctrl + F8', send: true })
  const pc = c.widgets.find(w => w.wmType === 'price-check'); pc.hotkey = 'G'
  c.woke.poe2 = { ...c.woke.poe2, leagueId: 'Standard' }
  c.woke.off = [...new Set([...(c.woke.off ?? []), 'stacked-decks'])]
  const rx = c.widgets.find(w => w.wmType === 'woke-regex-library')
  if (rx?.entries) rx.entries.push({ id: 987654, name: 'kept-regex', text: 'kept-regex', category: 'Other', tags: [], notes: '', hotkey: null })
  fs.writeFileSync(CFG, JSON.stringify(c))
  app = await start('47 again')
  let s = await app.state()
  check(s.version === '1.330.47' && await app.mounted(), 'released app runs', s.version)
  await app.quit()
  const before = readCfg()
  const want = kept(before)
  console.log('settings to keep:', JSON.stringify(want))
  fs.cpSync(DATA, 'backup', { recursive: true, filter: f => !/Cache|lockfile|Singleton/i.test(f) })
  for (const f of ['woke-docs', 'woke-market', 'woke-sessions']) { fs.mkdirSync(path.join(DATA, f), { recursive: true }); fs.writeFileSync(path.join(DATA, f, 'marker.txt'), 'kept') }

  console.log('\n== 2. The test build over it')
  await install(TEST)
  const hashTest = asarHash()
  check(hashTest !== hashReleased, 'the app files were replaced', `${hashReleased} -> ${hashTest}`)
  check(fs.existsSync(path.join(DATA, 'woke-docs/marker.txt')), 'the data folder is untouched by the installer')
  app = await start('test build')
  s = await app.state()
  check(await app.mounted() && s.configNotice == null, 'it starts with the old settings and no warning', `v${s.version} notice ${s.configNotice}`)
  await wait(8000)
  let log = await app.log(); fs.writeFileSync(path.join(OUT, 'log-test.txt'), log)
  console.log(updateLines(log))
  check(/not available/i.test(log), 'the real update feed offers it nothing')
  check(!/Installing 1\./.test(log) && asarHash() === hashTest, 'it does not update itself back')
  const ocr = fs.readdirSync(path.join(appDir(), 'resources/cv-ocr'))
  check(!ocr.some(f => /opencv/.test(f)) && ocr.some(f => /tesseract/.test(f)), 'OpenCV is gone from the installed files', ocr.join(' '))
  const cold = await fetch('http://localhost:8585/').then(async r => `${r.status} ${await r.text()}`)
  check(/^403 .*Open in Browser/s.test(cold), 'a browser without the tray link is told how to open the page')
  await app.reader()
  await app.priceCheck('install-check/poe1.txt', 'Adds 7 to 13 Physical Damage to Attacks')
  await app.quit()
  const after = readCfg()
  check(same(kept(after), want), 'every setting made in 1.330.47 is still there', JSON.stringify(kept(after)))
  diff(before, after, 'diff-47-to-test.txt')

  console.log('\n== 3. The test build in PoE 2')
  const prefs = JSON.parse(fs.readFileSync(PREFS, 'utf8'))
  fs.writeFileSync(PREFS, JSON.stringify({ ...prefs, game: 'poe2', gameChosen: true }))
  app = await start('test build, PoE 2')
  check(await app.mounted(), 'it starts for PoE 2')
  await app.reader()
  await app.priceCheck('install-check/poe2.txt', '+75 to maximum Energy Shield')
  check(asarHash() === hashTest, 'still the test build')
  await app.quit()
  check(same(kept(readCfg()), want), 'and keeps the settings')
  fs.writeFileSync(PREFS, JSON.stringify({ ...JSON.parse(fs.readFileSync(PREFS, 'utf8')), game: 'poe1' }))

  console.log('\n== 4. A later release, from a feed on this machine')
  const feed = path.join(appDir(), 'resources/app-update.yml')
  const realFeed = fs.readFileSync(feed, 'utf8')
  console.log(realFeed)
  const next = fs.readFileSync(RELEASED); const name = 'Woke-PoE-Trade-Setup-1.330.48.exe'
  const sha = crypto.createHash('sha512').update(next).digest('base64')
  const yml = `version: 1.330.48\nfiles:\n  - url: ${name}\n    sha512: ${sha}\n    size: ${next.length}\npath: ${name}\nsha512: ${sha}\nreleaseDate: '2026-12-28T00:00:00.000Z'\n`
  const asked = []
  const server = http.createServer((req, res) => {
    asked.push(req.url)
    if (req.url.startsWith('/latest.yml')) return res.end(yml)
    if (req.url.startsWith(`/${name}`) && !/blockmap/.test(req.url)) { res.setHeader('content-length', next.length); return res.end(next) }
    res.statusCode = 404; res.end()
  }).listen(8099, '127.0.0.1')
  fs.writeFileSync(feed, `provider: generic\nurl: http://127.0.0.1:8099\nupdaterCacheDirName: ${/updaterCacheDirName: (.*)/.exec(realFeed)?.[1] ?? 'woke-poe-trade-updater'}\n`)
  app = await start('test build with a newer release out')
  for (let i = 0; i < 40; i++) { try { log = await app.log(); fs.writeFileSync(path.join(OUT, 'log-update.txt'), log) } catch { break } await wait(1000) }
  console.log(updateLines(log)); console.log('asked the feed for:', asked.join(' '))
  check(asked.some(u => /48\.exe$/.test(u)), 'a later release is downloaded by itself')
  for (let i = 0; i < 60 && (() => { try { return asarHash() !== hashReleased } catch { return true } })(); i++) await wait(2000)
  check(asarHash() === hashReleased, 'and its files are in place afterwards', asarHash())
  await wait(8000)
  if (running()) execFileSync('taskkill', ['/F', '/IM', 'Woke PoE Trade.exe'])
  server.close(); await wait(2000)

  console.log('\n== 5. Back to 1.330.47: test build, a save, then the released installer over it')
  await install(TEST)
  fs.renameSync(DATA, `${DATA}-aside`)
  spawn(path.join(appDir(), 'Woke PoE Trade.exe'), ['--remote-debugging-port=9333'], { detached: true, stdio: 'ignore' }).unref()
  let setup = ''
  for (let i = 0; i < 60 && setup.length < 40; i++) {
    await wait(500)
    try {
      const page = (await (await fetch('http://127.0.0.1:9333/json')).json()).find(p => p.type === 'page' && /#setup/.test(p.url))
      if (!page) continue
      const ws = new WebSocket(page.webSocketDebuggerUrl)
      await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject })
      ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression: 'document.body.innerText', returnByValue: true } }))
      setup = await new Promise(resolve => { ws.onmessage = m => resolve(JSON.parse(m.data).result?.result?.value ?? ''); setTimeout(() => resolve(''), 5000) })
      ws.close()
    } catch {}
  }
  check(setup.length >= 40, 'a new player gets the setup window', setup.replace(/\s+/g, ' ').slice(0, 160))
  if (running()) execFileSync('taskkill', ['/F', '/IM', 'Woke PoE Trade.exe'])
  await wait(3000)
  fs.rmSync(DATA, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 }); fs.renameSync(`${DATA}-aside`, DATA)
  app = await start('test build once more'); await app.quit()
  const last = readCfg()
  await install(RELEASED)
  check(asarHash() === hashReleased, 'the released files are back', asarHash())
  app = await start('47 after the test build')
  s = await app.state()
  check(await app.mounted() && s.configNotice == null && s.version === '1.330.47', '1.330.47 starts on the settings the test build saved', `notice ${s.configNotice}`)
  log = await app.log(); fs.writeFileSync(path.join(OUT, 'log-back.txt'), log); console.log(updateLines(log))
  await app.quit()
  check(same(kept(readCfg()), want), 'and still has every setting', JSON.stringify(kept(readCfg())))
  diff(last, readCfg(), 'diff-test-to-47.txt')
  diff(before, readCfg(), 'diff-47-round-trip.txt')
  fs.rmSync(DATA, { recursive: true, force: true }); fs.cpSync('backup', DATA, { recursive: true })
  app = await start('47 on the copied folder')
  s = await app.state()
  check(await app.mounted() && s.configNotice == null, 'the copied settings folder works when put back')
  await app.quit()
  check(same(kept(readCfg()), want), 'with every setting')
} catch (e) {
  check(false, 'the check ran to the end', String(e?.stack ?? e))
}
console.log(wrong ? `\n${wrong} wrong` : '\nall right')
process.exit(wrong ? 1 : 0)
