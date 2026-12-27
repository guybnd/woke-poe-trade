// The run itself; see reads.mjs.
import fs from 'fs'
import os from 'os'
import path from 'path'
// @ts-ignore: reads.mjs points it at a checkout
import { ESSENCE_SCAN, RUNESHAPE_SCAN, ScreenScanner, readAllEssenceLabels, readAreaMods, readTooltipByCursor, setRuneshapeArea } from '@app/woke/map-scan'
// @ts-ignore: reads.mjs points it at a checkout
import type { ScannerKind } from '@app/woke/map-scan'
// @ts-ignore: reads.mjs points it at a checkout
import { combinationsRegion } from '@app/woke/runeshape-vision'
import { parseMonolith } from '../../renderer/src/web/woke/essence-scan/essences'
import { readPng } from './png'

interface Img { width: number, height: number, data: Uint8Array }
interface Scene {
  name: string
  tool: string
  ask: 'essence' | 'labels' | 'area-mods' | 'runeshape' | 'near'
  img: () => Img
  cursor: { x: number, y: number }
  area?: { x: number, y: number, width: number, height: number }
}

const FIXTURES = process.env.WOKE_FIXTURES!
const g = globalThis as unknown as { wokePerf: (name: string, ms: number) => void, wokeCursor: { x: number, y: number } }

const load = (file: string): Img => readPng(path.join(FIXTURES, file))
function put (img: Img, w: number, h: number, x: number, y: number, maxW = w - x, maxH = h - y): Img {
  const data = new Uint8Array(w * h * 4)
  const n = Math.min(img.width, maxW, w - x)
  for (let r = 0; r < Math.min(img.height, maxH, h - y); r++) data.set(img.data.subarray(r * img.width * 4, (r * img.width + n) * 4), ((y + r) * w + x) * 4)
  return { width: w, height: h, data }
}
function twice (img: Img): Img {
  const [w, h] = [img.width * 2, img.height * 2]
  const data = new Uint8Array(w * h * 4)
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = ((y >> 1) * img.width + (x >> 1)) * 4; data.set(img.data.subarray(i, i + 4), (y * w + x) * 4) }
  return { width: w, height: h, data }
}

function scenes (): Scene[] {
  const out: Scene[] = []
  const files = (dir: string) => fs.readdirSync(path.join(FIXTURES, dir)).filter(f => f.endsWith('.png')).sort()
  const centre = { x: 1280, y: 720 }
  for (const f of files('screens')) {
    const name = f.slice(0, -4)
    const label = path.join(FIXTURES, 'screens', name + '.json')
    if (!fs.existsSync(label)) continue
    const t = JSON.parse(fs.readFileSync(label, 'utf8'))
    const img = () => load(`screens/${f}`)
    if (t.kind === 'essence') out.push({ name, tool: 'poe1 essence', ask: 'essence', img, cursor: t.cursor })
    if (t.kind === 'essence' || t.kind === 'essence-all') out.push({ name: `${name} (all)`, tool: 'poe1 labels', ask: 'labels', img, cursor: centre })
    if (t.kind === 'area-list') out.push({ name, tool: 'poe1 area mods', ask: 'area-mods', img, cursor: centre })
  }
  for (const f of ['stash-general-real', 'atlas-tree-real-zoomed-out', 'passive-tree-real-ascendancy']) out.push({ name: `${f} (essence)`, tool: 'poe1 no label there', ask: 'essence', img: () => load(`screens/${f}.png`), cursor: centre })

  // PoE 2: captures of a panel's box go where the game has the panel.
  const poe2 = (tool: string, name: string, img: () => Img, cursor = { x: 5, y: 5 }, area?: Scene['area']) => out.push({ name, tool: `poe2 ${tool}`, ask: 'runeshape', img, cursor, area })
  for (const f of files('runeshape')) {
    const name = f.slice(0, -4)
    const img = () => load(`runeshape/${f}`)
    if (name.startsWith('map')) poe2('map tooltip', name, img, { x: 1010, y: 250 })
    else if (!name.startsWith('combos')) poe2('rumours', name, img, { x: 0, y: 0 })
    else {
      const [w, h] = name.includes('1080p') ? [1920, 1080] : [2560, 1440]
      const box = combinationsRegion(w, h)
      poe2('combos', name, () => put(img(), w, h, box.x, box.y, box.width, box.height))
    }
  }
  const moved = () => put(load('runeshape/combos-1080p-1.png'), 1920, 1080, 900, 300)
  const m = load('runeshape/combos-1080p-1.png')
  poe2('combos', 'combos moved, area set', moved, undefined, { x: 900 / 1920, y: 300 / 1080, width: Math.min(m.width, 1020) / 1920, height: Math.min(m.height, 780) / 1080 })
  poe2('no panel there', 'combos moved, area not set', moved)
  for (const f of ['runeshape-combos-1080p', 'runeshape-combos-1440p-orbs']) poe2('combos', f, () => load(`screens/${f}.png`))
  poe2('combos', 'runeshape-combos at 4K', () => twice(load('screens/runeshape-combos-1080p.png')))
  poe2('map tooltip', 'runeshape-map-tooltip', () => load('screens/runeshape-map-tooltip.png'), { x: 1010, y: 250 })
  for (const [x, y] of [[2455, 135], [684, 961], [1130, 900]]) poe2('map tooltip', `runeshape-island-panel ${x},${y}`, () => load('screens/runeshape-island-panel-1440p.png'), { x, y })
  poe2('rumours', 'runeshape-rumours', () => load('screens/runeshape-rumours.png'), { x: 1010, y: 250 })
  for (const f of ['essence-real-17', 'map-real-01', 'stash-general-real', 'passive-tree-real-ascendancy']) poe2('no panel there', `${f} (runeshape)`, () => load(`screens/${f}.png`), { x: 1010, y: 250 })
  const near = (file: string, x: number, y: number) => out.push({ name: `text by ${x},${y} on ${path.basename(file, '.png')}`, tool: 'poe2 text by the mouse', ask: 'near', img: () => load(file), cursor: { x, y } })
  near('runeshape/map-tooltip-sloughed-gully.png', 820, 670)
  near('screens/runeshape-island-panel-1440p.png', 684, 961)
  near('screens/runeshape-combos-1440p-orbs.png', 900, 700)
  return out
}

// What the essence scan shows for a label's lines.
const essences = (lines: string[]) => { const m = parseMonolith(lines); return m && [...m.essences.map(e => e.name), ...m.corrupted ? ['corrupted'] : []] }

// One read as a key press asks for it: from the press until the answer is
// sent to the overlay, less the time the stand-in took to copy its picture.
async function read (s: Scene, img: Img): Promise<{ answer: unknown, ms: number, text: number }> {
  let shots = 0
  let text = 0
  g.wokePerf = (name, ms) => { if (/: OCR \d+ lines/.test(name)) text += ms }
  g.wokeCursor = s.cursor
  const poeWindow = {
    isActive: true,
    hasFocus: true,
    bounds: { x: 0, y: 0, width: img.width, height: img.height },
    screenshot () { const t = performance.now(); const data = img.data.slice(); shots += performance.now() - t; return data }
  } as unknown as ConstructorParameters<typeof ScreenScanner>[2]
  setRuneshapeArea(s.area ?? null)
  const t0 = performance.now()
  const done = (answer: unknown) => ({ answer, ms: performance.now() - t0 - shots, text })
  if (s.ask === 'labels') return done((await readAllEssenceLabels(poeWindow)).labels.map((l: { lines: string[] }) => process.env.WOKE_RAW ? l.lines : essences(l.lines)).filter(Boolean))
  if (s.ask === 'area-mods') return done((await readAreaMods(poeWindow)).lines)
  if (s.ask === 'near') return done((await readTooltipByCursor(poeWindow)).lines)
  const kind: ScannerKind = s.ask === 'essence' ? ESSENCE_SCAN : RUNESHAPE_SCAN
  let scanner: ScreenScanner | undefined
  try {
    return await new Promise((resolve, reject) => {
      const server = {
        sendEventTo (_: unknown, e: { payload: { data: { type: string, reading?: { lines: string[], at: unknown, sig: string, data?: unknown }, message?: string } } }) {
          const d = e.payload.data
          if (d.type === 'reading') resolve(done(s.ask === 'essence' && !process.env.WOKE_RAW ? essences(d.reading!.lines) : { lines: d.reading!.lines, data: d.reading!.data }))
          if (d.type === 'state' && d.message) reject(new Error(d.message))
        }
      }
      const logger = { write: (m: string) => { reject(new Error(m)) } }
      scanner = new ScreenScanner(server as never, logger as never, poeWindow, {
        ...kind,
        read: async (...[w, i, o]: Parameters<ScannerKind['read']>) => {
          const r = await kind.read(w, i, o)
          if (r.sig == null) resolve(done(null))
          return r
        }
      })
      scanner.start().catch(reject)
    })
  } finally { scanner?.stop() }
}

const median = (v: number[]) => [...v].sort((a, b) => a - b)[v.length >> 1]
const status = (key: string) => Number(new RegExp(`${key}:\\s+(\\d+)`).exec(fs.readFileSync('/proc/self/status', 'utf8'))?.[1] ?? 0) / 1024
const load1 = () => os.loadavg()[0].toFixed(1)
const pad = (s: string, n: number) => s.padEnd(n)

// `again`: only how long a screen takes that was read just before.
async function later (runs: number, only: string, out: string, again: boolean) {
  if (!again) console.log(`Electron ${process.versions.electron}, ${runs} runs a screen, machine load ${load1()}`)
  const answers: Record<string, string> = again ? JSON.parse(fs.readFileSync(out, 'utf8')) : {}
  const all = scenes().filter(s => s.tool.includes(only)).map(s => ({ s, img: s.img() }))
  interface Tool { ms: number[], text: number[], cpu: number[], by: Map<string, number[]> }
  const tools = new Map<string, Tool>()
  // All screens in turn, so each read is of something new.
  for (let i = -1; i < runs; i++) {
    for (const { s, img } of all) {
      const key = `${s.tool}: ${s.name}`
      if (again) await read(s, img)
      const cpu = process.cpuUsage()
      const r = await read(s, img)
      const used = process.cpuUsage(cpu)
      const text = JSON.stringify(r.answer)
      if (text !== (answers[key] ??= text)) throw new Error(`${s.name} read differently the next time`)
      if (i < 0) continue
      const t: Tool = tools.get(s.tool) ?? { ms: [], text: [], cpu: [], by: new Map() }
      tools.set(s.tool, t)
      t.by.set(s.name, [...t.by.get(s.name) ?? [], r.ms])
      t.ms.push(r.ms)
      t.text.push(r.text)
      t.cpu.push((used.user + used.system) / 1000)
    }
  }
  for (const [k, t] of tools) {
    const num = (v: number) => v.toFixed(0).padStart(4)
    console.log(`${again ? 'AGAIN' : 'LATER'} ${pad(k, 24)} ${String(t.by.size).padStart(2)} screens  typical ${num(median(t.ms))} ms  slowest ${num(Math.max(...t.ms))} ms  processor time ${num(median(t.cpu))} ms${median(t.text) ? `  reading text ${num(median(t.text))} ms` : ''}`)
    if (process.env.WOKE_EACH) for (const [n, v] of t.by) console.log(`  ${pad(n, 44)} ${num(median(v))} ms`)
  }
  if (!again) fs.writeFileSync(out, JSON.stringify(answers, null, 1))
}

const FIRST: Record<string, string> = { 'poe1 essence': 'essence-real-17', 'poe1 labels': 'essence-real-17 (all)', 'poe1 area mods': 'area-mods-real-1', 'poe2 combos': 'runeshape-combos-1440p-orbs', 'poe2 map tooltip': 'runeshape-map-tooltip', 'poe2 rumours': 'runeshape-rumours' }

async function first (tool: string, log: string) {
  const s = scenes().find(s => s.name === FIRST[tool])!
  const img = s.img()
  const copy = img.data.slice()
  copy.fill(1)
  globalThis.gc?.()
  const before = status('VmRSS')
  const r = await read(s, img)
  const second = await read(s, img)
  await new Promise(resolve => setTimeout(resolve, 1000))
  fs.appendFileSync(log, JSON.stringify({ tool, ms: r.ms, second: second.ms, held: status('VmRSS') - before, peak: status('VmHWM') - before }) + '\n')
}

function sum (log: string) {
  const all = fs.readFileSync(log, 'utf8').trim().split('\n').map(l => JSON.parse(l) as { tool: string, ms: number, second: number, held: number, peak: number })
  for (const tool of new Set(all.map(a => a.tool))) {
    const of = (k: 'ms' | 'second' | 'held' | 'peak') => all.filter(a => a.tool === tool).map(a => a[k])
    console.log(`FIRST ${pad(tool, 24)} typical ${median(of('ms')).toFixed(0).padStart(4)} ms  slowest ${Math.max(...of('ms')).toFixed(0).padStart(4)} ms  the read after it ${median(of('second')).toFixed(0)} ms  memory held ${median(of('held')).toFixed(0)} MB, most ${median(of('peak')).toFixed(0)} MB`)
  }
}

async function main () {
  const [mode, a, b, c] = process.argv.slice(2)
  if (mode === 'later' || mode === 'again') await later(Number(a), b, c, mode === 'again')
  else if (mode === 'first') await first(a, b)
  else sum(a)
  process.exit(0)
}
main().catch(err => { console.error(err); process.exit(1) })
