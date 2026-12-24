import fs from 'fs'
import { OcrWorker } from '../../../../main/src/vision/link-main'
import * as Bindings from '../../../../main/src/vision/wasm-bindings'
import { MODEL, answer, make, scenes, startReader, trees, type Img, type Scene } from './scenes'

const median = (v: number[]) => [...v].sort((a, b) => a - b)[v.length >> 1]
const line = (v: number[]) => `median ${median(v).toFixed(1)} slowest ${Math.max(...v).toFixed(1)}`

async function worker () {
  const w = await OcrWorker.create()
  await w.updateOptions('en')
  await w.loadModel(new Uint8Array(fs.readFileSync(MODEL)), 'poe')
  return w
}
const part = (img: Img, x0: number, y0: number, w: number, h: number): Img => {
  const data = new Uint8Array(w * h * 4)
  for (let y = 0; y < h; y++) data.set(img.data.subarray(((y0 + y) * img.width + x0) * 4, ((y0 + y) * img.width + x0 + w) * 4), y * w * 4)
  return { width: w, height: h, data }
}
/** A read as main asks the worker for it (map-scan.ts frame, readAreaMods). `more`: other workers to share the lines with. */
async function ask (w: OcrWorker, s: Scene, img: Img, more: OcrWorker[] = []): Promise<unknown> {
  const [x, y] = s.cursor ?? [0, 0]
  const lines = async (l: Array<{ width: number, height: number, data: Uint8Array }>) => {
    const all = [w, ...more]
    const got = await Promise.all(all.map(async (one, i) => await one.ocrLines(l.filter((_, j) => j % all.length === i))))
    return l.map((_, j) => got[j % all.length][Math.floor(j / all.length)])
  }
  if (s.ask === 'area-mods') { const cw = Math.min(img.width, Math.round(img.height * 0.7)); return await w.scanAreaModList(part(img, img.width - cw, 0, cw, Math.round(img.height * 0.75)), img.height) }
  if (s.ask === 'labels') return await w.scanAllEssenceLabels({ ...img, data: img.data.slice() })
  if (s.ask === 'near') return await w.readTooltipText({ ...img, data: img.data.slice() }, { x, y })
  if (s.ask === 'essence') {
    const half = Math.round(img.height * 0.3)
    const x0 = Math.max(0, x - half)
    const opts = { cursor: { x: x - x0, y }, originX: x0, originY: 0, refHeight: img.height, lastReadSig: null }
    const strip = () => part(img, x0, 0, Math.min(img.width, x + half) - x0, img.height)
    // Its first frame only finds the label; this is the frame that reads.
    const first = sigs.get(s.name) ?? (await w.scanEssenceLabel(strip(), { ...opts, stableSig: null })).sig
    sigs.set(s.name, first)
    const r = await w.scanEssenceLabel(strip(), { ...opts, stableSig: first })
    return r.lineImages ? await lines(r.lineImages) : null
  }
  const area = s.area && { x: s.area[0], y: s.area[1], width: s.area[2], height: s.area[3] }
  const r = await w.scanRuneshape({ ...img, data: img.data.slice() }, { cursor: { x, y }, refHeight: img.height, stableSig: null, lastReadSig: null, instant: true, area } as never)
  return r.lineImages ? await lines(r.lineImages) : r
}
const sigs = new Map<string, string | null>()

export async function run (runs: number, workers: number) {
  const { loadavg } = await import('os')
  console.log(`node ${process.version}, electron ${process.versions.electron ?? 'no'}, ${runs} runs a screen, load ${loadavg()[0].toFixed(1)}`)
  if (!runs) {
    // What `workers` readers hold once they've read a big panel. By itself: nothing else is loaded yet.
    const s = scenes().find(s => s.name === 'combos-1440p-5')!
    const img = make(s.img)
    const rss = () => process.memoryUsage().rss / 1e6
    const before = rss()
    const all = await Promise.all(Array.from({ length: workers }, worker))
    const loaded = rss()
    for (let i = 0; i < 3; i++) await ask(all[0], s, img, all.slice(1))
    console.log(`MEMORY today ${workers} reader(s): loaded +${(loaded - before).toFixed(0)} MB, after 3 reads +${(rss() - before).toFixed(0)} MB`)
    return
  }
  const t = trees()
  const all = scenes().filter(s => process.env.WOKE_ONLY ? s.ask === process.env.WOKE_ONLY : ['essence', 'labels', 'area-mods', 'runeshape', 'near', 'map'].includes(s.ask))
  await startReader()
  const compared = [0, 0]
  // Every call into the text reader, timed.
  let reading = 0
  const api = Bindings.tessApi
  for (const f of ['SetImage', 'Recognize', 'GetUTF8Text']) { const was = api[f].bind(api); api[f] = (...a: unknown[]) => { const at = performance.now(); try { return was(...a) } finally { reading += performance.now() - at } } }

  const w = await worker()
  const extra = await Promise.all(Array.from({ length: Math.max(0, workers - 1) }, worker))
  type Row = { total: number[], prepare: number[], read: number[], round: number[], shared: number[], screens: number }
  const kinds = new Map<string, Row>()
  const kindOf = (s: Scene, is: any) => `${s.game} ${s.ask}${s.ask === 'runeshape' ? ` ${is.data?.kind ?? (is.sig ? 'something else' : 'nothing there')}` : is == null || is.sig === null ? ' nothing there' : ''}`
  for (const s of all) {
    const img = make(s.img)
    const kind = kindOf(s, answer(s, { ...img, data: img.data.slice() }, t))
    const r = kinds.get(kind) ?? { total: [], prepare: [], read: [], round: [], shared: [], screens: 0 }
    kinds.set(kind, r)
    r.screens++
    const mine: Row = { total: [], prepare: [], read: [], round: [], shared: [], screens: 0 }
    if (s.ask !== 'map') await ask(w, s, img, [])
    if (extra.length && ['essence', 'runeshape'].includes(s.ask)) {
      const [one, four] = [await ask(w, s, img), await ask(w, s, img, extra)].map(v => JSON.stringify(v, (k, x) => k === 'elapsed' ? undefined : x))
      compared[0]++
      if (one !== four) { compared[1]++; console.log(`READERS DIFFER ${s.name}\n  1: ${one}\n  ${workers}: ${four}`) }
    }
    for (let i = 0; i < runs; i++) {
      const data = img.data.slice()
      reading = 0
      const at = performance.now()
      answer(s, { ...img, data }, t)
      const ms = performance.now() - at
      mine.total.push(ms); mine.read.push(reading); mine.prepare.push(ms - reading)
      if (s.ask === 'map') continue
      const from = performance.now()
      await ask(w, s, img)
      mine.round.push(performance.now() - from)
      if (extra.length && ['essence', 'runeshape'].includes(s.ask)) { const from = performance.now(); await ask(w, s, img, extra); mine.shared.push(performance.now() - from) }
    }
    for (const k of ['total', 'prepare', 'read', 'round', 'shared'] as const) r[k].push(...mine[k])
    console.log(`SCREEN ${kind} | ${s.name} | app ${mine.round.length ? line(mine.round) : '-'} | prepare ${median(mine.prepare).toFixed(1)} read ${median(mine.read).toFixed(1)}${mine.shared.length ? ` | ${workers} readers ${line(mine.shared)}` : ""}`)
  }
  for (const [k, r] of kinds) console.log(`KIND ${k}: ${r.screens} screens, ${r.total.length} runs | app ${r.round.length ? line(r.round) : '-'} | in one thread ${line(r.total)} | prepare ${line(r.prepare)} | read ${line(r.read)}${r.shared.length ? ` | ${workers} readers ${line(r.shared)}` : ''}`)
  if (extra.length) console.log(`READERS ${workers} against 1: ${compared[0]} screens, ${compared[1]} read differently`)
  await w.terminate()
  await Promise.all(extra.map(async e => { await e.terminate() }))

  // The first read: a worker made for it, as after ten idle minutes.
  for (const pick of [(s: Scene) => s.name === 'combos-1440p-1', (s: Scene) => s.name === 'essence-real-17' && s.ask === 'essence', (s: Scene) => s.ask === 'area-mods' && s.name === 'area-mods-real-1']) {
    const s = all.find(pick)
    if (!s) continue
    const img = make(s.img)
    for (const n of extra.length && s.ask !== 'area-mods' ? [1, workers] : [1]) {
    const load: number[] = []; const whole: number[] = []
    for (let i = 0; i < 8; i++) {
      const at = performance.now()
      const [one, ...more] = await Promise.all(Array.from({ length: n }, worker))
      load.push(performance.now() - at)
      await ask(one, s, img, more)
      whole.push(performance.now() - at)
      await Promise.all([one, ...more].map(async e => { await e.terminate() }))
    }
    console.log(`FIRST ${s.name}: today ${n} reader(s) loading ${line(load)}, loading and reading ${line(whole)} (8 runs)`)
    }
  }
}
