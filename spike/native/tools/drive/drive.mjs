// Drives the native app over the stand-in game: keys and clicks by press.exe, looks into the page by its debug port.
import fs from 'node:fs'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { createInterface } from 'node:readline'
// tools/test/ gives the folders and the app by DRIVE_...; without those it's the laptop's checkout.
const GIVEN = process.env.DRIVE_KEPT ? process.env : null
export const sleep = ms => new Promise(r => setTimeout(r, ms))
export async function start({ game, kept, shots, port = 9555, args = [], wait = 5000, today = null, page = true, exe = 'C:/GitHub/woke/wt/native-app/spike/native/target/release/' }) {
  const title = `Woke window test ${game}`, R = 'C:\\GitHub\\woke\\wt\\native-app\\'
  if (GIVEN) { kept = GIVEN.DRIVE_KEPT; shots = GIVEN.DRIVE_SHOTS }
  const env = GIVEN ? { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` } : { ...process.env, WOKE_NATIVE_DATA: R + 'renderer\\public', WOKE_NATIVE_PAGE: R + 'renderer\\dist', WOKE_NATIVE_ASSETS: R + 'spike\\native\\out\\assets', WOKE_NATIVE_KEPT: kept, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` }
  // A made-up user, for the native app's rule about tests.
  if (!env.WOKE_TEST_HOME && env.WOKE_NATIVE_KEPT) { env.WOKE_TEST_HOME = path.resolve(kept, 'user'); fs.mkdirSync(env.WOKE_TEST_HOME, { recursive: true }) }
  if (today) { delete env.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS; env.WOKE_USER_DATA = today.profile }
  const p = spawn(GIVEN?.DRIVE_PRESS ?? exe + 'examples/press.exe', [title, GIVEN?.DRIVE_ITEMS ?? `C:/GitHub/woke/wt/native-spike/spike/native/out/kit/items/poe${game}`, shots, 'drive', String(wait), '--', ...(GIVEN ? process.argv.slice(3) : today ? [today.exe, '--no-updates', `--remote-debugging-port=${port}`] : [exe + 'woke-app.exe', '--log', '--title', title]), ...args], { env, stdio: ['pipe', 'pipe', 'inherit'] })
  const log = [], waiting = []; let n = 0
  createInterface({ input: p.stdout }).on('line', l => { if (l.startsWith('did ')) waiting.shift()?.(l.split(' ').slice(2).join(' ')); else { log.push(l); if (process.env.LOUD) console.log(l) } })
  p.on('exit', c => { log.push('exit ' + c); while (waiting.length) waiting.shift()('gone') })
  const act = line => new Promise(r => { waiting.push(r); p.stdin.write(line + '\n') })
  let ws, id = 0; const asks = new Map(), errors = []
  async function look() {
    const t = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find(t => t.type === 'page' && (today ? !/devtools|setup/.test(t.url) : t.url.includes('woke.invalid')))
    if (!t) throw new Error('no page')
    ws = new WebSocket(t.webSocketDebuggerUrl)
    await new Promise((r, j) => { ws.onopen = r; ws.onerror = j })
    ws.onmessage = m => { const d = JSON.parse(m.data); if (d.id) asks.get(d.id)?.(d.result); else if (d.method === 'Runtime.exceptionThrown') errors.push((d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text).slice(0, 300)); else if (d.method === 'Log.entryAdded' && d.params.entry.level === 'error') errors.push('log: ' + d.params.entry.text.slice(0, 200) + ' ' + (d.params.entry.url ?? '').slice(0, 120)) }
    send('Runtime.enable'); send('Log.enable')
  }
  const send = (method, params = {}) => new Promise(r => { asks.set(++id, r); ws.send(JSON.stringify({ id, method, params })) })
  const js = async expression => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result?.value
  // A player's start has no page to look into.
  await act('front'); for (let i = 0; i < 20 && !(page ? await fetch(`http://127.0.0.1:${port}/json`).then(() => 1, () => 0) : log.some(l => l.includes('app: ready') || l.includes('app: up'))); i++) await sleep(500)
  return { act, js, look, log, errors, pid: p.pid, end: async () => { await act('quit'); ws?.close(); await new Promise(r => p.exitCode !== null ? r() : p.on('exit', r)) } }
}
