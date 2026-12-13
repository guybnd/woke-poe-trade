// The PoE 2 passive tree's art, read from the game's own files: every node's
// icon, the node frames (small, attribute, notable, keystone, jewel socket,
// ascendancy), the medallion in the middle of the tree and the background
// tile. Packed into sprite sheets in public/images/poe2-tree with art.json
// saying where each picture sits; BuildTreePoe2.vue draws from them.
//
//   node scripts/build-poe2-tree-art.mjs [--check] [--cdn]
//
// Reads the Steam install by default; --cdn reads GGG's patch servers instead.
// --check: report, write nothing. Rerun after a patch adds passives (the tree
// file, public/data/poe2/passive-tree.json, names each node's icon).
//
// Sizes are in tree units, the coordinates of passive-tree.json: the frames
// keep the game's own proportions (its 4K pictures, 0.745 tree units a pixel),
// icons the sizes the game draws them at. Sheets hold half a pixel a tree
// unit, about as sharp as PoE 1's tree art. Icons are square in the game
// files; the game draws them round inside their frame, so they're cut round.
//
// The middle of the tree shows the build's ascendancy picture, else its
// class's: the game's round illustrations (Ascendancy and Characters tables,
// PassiveTreeImage), saved as JPEGs in public/images/poe2-tree/middle and
// loaded only when a build shows one.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { decodeBcDds } from './dds-bc.mjs'
import { encodePng, resize } from './build-poe2-game-art.mjs'
import { encodeJpeg } from './jpeg-encode.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const TREE = path.join(HERE, '../public/data/poe2/passive-tree.json')
const OUT_DIR = path.join(HERE, '../public/images/poe2-tree')
export const ART_URL = 'images/poe2-tree/'

// Sheet pixels a tree unit: about PoE 1's tree sheets (0.3835).
export const SCALE = 0.4
// Tree units a pixel of the game's 4K interface pictures (a notable frame is
// 204 px there and 152 units on the tree).
const UNITS_4K = 152 / 204
const SHEET_WIDTH = 2048

// Icon size by node kind, in tree units (the game's: a keystone's icon is 136).
export const ICON_SIZE = { small: 68, notable: 98, keystone: 136 }

const UI = 'Art/2DArt/UIImages/InGame/4K/'
// key -> the 4K interface picture it's cut from.
export const FRAMES = {
  smallOff: 'PassiveSkillScreenPassiveFrameNormal',
  smallOn: 'PassiveSkillScreenPassiveFrameActive',
  plusOff: 'PassiveSkillScreenPlusFrameNormal',
  plusOn: 'PassiveSkillScreenPlusFrameActive',
  notableOff: 'PassiveSkillScreenNotableFrameNormal',
  notableOn: 'PassiveSkillScreenNotableFrameActive',
  keystoneOff: 'PassiveSkillScreenKeystoneFrameNormal',
  keystoneOn: 'PassiveSkillScreenKeystoneFrameActive',
  jewelOff: 'PassiveSkillScreenJewelSocketNormal',
  jewelOn: 'PassiveSkillScreenJewelSocketActive',
  ascSmallOff: 'PassiveSkillScreenAscendancyFrameSmallNormal',
  ascSmallOn: 'PassiveSkillScreenAscendancyFrameSmallAllocated',
  ascLargeOff: 'PassiveSkillScreenAscendancyFrameLargeNormal',
  ascLargeOn: 'PassiveSkillScreenAscendancyFrameLargeAllocated',
  ascStart: 'PassiveSkillScreenAscendancyMiddle'
}
// The medallion the class starts sit on, in the middle of the tree: 4000 units
// across (class starts sit about 1470 from the middle, on its patterned band).
// Kept at the game's own size (710 px), as sharp as it comes.
const CENTRE = { picture: 'PassiveSkillScreenStartNodeBackgroundInactive', units: 4000 }
// The middle pictures: tree units across (the medallion's inner ring, 2 x
// tree-paint.ts's MIDDLE_RADIUS) and pixels saved, about 0.3 a unit.
export const MIDDLE = { units: 2580, px: 768, quality: 80 }
const BACKGROUND = { picture: 'Art/2DArt/UIImages/Common/4K/Background2', px: 128 }

/** Which icon size a node draws at; null: none (masteries, jewel sockets, nameless). */
export function iconSizeOf (node) {
  if (!node.icon || node.kind === 'mastery' || node.kind === 'jewel' || node.kind === 'ascstart') return null
  if (node.kind === 'keystone') return 'keystone'
  if (node.kind === 'notable' || node.kind === 'start') return 'notable'
  return 'small'
}

export const iconKey = (size, icon) => `${size}:${icon}`

/**
 * Every icon the tree draws, as { key, icon, size }, in a stable order: the
 * nodes' own, and the icons a class or ascendancy reads some nodes with
 * (Witch's over Sorceress's, Abyssal Lich's over Lich's), at that node's size.
 */
export function iconsOf (tree) {
  const out = new Map()
  const add = (size, icon) => {
    const key = iconKey(size, icon)
    if (!out.has(key)) out.set(key, { key, icon, size })
  }
  const byId = new Map(tree.nodes.map(n => [n.id, n]))
  for (const n of tree.nodes) {
    const size = iconSizeOf(n)
    if (size) add(size, n.icon)
  }
  const swaps = (tree.classes ?? []).flatMap(c => [c.overrides ?? {}, ...(c.ascendancies ?? []).map(a => a.overrides ?? {})])
  for (const map of swaps) {
    for (const [id, overrideId] of Object.entries(map)) {
      const n = byId.get(Number(id))
      const icon = tree.overrides?.[overrideId]?.icon
      const size = n && icon ? iconSizeOf({ ...n, icon }) : null
      if (size) add(size, icon)
    }
  }
  return [...out.values()].sort((a, b) => a.key < b.key ? -1 : a.key > b.key ? 1 : 0)
}

/** UIImages lines: "name" "file" x0 y0 x1 y1 -> name -> { file, x, y, w, h }. */
export function readUiImages (text) {
  const out = new Map()
  for (const line of text.split(/\r?\n/)) {
    const m = /^"([^"]+)"\s+"([^"]+)"\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)/.exec(line)
    if (!m) continue
    const [x0, y0, x1, y1] = m.slice(3).map(Number)
    out.set(m[1], { file: m[2], x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
  }
  return out
}

export function crop (img, x, y, w, h) {
  const data = new Uint8Array(w * h * 4)
  for (let row = 0; row < h; row++) data.set(img.data.subarray(((y + row) * img.width + x) * 4, ((y + row) * img.width + x + w) * 4), row * w * 4)
  return { width: w, height: h, data }
}

/** Clears everything outside the circle the picture's square holds, with a soft edge. */
export function cutRound (img) {
  const { width: w, height: h, data } = img
  const r = Math.min(w, h) / 2
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const d = Math.hypot(x + 0.5 - w / 2, y + 0.5 - h / 2)
      const k = Math.max(0, Math.min(1, r - d + 0.5))
      const i = (y * w + x) * 4 + 3
      data[i] = Math.round(data[i] * k)
    }
  }
  return img
}

/** Shelf-packs pictures (each { key, img }) into one sheet: { width, height, coords }. */
export function pack (items, width = SHEET_WIDTH) {
  const sorted = [...items].sort((a, b) => b.img.height - a.img.height || (a.key < b.key ? -1 : 1))
  const coords = {}
  let x = 0; let y = 0; let shelf = 0
  for (const it of sorted) {
    const { width: w, height: h } = it.img
    if (x + w > width) { y += shelf + 1; x = 0; shelf = 0 }
    coords[it.key] = [x, y, w, h]
    x += w + 1
    shelf = Math.max(shelf, h)
  }
  const height = y + shelf
  const data = new Uint8Array(width * height * 4)
  for (const it of sorted) {
    const [cx, cy, w, h] = coords[it.key]
    for (let row = 0; row < h; row++) data.set(it.img.data.subarray(row * w * 4, (row + 1) * w * 4), ((cy + row) * width + cx) * 4)
  }
  return { width, height, data, coords }
}

async function main () {
  const check = process.argv.includes('--check')
  const tree = JSON.parse(fs.readFileSync(TREE, 'utf8'))
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe2', process.argv.includes('--cdn') ? {} : { steam: true })
  const picture = async (file) => decodeBcDds(Buffer.from(await game.file(file)))
  const ui = readUiImages(Buffer.from(await game.file('Art/UIImages1.txt')).toString('utf16le'))
  const uiPicture = async (name) => {
    const at = ui.get(name)
    if (!at) throw new Error(`${name} isn't in UIImages1.txt`)
    const img = await picture(at.file)
    return crop(img, at.x, at.y, Math.min(at.w, img.width - at.x), Math.min(at.h, img.height - at.y))
  }

  // Icons.
  const icons = iconsOf(tree)
  const iconItems = []
  const failed = []
  for (const it of icons) {
    try {
      const img = await picture(it.icon.replace(/\.png$/i, '.dds'))
      const px = Math.round(ICON_SIZE[it.size] * SCALE)
      iconItems.push({ key: it.key, img: cutRound(resize(img, px, px)) })
    } catch (e) {
      failed.push(`${it.icon}: ${e.message}`)
    }
  }
  const iconSheet = pack(iconItems)

  // Frames, the medallion.
  const frameItems = []
  const frameUnits = {}
  for (const [key, name] of Object.entries(FRAMES)) {
    const img = await uiPicture(UI + name)
    const uw = img.width * UNITS_4K; const uh = img.height * UNITS_4K
    frameUnits[key] = [Math.round(uw), Math.round(uh)]
    frameItems.push({ key, img: resize(img, Math.round(uw * SCALE), Math.round(uh * SCALE)) })
  }
  const centreImg = await uiPicture(UI + CENTRE.picture)
  frameItems.push({ key: 'centre', img: centreImg })
  frameUnits.centre = [CENTRE.units, CENTRE.units]
  const frameSheet = pack(frameItems)

  const bgImg = await uiPicture(BACKGROUND.picture)
  const bg = resize(bgImg, BACKGROUND.px, BACKGROUND.px)

  // The middle pictures, by ascendancy id and by "class:" + class name.
  const middleFiles = new Map()
  const middleKeys = []
  const addMiddle = (key, file) => {
    if (!file) return
    const name = path.basename(file).replace(/\.dds$/i, '.jpg')
    middleFiles.set(name, file)
    middleKeys.push([key, name])
  }
  const known = new Set(tree.classes.flatMap(c => c.ascendancies.filter(a => a.name).map(a => a.id)))
  for (const r of await game.table('Ascendancy', ['Id', 'PassiveTreeImage'])) if (known.has(r.Id)) addMiddle(r.Id, r.PassiveTreeImage)
  const classNames = new Set(tree.classes.map(c => c.name))
  for (const r of await game.table('Characters', ['Name', 'PassiveTreeImage'])) if (classNames.has(r.Name)) addMiddle(`class:${r.Name}`, r.PassiveTreeImage)
  const middleOut = []
  for (const [name, file] of middleFiles) {
    try {
      middleOut.push([name, encodeJpeg(resize(await picture(file), MIDDLE.px, MIDDLE.px), MIDDLE.quality)])
    } catch (e) {
      failed.push(`${file}: ${e.message}`)
    }
  }
  // Only pictures that were written.
  const written = new Set(middleOut.map(([name]) => name))
  const middle = Object.fromEntries(middleKeys.filter(([, name]) => written.has(name)).map(([key, name]) => [key, `${ART_URL}middle/${name}`]))

  const art = {
    source: `game files ${game.version} (${game.source})`,
    tree: tree.version,
    sheets: {
      icons: { url: `${ART_URL}icons.png`, coords: iconSheet.coords },
      frames: { url: `${ART_URL}frames.png`, coords: frameSheet.coords },
      background: { url: `${ART_URL}background.png` }
    },
    // Tree units each frame covers, [width, height].
    frames: frameUnits,
    icons: ICON_SIZE,
    middle
  }
  console.log(`game: ${game.version} (${game.source}); ${iconItems.length}/${icons.length} icons (${iconSheet.width}x${iconSheet.height}), ${frameItems.length} frames (${frameSheet.width}x${frameSheet.height}), ${middleOut.length} middle pictures for ${Object.keys(middle).length} classes and ascendancies`)
  if (failed.length) {
    console.log(`icons that failed (${failed.length}): ${failed.join(' | ')}`)
    process.exitCode = 1
  }
  if (check) return
  fs.mkdirSync(OUT_DIR, { recursive: true })
  fs.writeFileSync(path.join(OUT_DIR, 'icons.png'), encodePng(iconSheet))
  fs.writeFileSync(path.join(OUT_DIR, 'frames.png'), encodePng(frameSheet))
  fs.writeFileSync(path.join(OUT_DIR, 'background.png'), encodePng(bg))
  const middleDir = path.join(OUT_DIR, 'middle')
  fs.rmSync(middleDir, { recursive: true, force: true })
  fs.mkdirSync(middleDir, { recursive: true })
  for (const [name, jpg] of middleOut) fs.writeFileSync(path.join(middleDir, name), jpg)
  console.log(`middle pictures: ${middleOut.reduce((s, [, j]) => s + j.length, 0)} bytes`)
  fs.writeFileSync(path.join(OUT_DIR, 'art.json'), JSON.stringify(art) + '\n')
  for (const f of ['icons.png', 'frames.png', 'background.png', 'art.json']) console.log(`${f}: ${fs.statSync(path.join(OUT_DIR, f)).size} bytes`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
