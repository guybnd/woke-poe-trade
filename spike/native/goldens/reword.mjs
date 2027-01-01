// The goldens are what the old app said. Where the owner had words changed since, this puts the new ones into them, so
// the tests still show that nothing but those words is different. After goldens are made again:
//   node goldens/reword.mjs
// `reworded.json`: [file, old, new]; `{}` is what the app fills in, the same on both sides and in the same order.
import fs from 'node:fs'
import zlib from 'node:zlib'

const at = f => new URL(f, import.meta.url)
/** Of a list, all of it: a list of tips may have more or fewer than it had. */
const inJson = s => Array.isArray(s) ? JSON.stringify(s) : JSON.stringify(s).slice(1, -1)
const all = JSON.parse(fs.readFileSync(at('reworded.json'), 'utf8'))
for (const file of new Set(all.map(a => a[0]))) {
  if (!fs.existsSync(at(file))) { console.log(`${file}: not here`); continue }
  const was = zlib.gunzipSync(fs.readFileSync(at(file))).toString('utf8')
  let now = was, n = 0
  for (const [, from, to] of all.filter(a => a[0] === file)) {
    const some = new RegExp(inJson(from).split('{}').map(p => p.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('((?:[^"\\\\]|\\\\.)*?)'), 'g')
    now = now.replace(some, (_, ...got) => { n++; let i = 0; return inJson(to).replace(/\{\}/g, () => got[i++]) })
  }
  // A part whose last words went isn't drawn.
  now = now.replaceAll(',{"text":[]}', '')
  if (now !== was) fs.writeFileSync(at(file), zlib.gzipSync(now, { level: 9 }))
  console.log(`${file}: ${n}`)
}
