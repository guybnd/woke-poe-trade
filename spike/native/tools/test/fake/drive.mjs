// The stand-in game and a made-up app behind it, for a part played with `player`: it answers
// the lines of examples/press.rs `drive`. FAKE_DRIVE is a module whose default export makes the app:
//   ({ game, how, say }) => ({ front, heard (what, rest, at) {} , picture () {} })
// `say` prints a line of the app. `heard` is each key, click and so on, and `at(name)` whether a click was on
// a place last told with `where({ name: [x, y, w, h] })`. `picture` gives the colour of the whole stand-in.
import fs from 'node:fs'
import zlib from 'node:zlib'
import { createInterface } from 'node:readline'
import { pathToFileURL } from 'node:url'

function png (w, h, colour) {
  const table = Array.from({ length: 256 }, (_, n) => { for (let i = 0; i < 8; i++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0 })
  const chunk = (kind, body) => {
    const all = Buffer.concat([Buffer.from(kind, 'latin1'), body]), out = Buffer.alloc(all.length + 8)
    let c = 0xffffffff
    for (const b of all) c = table[(c ^ b) & 255] ^ (c >>> 8)
    out.writeUInt32BE(body.length); all.copy(out, 4); out.writeUInt32BE((c ^ 0xffffffff) >>> 0, all.length + 4)
    return out
  }
  const head = Buffer.alloc(13), row = Buffer.alloc(1 + w * 3)
  head.writeUInt32BE(w); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 2
  for (let x = 0; x < w; x++) row.set(colour, 1 + x * 3)
  return Buffer.concat([Buffer.from('\x89PNG\r\n\x1a\n', 'latin1'), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(Buffer.concat(Array(h).fill(row)))), chunk('IEND', Buffer.alloc(0))])
}

const [title, , shots] = process.argv.slice(2)
// The app's own arguments, for a test that looks.
if (process.env.FAKE_STARTS) fs.appendFileSync(process.env.FAKE_STARTS, JSON.stringify({ args: process.argv.slice(process.argv.indexOf('--') + 2), title, kept: process.env.WOKE_NATIVE_KEPT, home: process.env.WOKE_TEST_HOME }) + '\n')
let places = {}, got = []
const say = line => console.log(`  app: ${line}`)
const tell = {
  game: title.endsWith('2') ? 2 : 1, how: process.env.FAKE_HOW ?? '', say,
  /** The places now: areas, and words with their own (`[[words, place]]` where the same are said twice). */
  where: (areas, words = {}, of = 'overlay') => { places = areas; say(`${of} where ${JSON.stringify({ areas: Object.entries(areas), words: Array.isArray(words) ? words : Object.entries(words) })}`) },
  /** What reaches the game. */
  gets: key => got.push(key)
}
const app = (await import(pathToFileURL(process.env.FAKE_DRIVE).href)).default(tell)
app.front ??= true
say('ready')
createInterface({ input: process.stdin }).on('line', line => {
  const cut = line.indexOf(' '), what = cut < 0 ? line : line.slice(0, cut), rest = cut < 0 ? '' : line.slice(cut + 1)
  const [x, y] = rest.split(' ').map(Number)
  const at = name => { const p = places[name]; return !!p && x >= p[0] && x < p[0] + p[2] && y >= p[1] && y < p[1] + p[3] }
  let told = ''
  if (what === 'front') told = String(app.front)
  else if (what === 'got') { told = got.join(' '); got = [] } else if (what === 'shot') { fs.writeFileSync(`${shots}/${rest}.png`, png(640, 360, app.picture?.() ?? [10, 10, 10])); told = '0 0' }
  // The overlay's own key, as every app of ours has it.
  else if (what === 'key' && rest === 'Shift+Space' && !app.overlay) app.front = !app.front
  else if (what === 'end') { told = String(app.quits ?? true); if (told === 'true') say('the app quits') } else told = app.heard?.(what, rest, at) ?? ''
  console.log(`did ${what} ${told}`)
}).on('close', () => process.exit(0))
