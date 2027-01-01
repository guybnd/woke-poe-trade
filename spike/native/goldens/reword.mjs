// The goldens are what the old app said. Where the owner had words changed since, this puts the new ones into them, so
// the tests still show that nothing but those words is different. After goldens are made again:
//   node goldens/reword.mjs
// `capitals.json`: names that have the game's capitals since 1 January 2027, by file. Only a whole text is that name: the same
// words in a sentence stay, but for a tool's name ("in texts"), and so does what settings keep.
// `reworded.json`: [file, old, new]; `{}` is what the app fills in, the same on both sides and in the same order.
import fs from 'node:fs'
import zlib from 'node:zlib'

const at = f => new URL(f, import.meta.url)
/** Of a list, all of it: a list of tips may have more or fewer than it had. */
const inJson = s => Array.isArray(s) ? JSON.stringify(s) : JSON.stringify(s).slice(1, -1)
const all = JSON.parse(fs.readFileSync(at('reworded.json'), 'utf8'))
const capitals = JSON.parse(fs.readFileSync(at('capitals.json'), 'utf8')), TOOLS = capitals['in texts'], KEPT = /"(?:wmTitle|category|folders|folderOrder|was|words)":\[?$/
delete capitals['in texts']
const tool = new RegExp(`(?<![\\p{L}-])(?:${Object.keys(TOOLS).join('|')})(?!\\p{L}|/| with (?:more|\\\\"))`, 'gu')
for (const file of new Set([...all.map(a => a[0]), ...Object.keys(capitals)])) {
  if (!fs.existsSync(at(file))) { console.log(`${file}: not here`); continue }
  const was = zlib.gunzipSync(fs.readFileSync(at(file))).toString('utf8')
  let now = was, n = 0
  for (const [, from, to] of all.filter(a => a[0] === file)) {
    const some = new RegExp(inJson(from).split('{}').map(p => p.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('((?:[^"\\\\]|\\\\.)*?)'), 'g')
    now = now.replace(some, (_, ...got) => { n++; let i = 0; return inJson(to).replace(/\{\}/g, () => got[i++]) })
  }
  const names = capitals[file]
  if (names) now = now.replace(/"((?:[^"\\]|\\.)*)"(\s*:)?/g, (text, name, key, i) => {
    if (key || KEPT.test(now.slice(Math.max(0, i - 20), i))) return text
    const to = Object.hasOwn(names, name) ? JSON.stringify(names[name]) : text.replace(tool, t => TOOLS[t])
    if (to !== text) n++
    return to
  })
  // A part whose last words went isn't drawn.
  now = now.replaceAll(',{"text":[]}', '')
  if (now !== was) fs.writeFileSync(at(file), zlib.gzipSync(now, { level: 9 }))
  console.log(`${file}: ${n}`)
}
