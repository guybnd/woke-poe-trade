// Today's app's screen grab in real Electron, alone and with a read, of a
// window of our own that shows a test screenshot. Started by today-app.mjs.
import { app, BrowserWindow, screen } from 'electron'
import fs from 'fs'
import path from 'path'
import { createRequire } from 'module'
import { OcrWorker } from '../../../../main/src/vision/link-main'
import { MODEL, make, scenes } from './scenes'

const TITLE = 'woke capture test'
const line = (v: number[]) => `median ${[...v].sort((a, b) => a - b)[v.length >> 1].toFixed(1)} ms, slowest ${Math.max(...v).toFixed(1)} ms (${v.length} runs)`
const nap = async (ms: number) => { await new Promise(resolve => setTimeout(resolve, ms)) }
// Nothing of the real app's: not its settings, not its lock.
const own = path.join(__dirname, 'data')
fs.mkdirSync(own, { recursive: true })
app.setPath('userData', own)
const late = setTimeout(() => { console.log('CAPTURE FAILED: took too long. Is the test window in front?'); app.exit(1) }, 120_000)

app.whenReady().then(async () => {
  const file = path.join(process.env.WOKE_ROOT!, 'main/native/overlay-window/prebuilds/win32-x64/electron-overlay-window.node')
  const addon = createRequire(file)(file)
  const display = screen.getPrimaryDisplay()
  const [w, h] = [Math.round(display.size.width * display.scaleFactor), Math.round(display.size.height * display.scaleFactor)]
  const s = scenes().find(s => s.name === (h > 1200 ? 'combos-1440p-1' : 'runeshape-combos-1080p'))!
  const shown = make(s.img)
  const win = new BrowserWindow({ ...display.bounds, frame: false, title: TITLE, alwaysOnTop: true, webPreferences: { nodeIntegration: true, contextIsolation: false } })
  const page = path.join(app.getPath('userData'), 'page.html')
  // The screenshot at its own size, a pixel a pixel, and a corner that moves as a game does.
  fs.writeFileSync(page, `<title>${TITLE}</title><style>body{margin:0;background:#000;overflow:hidden}canvas{position:absolute;left:0;top:0;transform-origin:0 0}</style><canvas id=a></canvas><canvas id=b width=40 height=40 style="left:auto;right:0;top:auto;bottom:0"></canvas>
<script>const [w, h] = [${shown.width}, ${shown.height}]; a.width = w; a.height = h; a.style.transform = 'scale(' + 1 / devicePixelRatio + ')'
const d = new Uint8ClampedArray(require('fs').readFileSync(${JSON.stringify(path.join(app.getPath('userData'), 'shown'))})); for (let i = 0; i < d.length; i += 4) { const b = d[i]; d[i] = d[i + 2]; d[i + 2] = b; d[i + 3] = 255 }
a.getContext('2d').putImageData(new ImageData(d, w, h), 0, 0); const c = b.getContext('2d'); let n = 0; (function go () { c.fillStyle = 'hsl(' + n++ + ',90%,50%)'; c.fillRect(0, 0, 40, 40); requestAnimationFrame(go) })()</script>`)
  fs.writeFileSync(path.join(app.getPath('userData'), 'shown'), shown.data)
  const attached = new Promise<any>(resolve => addon.start(undefined, TITLE, (e: any) => { if (e.type === 1) resolve(e) }))
  await win.loadFile(page)
  win.focus()
  const at = await attached
  await nap(700)
  const shot = () => new Uint8Array(addon.screenshot().buffer)
  const times = async (f: () => unknown) => { const t: number[] = []; for (let i = 0; i < 50; i++) { await nap(100); const from = performance.now(); await f(); t.push(performance.now() - from) } return line(t) }
  console.log(`CAPTURE today's app, window ${at.width}x${at.height} on a ${w}x${h} screen, showing ${s.name}`)
  console.log(`CAPTURE whole screen: ${await times(shot)}`)
  const worker = await OcrWorker.create(); await worker.updateOptions('en'); await worker.loadModel(new Uint8Array(fs.readFileSync(MODEL)), 'poe')
  let found = ''
  const read = async () => {
    const res: any = await worker.scanRuneshape({ width: at.width, height: at.height, data: shot() }, { cursor: { x: 5, y: 5 }, refHeight: at.height, stableSig: null, lastReadSig: null, instant: true } as never)
    const lines = res.lineImages ? await worker.ocrLines(res.lineImages) : []
    found = `${res.data?.kind ?? 'nothing'}, ${lines.length} lines: ${lines.join(' | ')}`
  }
  await read()
  console.log(`CAPTURE whole screen and a read: ${await times(read)}`)
  console.log(`CAPTURE what the last read found: ${found}`)
  clearTimeout(late)
  await worker.terminate()
  app.exit(0)
}).catch(e => { console.log('CAPTURE FAILED', e); app.exit(1) })
