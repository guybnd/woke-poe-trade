// Listed items as game text: today's pobItemText over the tooltips saved in
// net-*.ndjson.gz, for table/pob.rs. Plain node 22, from spike/native:
//   node --experimental-strip-types goldens/net/item-text-golden.mjs
import fs from 'fs'
import os from 'os'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { fileURLToPath, pathToFileURL } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const src = path.join(here, '../../../../renderer/src')
const consts = fs.readFileSync(path.join(src, 'parser/advanced-mod-desc.ts'), 'utf8').match(/^export const SIDELESS_.*$/gm).join('\n')
const code = fs.readFileSync(path.join(src, 'web/woke/pob-builds/item-text.ts'), 'utf8').replace(/^import .*'@\/parser\/advanced-mod-desc'$/m, consts)
const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'item-text-')), 'item-text.ts')
fs.writeFileSync(file, code)
const { pobItemText } = await import(pathToFileURL(file).href)

const out = []
for (const game of ['poe1', 'poe2']) {
  const seen = new Set()
  for (const line of gunzipSync(fs.readFileSync(path.join(here, `net-${game}.ndjson.gz`))).toString().split('\n')) {
    if (!line) continue
    const c = JSON.parse(line)
    const [item, tip] = [c.ask?.item ?? c.in?.item ?? c.i?.item, (c.answer ?? c.out ?? c.o)?.tip]
    if (!item || !tip?.name || !tip.mods || seen.size >= 400) continue
    const text = pobItemText(tip)
    if (seen.has(text)) continue
    seen.add(text)
    out.push(JSON.stringify({ item, text }))
  }
}
fs.writeFileSync(path.join(here, 'item-text.ndjson.gz'), gzipSync(out.join('\n') + '\n', { level: 9 }))
console.log(`${out.length} texts`)
