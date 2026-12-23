// Refreshes the app's spare copies of tree art and the atlas tree
// (renderer/public/spare-tree), used only when the live ones can't be
// downloaded. Run it after a league changes either tree:
//   npm run spare-tree
// The atlas tree is GGG's own export, minus the art sizes the app never
// draws. The passive tree's sheets are those data/tree/passive-tree.json names.
// @ts-check
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../..')
const OUT = path.join(ROOT, 'renderer/public/spare-tree')
const LIST = path.join(ROOT, 'renderer/src/web/woke/pob-builds/spare-sheets.json')
const EXPORT = 'https://raw.githubusercontent.com/grindinggear/atlastree-export/master/'
// The size atlas-tree.ts draws, and the sheets it reads.
const ZOOM = '0.3835'
const KINDS = ['normalActive', 'notableActive', 'keystoneActive', 'wormholeActive', 'normalInactive', 'notableInactive', 'keystoneInactive', 'wormholeInactive', 'mastery', 'frame', 'groupBackground', 'background']

/** @param {string} url */
async function get (url) {
  const res = await fetch(url, { signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
  return Buffer.from(await res.arrayBuffer())
}
/** @param {string} url its file name with the version after the "?" */
const versioned = url => url.split('/').at(-1) ?? ''
/** @param {string} url */
const nameOf = url => versioned(url).split('?')[0]

const atlas = JSON.parse((await get(`${EXPORT}data.json`)).toString('utf8'))
atlas.sprites = Object.fromEntries(KINDS.filter(k => atlas.sprites[k]?.[ZOOM]).map(k => [k, { [ZOOM]: atlas.sprites[k][ZOOM] }]))
const atlasSheets = Object.values(atlas.sprites).map(s => s[ZOOM].filename)
const passive = JSON.parse(fs.readFileSync(path.join(ROOT, 'renderer/public/data/tree/passive-tree.json'), 'utf8'))
const passiveSheets = Object.values(passive.sprites).map(s => s.url)

/** @type {Map<string, { version: string, data: Buffer }>} */
const sheets = new Map()
for (const url of new Set([...atlasSheets, ...passiveSheets])) {
  const name = nameOf(url)
  const had = sheets.get(name)
  if (had && had.version !== versioned(url)) throw new Error(`The two trees use different versions of ${name}`)
  if (!had) sheets.set(name, { version: versioned(url), data: await get(atlasSheets.includes(url) ? `${EXPORT}assets/${name}` : url) })
}

fs.rmSync(OUT, { recursive: true, force: true })
fs.mkdirSync(path.join(OUT, 'assets'), { recursive: true })
fs.writeFileSync(path.join(OUT, 'data.json'), JSON.stringify(atlas))
for (const [name, { data }] of sheets) fs.writeFileSync(path.join(OUT, 'assets', name), data)
fs.writeFileSync(LIST, JSON.stringify([...sheets.values()].map(s => s.version).sort(), null, 2) + '\n')
console.log(`Spare trees: ${sheets.size} sheets, ${Math.round([...sheets.values()].reduce((n, s) => n + s.data.length, 0) / 1024)} KB`)
