// What the real marks say for the test's pictures (said.txt, made by said.mjs), for the made-up apps.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { fileURLToPath } from 'node:url'
import { PRICES } from '../parts/over.mjs'

const here = path.dirname(fileURLToPath(import.meta.url)), all = {}
let of = null
for (const l of fs.readFileSync(path.join(here, 'said.txt'), 'utf8').split('\n')) {
  if (l.startsWith('## ')) all[of = l.slice(3)] = []
  else if (/^marks (read|say \{")/.test(l)) all[of].push(l)
}
const none = '"essence":{"card":null,"pins":[]},"expedition":null'
// The trees' marks come from today's page: only where today's app found the tree is known here.
const scenes = JSON.parse(zlib.brotliDecompressSync(fs.readFileSync(path.join(here, '../../../goldens/screen/today.json.br')))).scenes
for (const [name, kind, tree] of [['passive-tree-real-zoomed-out', 'passive', 'build'], ['atlas-tree-real-zoomed-out', 'atlas', 'atlas'], ['atlas-tree-real-zoomed-in', 'atlas', 'atlas']]) {
  const { zoom, ox, oy } = scenes.find(s => s.name === `${name} (${kind})`).is.fit
  all[name] = [`marks say {${none},"trees":${JSON.stringify({ build: null, atlas: null, [tree]: { zoom: zoom / 2, ox: ox / 2, oy: oy / 2, width: 1280, lines: 40, rings: 12, note: '12 to take', under: null } })}}`]
}
/** Lines of the app for a picture. `wrong` changes the last of them. */
export const said = (name, wrong = '') => {
  const lines = [...(all[name] ?? [])], end = lines.length - 1
  const change = f => { for (const i of lines.keys()) lines[i] = lines[i].replace(/^(marks (?:say|read \S+)) (.*)$/, (_, a, b) => { const v = JSON.parse(b); f(v, a); return `${a} ${JSON.stringify(v)}` }) }
  if (wrong === 'unpriced') lines.splice(end, 1)
  if (wrong === 'price') change(v => v.essence?.pins.forEach(p => p.rows.forEach(r => { r[1] = PRICES.Screaming + 1 })))
  if (wrong === 'verdict') change(v => v.essence?.pins.forEach(p => { p.verdict = 'open' }))
  if (wrong === 'place') change(v => v.essence?.pins.forEach(p => { p.at[0] += 0.02 }))
  if (wrong === 'one-less') change(v => { v.essence?.pins.pop(); v.data?.rows?.pop(); v.data?.lines?.pop() })
  if (wrong === 'zoom') change(v => { for (const t of Object.values(v.trees ?? {})) if (t) t.zoom *= 1.02 })
  if (wrong === 'unread') change(v => { if (v.data) v.data.rows?.forEach(r => { r.text = '?' }); if (v.data?.title) v.data.title = 'Sloughed' })
  if (wrong === 'silent') return []
  return lines
}
