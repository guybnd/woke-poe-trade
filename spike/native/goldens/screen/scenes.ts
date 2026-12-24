// The test screenshots as scenes: how each picture is made, and what's asked
// of it. The Rust tests build the same pictures from the same words.
import fs from 'fs'
import path from 'path'
import { createRequire } from 'module'
import * as Bindings from '../../../../main/src/vision/wasm-bindings'
import { ocrLine, scanAreaModList, scanTooltip, type LineImage } from '../../../../main/src/woke/map-scan-vision'
import { scanAllEssenceLabels, scanEssenceLabel } from '../../../../main/src/woke/essence-scan-vision'
import { readTooltipText, scanRuneshape } from '../../../../main/src/woke/runeshape-scan-vision'
import { combinationsRegion } from '../../../../main/src/woke/runeshape-vision'
import { ATLAS_FIT, ATLAS_PICTURE_FIT, MIN_SCORE, PASSIVE_FIT, fitTree, litLines, litProbes, readScreen } from '../../../../main/src/woke/tree-fit'
import { readPicture } from '../../../../main/src/woke/picture-worker'
import { CELL, cellPxFor, cropSquare, finishGuess, makeTemplate, prepareShot, scoreCandidate } from '../../../../main/src/woke/unid-art-match'
import { readAtlasTree } from '../../../../renderer/src/web/woke/atlas/atlas-tree'
import { ringNodes, ringProbes, shotLines } from '../../../../renderer/src/web/woke/atlas/shot-import'
import { readNodes } from '../../../../renderer/src/web/woke/pob-builds/passive-tree'
import { fitPoints, lineProbes, offBuildLines } from '../../../../renderer/src/web/woke/pob-builds/tree-overlay'

const root = process.env.WOKE_ROOT ?? path.resolve(__dirname, '../../../..')
export const fixtures = path.join(root, 'testing/fixtures')
const { PNG } = createRequire(path.join(process.env.WOKE_MODULES ?? root, 'testing/package.json'))('pngjs')
export const OCR_DIR = process.env.WOKE_OCR_DIR ?? path.join(root, 'testing/.cache/cv-ocr')
export const MODEL = path.join(root, 'renderer/public/data/ocr/poe.traineddata')

export interface Img { width: number, height: number, data: Uint8Array }
/** A picture: a file, a part of it, each pixel doubled, then laid on a bigger one. */
export interface Made { file: string, part?: [number, number, number, number], twice?: boolean, on?: { w: number, h: number, x: number, y: number, bg?: [number, number, number] } }
export interface Scene {
  name: string
  game: 'poe1' | 'poe2'
  ask: 'map' | 'essence' | 'labels' | 'area-mods' | 'runeshape' | 'near' | 'tree' | 'atlas' | 'picture' | 'art'
  img: Made
  cursor?: [number, number]
  area?: [number, number, number, number]
  /** art: the window's height, and the icons it's held against. */
  height?: number
  icons?: Array<{ name: string, file: string }>
}

const files = new Map<string, Img>()
function load (file: string): Img {
  let img = files.get(file)
  if (!img) {
    const p = PNG.sync.read(fs.readFileSync(path.join(fixtures, file)))
    const data = new Uint8Array(p.data)
    for (let i = 0; i < data.length; i += 4) { const r = data[i]; data[i] = data[i + 2]; data[i + 2] = r }
    files.set(file, img = { width: p.width, height: p.height, data })
  }
  return img
}
function part (img: Img, [x, y, w, h]: [number, number, number, number]): Img {
  const data = new Uint8Array(w * h * 4)
  for (let r = 0; r < h; r++) data.set(img.data.subarray(((y + r) * img.width + x) * 4, ((y + r) * img.width + x + w) * 4), r * w * 4)
  return { width: w, height: h, data }
}
export function make (m: Made): Img {
  let img = load(m.file)
  img = m.part ? part(img, m.part) : { ...img, data: img.data.slice() }
  if (m.twice) {
    const w = img.width * 2; const h = img.height * 2
    const data = new Uint8Array(w * h * 4)
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const from = ((y >> 1) * img.width + (x >> 1)) * 4; data.set(img.data.subarray(from, from + 4), (y * w + x) * 4) }
    img = { width: w, height: h, data }
  }
  if (m.on) {
    const { w, h, x, y, bg } = m.on
    const data = new Uint8Array(w * h * 4)
    if (bg) for (let i = 0; i < data.length; i += 4) { data[i] = bg[0]; data[i + 1] = bg[1]; data[i + 2] = bg[2]; data[i + 3] = 255 }
    const cw = Math.min(img.width, w - x)
    for (let r = 0; r < Math.min(img.height, h - y); r++) data.set(img.data.subarray(r * img.width * 4, (r * img.width + cw) * 4), ((y + r) * w + x) * 4)
    img = { width: w, height: h, data }
  }
  return img
}

/** The trees' points and lines, as the page sends them. */
export function trees () {
  const atlas = readAtlasTree(JSON.parse(fs.readFileSync(path.join(fixtures, 'atlas-tree-export.json'), 'utf8')))
  const ringIds = ringNodes(atlas)
  const passive = JSON.parse(fs.readFileSync(path.join(root, 'renderer/public/data/tree/passive-tree.json'), 'utf8'))
  const all = readNodes(passive.nodes)
  const off = lineProbes(offBuildLines(all, [], passive), all)
  return {
    model: atlas,
    lines: shotLines(atlas),
    ringIds,
    atlas: { points: fitPoints(atlas.nodes), probes: ringProbes(atlas, ringIds), extra: lineProbes(shotLines(atlas), atlas.nodes) },
    tree: { points: fitPoints(all), probes: off.slice(0, 300), extra: off }
  }
}

const screens = (dir: string) => fs.readdirSync(path.join(fixtures, dir)).filter(f => f.endsWith('.png')).sort().map(f => `${dir}/${f}`)

export function scenes (): Scene[] {
  const out: Scene[] = []
  const truth = (f: string) => { try { return JSON.parse(fs.readFileSync(path.join(fixtures, f.replace('.png', '.json')), 'utf8')) } catch { return {} } }
  for (const file of screens('screens')) {
    const t = truth(file)
    const c: [number, number] | undefined = t.cursor && [t.cursor.x, t.cursor.y]
    const name = path.basename(file, '.png')
    if (t.kind === 'map') out.push({ name, game: 'poe1', ask: 'map', img: { file }, cursor: c })
    if (t.kind === 'essence') out.push({ name, game: 'poe1', ask: 'essence', img: { file }, cursor: c })
    if (t.kind === 'essence' || t.kind === 'essence-all') out.push({ name: `${name} (all labels)`, game: 'poe1', ask: 'labels', img: { file } })
    if (t.kind === 'area-list') out.push({ name, game: 'poe1', ask: 'area-mods', img: { file } })
  }
  // Screens with nothing for a reader to find.
  for (const ask of ['essence', 'area-mods'] as const) for (const f of ['stash-general-real', 'atlas-tree-real-zoomed-out', 'passive-tree-real-ascendancy']) out.push({ name: `${f} (${ask})`, game: 'poe1', ask, img: { file: `screens/${f}.png` }, cursor: [1280, 720] })

  // PoE 2's panels: captures of the panel's box, put where the game has it.
  const poe2 = (name: string, img: Made, cursor: [number, number] = [5, 5], area?: Scene['area']) => out.push({ name, game: 'poe2', ask: 'runeshape', img, cursor, area })
  for (const file of screens('runeshape')) {
    const name = path.basename(file, '.png')
    if (!name.startsWith('combos')) { poe2(name, { file }, name.startsWith('map') ? [1010, 250] : [0, 0]); continue }
    const [w, h] = name.includes('1080p') ? [1920, 1080] : [2560, 1440]
    const box = combinationsRegion(w, h)
    const cap = load(file)
    poe2(name, { file, part: [0, 0, Math.min(cap.width, box.width), Math.min(cap.height, box.height)], on: { w, h, x: box.x, y: box.y } })
    poe2(`${name} (the box alone)`, { file })
  }
  const cap = load('runeshape/combos-1080p-1.png')
  const [w, h] = [Math.min(cap.width, 1920 - 900), Math.min(cap.height, 1080 - 300)]
  const moved: Made = { file: 'runeshape/combos-1080p-1.png', part: [0, 0, w, h], on: { w: 1920, h: 1080, x: 900, y: 300 } }
  poe2('combos moved, area not set', moved)
  poe2('combos moved, area set', moved, [5, 5], [900 / 1920, 300 / 1080, w / 1920, h / 1080])
  for (const f of ['runeshape-combos-1080p', 'runeshape-combos-1440p-orbs', 'runeshape-map-tooltip', 'runeshape-rumours', 'essence-real-17', 'map-real-01', 'stash-general-real', 'passive-tree-real-zoomed-in']) poe2(f === f.replace('runeshape', '') ? `${f} (runeshape)` : f, { file: `screens/${f}.png` }, [1010, 250])
  poe2('runeshape-combos at 4K', { file: 'screens/runeshape-combos-1080p.png', twice: true })
  for (const c of [[2455, 135], [684, 961], [1130, 900]] as Array<[number, number]>) poe2(`runeshape-island-panel ${c.join()}`, { file: 'screens/runeshape-island-panel-1440p.png' }, c)
  const near = (file: string, cursor: [number, number]) => out.push({ name: `text by ${cursor.join()} on ${path.basename(file, '.png')}`, game: 'poe2', ask: 'near', img: { file }, cursor })
  near('runeshape/map-tooltip-sloughed-gully.png', [820, 670])
  near('screens/runeshape-island-panel-1440p.png', [684, 961])
  near('screens/runeshape-combos-1440p-orbs.png', [900, 700])

  // Trees, on the screens that have them and some that don't.
  for (const f of ['passive-tree-real-zoomed-in', 'passive-tree-real-zoomed-out', 'passive-tree-real-ascendancy', 'passive-tree-real-ascendancy-far', 'area-mods-real-1', 'atlas-tree-real-zoomed-out', 'stash-general-real']) out.push({ name: `${f} (passive)`, game: 'poe1', ask: 'tree', img: { file: `screens/${f}.png` } })
  for (const f of ['atlas-tree-real-zoomed-in', 'atlas-tree-real-zoomed-out', 'passive-tree-real-zoomed-in', 'area-mods-real-1', 'map-real-01', 'stash-general-real']) out.push({ name: `${f} (atlas)`, game: 'poe1', ask: 'atlas', img: { file: `screens/${f}.png` } })
  const picture = (name: string, img: Made) => out.push({ name: `${name} (picture)`, game: 'poe1', ask: 'picture', img })
  for (const f of ['atlas-tree-real-zoomed-in', 'atlas-tree-real-zoomed-out', 'atlas-tree-small-snip', 'atlas-tree-website', 'atlas-tree-planner', 'passive-tree-real-zoomed-in', 'area-mods-real-1', 'map-real-01', 'stash-general-real']) picture(f, { file: `screens/${f}.png` })
  picture('snip of the atlas tree', { file: 'screens/atlas-tree-real-zoomed-out.png', part: [640, 360, 1280, 720] })
  const web = load('screens/atlas-tree-website.png')
  for (const bg of [[50, 39, 37], [20, 20, 20]] as Array<[number, number, number]>) picture(`website on ${bg.join()}`, { file: 'screens/atlas-tree-website.png', on: { w: 1920, h: 1080, x: (1920 - web.width) >> 1, y: (1080 - web.height) >> 1, bg } })

  const { icons, shots } = JSON.parse(fs.readFileSync(path.join(fixtures, 'unid-art/shots.json'), 'utf8'))
  for (const s of shots) out.push({ name: path.basename(s.file, '.png'), game: s.game, ask: 'art', img: { file: `unid-art/${s.file}` }, cursor: [s.mx, s.my], height: s.height, icons: icons[s.game].map((i: { name: string, file: string }) => ({ name: i.name, file: `unid-art/${i.file}` })) })
  return out
}

export async function startReader () {
  await Bindings.init(OCR_DIR, true)
  await Bindings.changeLanguage('en', OCR_DIR)
  Bindings.loadModelData(new Uint8Array(fs.readFileSync(MODEL)), 'poe')
}

// Told apart by their pixels: which line pictures are the very same.
function mark (l: LineImage): string {
  let h = 0xcbf29ce484222325n
  for (const b of l.data) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn
  return `${l.width}x${l.height}:${h.toString(16)}`
}
type Trees = ReturnType<typeof trees>
const f32 = (p: { x: number[], y: number[], r: number[] }) => ({ x: Float32Array.from(p.x), y: Float32Array.from(p.y), r: Float32Array.from(p.r) })

/** What today's app makes of a scene. `marks`: with the line pictures' marks. */
export function answer (s: Scene, img: Img, t: Trees, marks = false): unknown {
  const seen = marks ? (l: LineImage[]) => ({ marks: l.map(mark) }) : () => ({})
  const texts = (l: LineImage[]) => l.map(i => ocrLine(i))
  const [x, y] = s.cursor ?? [0, 0]
  switch (s.ask) {
    case 'map':
    case 'essence': {
      // Essence scan sends a strip around the mouse, as map-scan.ts frame().
      const half = Math.round(img.height * 0.3)
      const x0 = s.ask === 'essence' ? Math.max(0, x - half) : 0
      const sent = s.ask === 'essence' ? part(img, [x0, 0, Math.min(img.width, x + half) - x0, img.height]) : img
      const opts = { cursor: { x: x - x0, y }, originX: x0, originY: 0, refHeight: img.height, lastReadSig: null }
      const scan = s.ask === 'essence' ? scanEssenceLabel : scanTooltip
      const first = scan({ ...sent, data: sent.data }, { ...opts, stableSig: null })
      if (first.sig == null) return { sig: null }
      const second = scan(sent, { ...opts, stableSig: first.sig })
      return { sig: first.sig, lines: texts(second.lineImages!), ...seen(second.lineImages!) }
    }
    case 'labels': return scanAllEssenceLabels(img).labels.map(l => ({ lines: l.lines, at: { x: l.at.x / img.width, y: l.at.y / img.height } }))
    case 'area-mods': {
      const w = Math.min(img.width, Math.round(img.height * 0.7))
      const lines = scanAreaModList(part(img, [img.width - w, 0, w, Math.round(img.height * 0.75)]), img.height)
      return lines && { lines: texts(lines), ...seen(lines) }
    }
    case 'runeshape': {
      const area = s.area && { x: s.area[0], y: s.area[1], width: s.area[2], height: s.area[3] }
      const r = scanRuneshape(img, { cursor: { x, y }, refHeight: img.height, stableSig: null, lastReadSig: null, instant: true, area } as never)
      const rows = (r.data as { rows?: Array<{ text: string }> } | undefined)?.rows
      if (r.lineRows && rows) { r.lineRows.forEach((row, i) => { rows[row].text = ocrLine(r.lineImages![i]) }); r.lines = ['combos'] }
      return { sig: r.sig, lines: r.lines ?? null, data: r.data ?? null, ...seen(r.lineImages ?? []) }
    }
    case 'near': return readTooltipText(img, { x, y })
    case 'tree':
    case 'atlas': {
      const at = t[s.ask]
      const pts = f32(at.points)
      const tone = s.ask === 'tree' ? 'gold' : 'blue'
      const fit = fitTree(readScreen(img.data, img.width, img.height), pts, null, s.ask === 'tree' ? PASSIVE_FIT : ATLAS_FIT)
      if (!fit || fit.score < MIN_SCORE) return null
      return { fit, lit: litProbes(img.data, img.width, img.height, fit, at.probes.map(p => Float32Array.from(p)), tone), extraLit: litLines(img.data, img.width, img.height, fit, at.extra.map(p => Float32Array.from(p)), pts, tone) }
    }
    case 'picture': return readPicture({ px: img.data, width: img.width, height: img.height, pts: f32(t.atlas.points), kind: ATLAS_FIT, snip: ATLAS_PICTURE_FIT, tone: 'blue', probes: t.atlas.probes, extra: t.atlas.extra })
    case 'art': {
      const cellPx = s.height! * CELL
      const one = { w: 1, h: 1 }
      const shot = prepareShot(cropSquare({ ...img, cellPx, mx: x, my: y }, one), cellPx, cellPxFor(1, 1))
      const cands = s.icons!.map(i => {
        const icon = make({ file: i.file })
        for (let j = 0; j < icon.data.length; j += 4) { const b = icon.data[j]; icon.data[j] = icon.data[j + 2]; icon.data[j + 2] = b }
        return { name: i.name, art: i.file, template: makeTemplate(icon, one) }
      })
      return finishGuess(cands, cands.map(c => scoreCandidate(shot, c.template)))
    }
  }
}
