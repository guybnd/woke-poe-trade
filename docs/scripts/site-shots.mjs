// Crops the website's pictures out of the specs' own snapshots.
//
//   cd testing && WOKE_SITE_SHOTS=.cache/site npx playwright test <specs>
//   cd ../docs && node scripts/site-shots.mjs ../testing/.cache/site
//
// shots.json (docs/.vitepress/theme/landing) says where each picture comes
// from: `from` is "<spec>--<snapshot>", `crop` what to keep: the kinds of box
// to go around ("woke-search", "tooltip"; testing/e2e/site-snap.ts writes
// them), or [x, y, width, height] in the page's 1920x1080. `trim` cuts
// [top, right, bottom, left] off that box. Pictures come out at most 1100 px
// wide, with their sizes in shot-sizes.json.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import sharp from 'sharp'

const here = path.dirname(fileURLToPath(import.meta.url))
const LANDING = path.resolve(here, '../.vitepress/theme/landing')
const OUT = path.resolve(here, '../public/f')
const PAD = 14

export function cropBox (def, boxes, W = 1920, H = 1080) {
  if (Array.isArray(def.crop)) return def.crop
  const kinds = (def.crop ?? '').split(/[\s,]+/).filter(Boolean)
  const on = boxes.filter(b => kinds.includes(b.kind))
  if (!on.length) throw new Error(`no box "${def.crop}" (on screen: ${boxes.map(b => b.kind).join(', ')})`)
  const [t = 0, r = 0, b = 0, l = 0] = def.trim ?? []
  const x0 = Math.max(0, Math.min(...on.map(o => o.x)) - PAD + l)
  const y0 = Math.max(0, Math.min(...on.map(o => o.y)) - PAD + t)
  const x1 = Math.min(W, Math.max(...on.map(o => o.x + o.w)) + PAD - r)
  const y1 = Math.min(H, Math.max(...on.map(o => o.y + o.h)) + PAD - b)
  return [x0, y0, x1 - x0, Math.min(y1 - y0, def.maxHeight ?? Infinity)]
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
      const s = meta.width / 1920
      const [x, y, w, h] = cropBox(def, JSON.parse(fs.readFileSync(src.replace(/webp$/, 'json'), 'utf8')), 1920, meta.height / s)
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
