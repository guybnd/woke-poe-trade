// What the loot filter's screens work out, from today's own functions: the
// ruler's stretches, a stack bar's pieces, where labels fall. Plain functions,
// so plain node runs it, from spike/native:
//   node --experimental-strip-types goldens/loot/screens.mjs
import { registerHooks } from 'node:module'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
const here = path.dirname(fileURLToPath(import.meta.url))
const src = path.resolve(here, '../../../../renderer/src')
registerHooks({
  resolve (id, ctx, next) {
    if (id.startsWith('@/') || (id.startsWith('.') && !/\.\w+$/.test(id))) {
      const base = id.startsWith('@/') ? path.join(src, id.slice(2)) : path.resolve(path.dirname(fileURLToPath(ctx.parentURL)), id)
      const file = [base + '.ts', path.join(base, 'index.ts')].find(f => fs.existsSync(f))
      if (file) return { url: pathToFileURL(file).href, shortCircuit: true }
    }
    return next(id, ctx)
  }
})
const from = f => import(pathToFileURL(path.join(src, 'web/woke/loot-filter', f)).href)
const { tilesOf } = await from('price-scale.ts')
const { stackSegs, segWidths, segText } = await from('stack-bar.ts')
const { layoutLabels } = await from('shower.ts')

const least = (s, ghost) => ghost || s < 1 || s > 4 ? 0.8 : 5 + s
const tiles = [
  [[0.5, 1, 3, 10, 60], [0.5, 1, 3, 10, 60], 0.1, 150], [[2.4, 2.4, 3, 10, 60], [0.5, 1, 3, 10, 60], 0.1, 150], [[20, 20, 20, 20, 60], [0.5, 1, 3, 10, 60], 0.1, 150],
  [[1, 500, 3000, 10000, 50000], [1, 500, 3000, 10000, 50000], 0.5, 100000], [[0.01, 0.02, 0.03, 0.04, 900], [0.01, 0.02, 0.03, 0.04, 900], 0.005, 1200]
].map(([starts, own, lo, hi]) => {
  const t = tilesOf(starts, { width: 100, minPx: least, lo, hi, own })
  const at = [lo, 0.7, 2.5, 7, 40, 8000, hi]
  return { starts, own, lo, hi, tiles: t.tiles.map(x => [x.step, x.ghost, x.a, x.b]), joins: t.joins.map(j => [j.step, j.handle, j.value, j.x]), x: at.map(v => [v, t.x(v)]), v: [0, 10, 33, 71, 100].map(x => [x, t.v(x)]) }
})
const names = ['Hidden', 'Small', 'Normal', 'Medium', 'Big', 'Tink']
const segs = [[[1, 5, null, null, null], [], 20], [[3, 8, 20, 40, null], [2], 40], [[null, null, null, null, null], [], 10], [[1, 1, 1, 1, 1], [], 1], [[2, 2, 7, null, null], [1, 3], 5000]].map(([stacks, off, full]) => {
  const s = stackSegs(stacks, off, full)
  return { stacks, off, full, segs: s, widths: segWidths(s), texts: s.map(x => segText(x, names)) }
})
const falls = []
for (const [n, width] of [[8, 340], [29, 334], [60, 260]]) for (const seed of [1, 2, 9]) {
  const sizes = Array.from({ length: n }, (_, i) => ({ w: 60 + i * 37 % 130, h: 18 + i % 3 * 4 }))
  falls.push({ sizes: sizes.map(s => [s.w, s.h]), width, seed, ...layoutLabels(sizes, width, 200, seed, 36) })
}
fs.writeFileSync(path.join(here, 'screens.json'), JSON.stringify({ tiles, segs, falls }))
