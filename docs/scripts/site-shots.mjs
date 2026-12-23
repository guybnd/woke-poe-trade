// Crops the website's pictures out of the specs' own snapshots.
//
//   cd testing && WOKE_SITE_SHOTS=.cache/site npx playwright test <specs>
//   cd ../docs && node scripts/site-shots.mjs ../testing/.cache/site
//
// shots.json (docs/.vitepress/theme/landing) says where each picture comes
// from: `from` is "<spec>--<snapshot>", `crop` what to keep:
//   nothing             every window, tooltip and menu on screen
//   "woke-search menu"  the boxes of those kinds (testing/e2e/site-snap.ts writes them)
//   "check"             the price check window; "check+" with what is open beside it
//   "all"               everything drawn, for a card over the game with no window
//   [x, y, w, h]        that part of the page
// `el` (one selector or several) crops to those elements instead: their boxes
// are saved with the snapshot, so take it again after changing one.
// `css` names a style put on the page for this picture only (site-snap.ts has
// them: "no results", "no tooltip", "pinned tooltip", "narrow craft", "low search"...).
// `part` keeps [x, y, w, h] of that, counted from its corner; `trim` cuts
// [top, right, bottom, left] off it. Empty space around what is
// drawn on the tests' flat background goes by itself. Pictures come out at
// most 1100 px wide, with their sizes in shot-sizes.json.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import sharp from 'sharp'

const here = path.dirname(fileURLToPath(import.meta.url))
const LANDING = path.resolve(here, '../.vitepress/theme/landing')
const OUT = path.resolve(here, '../public/f')
const PAD = 14
// The price check has no box of its own (its widget is the whole screen), but
// the specs always open it in this place.
const CHECK = { 'check': [660, 0, 500, 1080], 'check+': [660, 0, 830, 1080], 'all': [0, 0, 1920, 1080] }
const NOT_WINDOWS = /^dock:|^page$|hotkeys|item-search|image-strip|^price-check$/

export function cropBox (def, boxes, W = 1920, H = 1080) {
  if (def.el) {
    const on = [def.el].flat().map(sel => boxes.find(b => b.kind === `el:${sel}`)).filter(Boolean)
    if (!on.length) throw new Error(`nothing on screen matches ${def.el}`)
    const [t = 0, r = 0, b = 0, l = 0] = def.trim ?? []
    const x0 = Math.max(0, Math.min(...on.map(o => o.x)) + l)
    const y0 = Math.max(0, Math.min(...on.map(o => o.y)) + t)
    const x1 = Math.min(W, Math.max(...on.map(o => o.x + o.w)) - r)
    const y1 = Math.min(H, Math.max(...on.map(o => o.y + o.h)) - b)
    return [x0, y0, x1 - x0, Math.min(y1 - y0, def.maxHeight ?? Infinity)]
  }
  if (CHECK[def.crop]) {
    const [x, y, w, h] = CHECK[def.crop]
    return [x, y, w, Math.min(h, def.maxHeight ?? h)]
  }
  if (Array.isArray(def.crop)) return [...def.crop]
  const kinds = (def.crop ?? '').split(/[\s,]+/).filter(Boolean)
  const on = kinds.length
    ? boxes.filter(b => kinds.includes(b.kind))
    // The tool rail is a "menu" and a popup too: a narrow one.
    : boxes.filter(b => !NOT_WINDOWS.test(b.kind) && !(/^(menu|popup)$/.test(b.kind) && b.w < 100))
  if (!on.length) throw new Error(`no box "${def.crop ?? ''}" (on screen: ${boxes.map(b => b.kind).join(', ')})`)
  const [t = 0, r = 0, b = 0, l = 0] = def.trim ?? []
  const x0 = Math.max(0, Math.min(...on.map(o => o.x)) - PAD + l)
  const y0 = Math.max(0, Math.min(...on.map(o => o.y)) - PAD + t)
  const x1 = Math.min(W, Math.max(...on.map(o => o.x + o.w)) + PAD - r)
  const y1 = Math.min(H, Math.max(...on.map(o => o.y + o.h)) + PAD - b)
  return [x0, y0, x1 - x0, Math.min(y1 - y0, def.maxHeight ?? Infinity)]
}

// The part of a box that isn't the flat background, with a little left around it.
export async function drawn (file, [x, y, w, h], s, edges = false) {
  const left = Math.round(x * s)
  const top = Math.round(y * s)
  const { data, info } = await sharp(file).extract({ left, top, width: Math.round(w * s), height: Math.round(h * s) })
    .resize({ width: Math.round(w) }).removeAlpha().raw().toBuffer({ resolveWithObject: true })
  const at = (i, j) => (j * info.width + i) * 3
  // Its bottom corners say what the background is; a game screen isn't flat.
  const bg = at(2, info.height - 3)
  const other = at(info.width - 3, info.height - 3)
  const differs = (o, p) => Math.abs(data[o] - data[p]) + Math.abs(data[o + 1] - data[p + 1]) + Math.abs(data[o + 2] - data[p + 2]) > 14
  if (differs(bg, other)) return [x, y, w, h]
  // Behind an open overlay the background isn't one colour but fades: there, what
  // counts is a step from one pixel to the next but one.
  const on = edges
    ? (i, j) => (i > 1 && differs(at(i, j), at(i - 2, j))) || (j > 1 && differs(at(i, j), at(i, j - 2)))
    : (i, j) => differs(at(i, j), bg)
  // Blocks of rows with something on them, 12 empty rows or more apart.
  const blocks = []
  for (let j = 0; j < info.height; j++) {
    let n = 0, l = info.width, r = 0
    for (let i = 0; i < info.width; i++) if (on(i, j)) { n++; if (i < l) l = i; if (i > r) r = i }
    if (n < 2) continue
    const b = blocks.at(-1)
    if (b && j - b.y1 <= 12) { b.y1 = j; b.x0 = Math.min(b.x0, l); b.x1 = Math.max(b.x1, r) } else blocks.push({ y0: j, y1: j, x0: l, x1: r })
  }
  // The icon row's grip and the mark on the checked item, under the window, aren't the picture.
  const stray = b => (b.x1 - b.x0 < 24 && b.y1 - b.y0 < 24) || (b.x1 - b.x0 < 90 && b.y1 - b.y0 < 90 && b.y0 > 480)
  while (blocks.length > 1 && stray(blocks.at(-1))) blocks.pop()
  let x0 = Math.min(...blocks.map(b => b.x0)), x1 = Math.max(...blocks.map(b => b.x1))
  let y0 = blocks[0]?.y0 ?? 0, y1 = blocks.at(-1)?.y1 ?? 0
  if (x1 <= x0 || y1 <= y0) return [x, y, w, h]
  x0 = Math.max(0, x0 - 8); y0 = Math.max(0, y0 - 8)
  return [x + x0, y + y0, Math.min(info.width, x1 + 9) - x0, Math.min(info.height, y1 + 9) - y0]
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [dir, only] = process.argv.slice(2)
  const shots = JSON.parse(fs.readFileSync(path.join(LANDING, 'shots.json'), 'utf8'))
  const sizesFile = path.join(LANDING, 'shot-sizes.json')
  const sizes = fs.existsSync(sizesFile) ? JSON.parse(fs.readFileSync(sizesFile, 'utf8')) : {}
  fs.mkdirSync(OUT, { recursive: true })
  let failed = 0
  for (const [name, def] of Object.entries(shots)) {
    if (!def.from || (only && !new RegExp(only).test(name))) continue
    const src = path.join(dir, `${def.from}.webp`)
    // Not every run takes every picture: the others keep the file they have.
    if (!fs.existsSync(src)) continue
    try {
      const meta = await sharp(src).metadata()
      const boxes = JSON.parse(fs.readFileSync(src.replace(/webp$/, 'json'), 'utf8'))
      const pageW = boxes.find(b => b.kind === 'page')?.w ?? 1920
      const s = meta.width / pageW
      const box = cropBox(def, boxes, pageW, meta.height / s)
      if (def.part) {
        const [px, py, pw, ph] = def.part
        box.splice(0, 4, box[0] + PAD + px, box[1] + PAD + py, Math.min(pw, box[2] - PAD - px), Math.min(ph, box[3] - PAD - py))
      }
      box[2] = Math.min(box[2], pageW - box[0])
      box[3] = Math.min(box[3], meta.height / s - box[1])
      const [x, y, w, h] = await drawn(src, box, s, def.crop in CHECK)
      const left = Math.round(x * s)
      const top = Math.round(y * s)
      const img = sharp(src).extract({ left, top, width: Math.min(meta.width - left, Math.round(w * s)), height: Math.min(meta.height - top, Math.round(h * s)) })
      const { data, info } = await img.resize({ width: Math.min(1100, Math.round(w * s)) }).webp({ quality: 82, smartSubsample: true, effort: 5 }).toBuffer({ resolveWithObject: true })
      fs.writeFileSync(path.join(OUT, `${name}.webp`), data)
      sizes[name] = [info.width, info.height]
    } catch (e) { failed++; console.error(`${name}: ${e.message}`) }
  }
  const live = Object.fromEntries(Object.keys(shots).filter(k => sizes[k]).sort().map(k => [k, sizes[k]]))
  fs.writeFileSync(sizesFile, JSON.stringify(live, null, 1).replace(/\[\n\s+(\d+),\n\s+(\d+)\n\s+\]/g, '[$1, $2]') + '\n')
  const missing = Object.keys(shots).filter(k => !live[k])
  console.log(`${Object.keys(live).length} pictures${missing.length ? `, missing: ${missing.join(', ')}` : ''}`)
  if (failed) process.exitCode = 1
}
