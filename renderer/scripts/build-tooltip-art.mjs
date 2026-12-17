// The item tooltip's header bars and section separators, from the game's own
// UI art (art/uiimages1.txt names each piece and where it sits in its .dds).
//
//   node scripts/build-tooltip-art.mjs poe2   -> public/images/item-frame/poe2/
//   node scripts/build-tooltip-art.mjs poe1   -> public/images/item-frame/ (gem art only:
//                                              the other PoE 1 frames came from the trade site)
//
// Writes header-<frame>-<left|middle|right>.png (one line), header-double-<frame>-*.png
// (name and base) and separator-<frame>.png; for PoE 2 also support-socket.png, the
// empty ring a skill gem's tooltip draws per support socket (the Skills panel's). Header heights are scaled to 2x the
// size the tooltip draws them at, so they stay sharp at 200% zoom.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { decodeBcDds, bcFormat } from './dds-bc.mjs'
import { encodePng, decodeDds, resize } from './build-poe2-game-art.mjs'
// The game reader (scripts/game-data, own packages) loads only when the build runs.

const HERE = path.dirname(fileURLToPath(import.meta.url))
const FRAME_DIR = path.join(HERE, '../public/images/item-frame')

// The game's name for a frame -> ours (GameTooltip's frame names; gems share one).
export const FRAMES = { White: 'normal', Magic: 'magic', Rare: 'rare', Unique: 'unique', Currency: 'currency', Gem: 'gem', Quest: 'quest', Foil: 'relic' }
// One line high, two lines high, separator: as drawn at 100% (px), written at 2x.
export const HEIGHTS = { single: 34, double: 54, separator: 8 }
// PoE 2's support socket ring: the Skills panel's empty socket, drawn 24px.
export const SOCKET = { art: 'Art/2DArt/UIImages/InGame/SkillPanel/4K/SkillPanelSocketSupportWhite', file: 'support-socket.png', size: 24 }
// PoE 2's skill tooltip ("SmartHover"): its green title bar (fades out to the
// right), the icon's frame, the green divider and the tabs. As the game ships
// them; the 4K title is 2x the size it's drawn at.
export const SKILL_TIP = [
  ['SmartHover/4K/GemHoverTitle', 'skill-title.png'],
  ['SmartHover/HoverFrameGem', 'skill-icon-frame.png'],
  ['SmartHover/GemHoverDividerGreenBig', 'skill-divider.png'],
  ...['Active', 'Inactive'].flatMap(on => ['Left', 'Center', 'Right'].map(side => [`SmartHover/GemHoverTab${on}${side}`, `skill-tab-${on.toLowerCase()}-${side.toLowerCase()}.png`]))
]

/** Each piece the tooltip uses: { file, art, box } from uiimages1.txt's text. */
export function piecesFrom (uiText, frames = Object.keys(FRAMES)) {
  const at = new Map()
  for (const line of uiText.split(/\r?\n/)) {
    const m = /^"Art\/2DArt\/UIImages\/InGame\/(\w+)"\s+"([^"]+)"\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)/.exec(line)
    if (m) at.set(m[1], { art: m[2], box: m.slice(3, 7).map(Number) })
  }
  const out = []
  for (const f of frames) {
    const name = FRAMES[f]
    for (const side of ['Left', 'Middle', 'Right']) {
      // PoE 2 names its one-line rare and unique bars SingleLine; the plain name is two lines there.
      const plain = at.get(`ItemsHeader${f}${side}`)
      const singleLine = at.get(`ItemsHeader${f}SingleLine${side}`)
      const single = singleLine ?? plain
      // Its two-line normal bar is "DoubleNormal", not "DoubleWhite".
      const double = at.get(`ItemsHeaderDouble${f === 'White' ? 'Normal' : f}${side}`) ?? (singleLine ? plain : undefined)
      if (single) out.push({ file: `header-${name}-${side.toLowerCase()}.png`, height: HEIGHTS.single, ...single })
      if (double) out.push({ file: `header-double-${name}-${side.toLowerCase()}.png`, height: HEIGHTS.double, ...double })
    }
    const sep = at.get(`ItemsSeparator${f}`)
    if (sep) out.push({ file: `separator-${name}.png`, height: HEIGHTS.separator, ...sep })
  }
  return out
}

/** The box of a decoded image, as a new image. */
export function crop (img, [x1, y1, x2, y2]) {
  const src = Buffer.from(img.data.buffer, img.data.byteOffset, img.data.byteLength)
  const w = x2 - x1
  const h = y2 - y1
  const data = Buffer.alloc(w * h * 4)
  for (let y = 0; y < h; y++) src.copy(data, y * w * 4, ((y + y1) * img.width + x1) * 4, ((y + y1) * img.width + x2) * 4)
  return { width: w, height: h, data }
}

async function build (game) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const g = await openGame(game)
  const raw = Buffer.from(await g.file('art/uiimages1.txt'))
  const text = (raw[0] === 0xff && raw[1] === 0xfe ? raw.subarray(2) : raw).toString('utf16le')
  const out = game === 'poe2' ? path.join(FRAME_DIR, 'poe2') : FRAME_DIR
  fs.mkdirSync(out, { recursive: true })
  // PoE 2 draws a gem as its skill tooltip, with no bar; PoE 1 needs only the gem bar.
  const pieces = piecesFrom(text, game === 'poe2' ? Object.keys(FRAMES).filter(f => f !== 'Gem') : ['Gem'])
  for (const p of pieces) {
    const buf = Buffer.from(await g.file(p.art))
    const img = crop(bcFormat(buf) ? decodeBcDds(buf) : decodeDds(buf), p.box)
    const h = p.height * 2
    const scaled = resize(img, Math.max(1, Math.round(img.width * h / img.height)), h)
    fs.writeFileSync(path.join(out, p.file), encodePng(scaled))
    console.log(`${path.relative(FRAME_DIR, path.join(out, p.file))}: ${scaled.width}x${scaled.height}`)
  }
  if (game === 'poe2') {
    const at = text.split(/\r?\n/).find(l => l.startsWith(`"${SOCKET.art}" `))
    const m = at && /^"[^"]*" "([^"]*)" (\d+) (\d+) (\d+) (\d+)/.exec(at)
    if (!m) throw new Error(`${SOCKET.art} is not in uiimages1.txt`)
    const buf = Buffer.from(await g.file(m[1]))
    const img = crop(bcFormat(buf) ? decodeBcDds(buf) : decodeDds(buf), m.slice(2).map(Number))
    fs.writeFileSync(path.join(out, SOCKET.file), encodePng(resize(img, SOCKET.size * 2, SOCKET.size * 2)))
    console.log(`poe2/${SOCKET.file}`)
    for (const [name, file] of SKILL_TIP) {
      const l = text.split(/\r?\n/).find(l => l.startsWith(`"Art/2DArt/UIImages/InGame/${name}" `))
      const p = l && /^"[^"]*" "([^"]*)" (\d+) (\d+) (\d+) (\d+)/.exec(l)
      if (!p) throw new Error(`${name} is not in uiimages1.txt`)
      const b = Buffer.from(await g.file(p[1]))
      fs.writeFileSync(path.join(out, file), encodePng(crop(bcFormat(b) ? decodeBcDds(b) : decodeDds(b), p.slice(2).map(Number))))
      console.log(`poe2/${file}`)
    }
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const game = process.argv[2]
  if (game !== 'poe1' && game !== 'poe2') throw new Error('usage: node scripts/build-tooltip-art.mjs poe1|poe2')
  await build(game)
}
