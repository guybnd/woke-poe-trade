// Puts the art and fonts of today's app in out/assets, for the native app to read.
// Images are copied as they are. Inter ships as woff, which DirectWrite can't read from
// memory, so it is unpacked to plain OpenType.
// --if-changed: only when something it is made from is different since the last time.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const renderer = path.resolve(here, '../../../../renderer')
const out = path.resolve(here, '../../out/assets')

function unwoff (b) {
  if (b.readUInt32BE(0) !== 0x774F4646) throw new Error('not a woff file')
  const n = b.readUInt16BE(12)
  const tables = []
  for (let i = 0; i < n; i++) {
    const o = 44 + i * 20
    const [offset, comp, orig, sum] = [4, 8, 12, 16].map(k => b.readUInt32BE(o + k))
    const raw = b.subarray(offset, offset + comp)
    const data = comp < orig ? zlib.inflateSync(raw) : raw
    if (data.length !== orig) throw new Error('bad table length')
    tables.push({ tag: b.readUInt32BE(o), sum, data })
  }
  const pow = Math.floor(Math.log2(n))
  const head = Buffer.alloc(12 + n * 16)
  head.writeUInt32BE(b.readUInt32BE(4), 0)
  head.writeUInt16BE(n, 4)
  head.writeUInt16BE(16 << pow, 6)
  head.writeUInt16BE(pow, 8)
  head.writeUInt16BE(n * 16 - (16 << pow), 10)
  const parts = [head]
  let at = head.length
  tables.forEach((t, i) => {
    const o = 12 + i * 16
    head.writeUInt32BE(t.tag, o)
    head.writeUInt32BE(t.sum, o + 4)
    head.writeUInt32BE(at, o + 8)
    head.writeUInt32BE(t.data.length, o + 12)
    const pad = Buffer.alloc((4 - t.data.length % 4) % 4)
    parts.push(t.data, pad)
    at += t.data.length + pad.length
  })
  return Buffer.concat(parts)
}

// The fonts come with npm. A worktree without its own node_modules takes them from another one.
const worktrees = () => execFileSync('git', ['worktree', 'list', '--porcelain'], { cwd: here, encoding: 'utf8' }).split('\n').filter(l => l.startsWith('worktree ')).map(l => path.join(l.slice(9).trim(), 'renderer'))
const wanted = ['@fontsource/inter', '@fontsource/jetbrains-mono', '@fortawesome/fontawesome-free'], has = r => wanted.every(w => fs.existsSync(path.join(r, 'node_modules', w)))
const npm = path.join(has(renderer) ? renderer : worktrees().find(has) ?? renderer, 'node_modules')

// What git has of all this is made from, and what isn't committed yet.
const from = ['public/images', 'src/assets/font', 'package-lock.json'].map(f => path.join(renderer, f)).concat(here), note = out + '.from'
function made () {
  const git = (...a) => execFileSync('git', ['ls-files', ...a, '--', ...from], { cwd: here, encoding: 'utf8', maxBuffer: 1 << 28 })
  const loose = git('-mo', '--exclude-standard').split('\n').filter(Boolean).map(f => { const s = fs.statSync(path.resolve(here, f), { throwIfNoEntry: false }); return `${f} ${s?.size} ${s?.mtimeMs}` })
  return createHash('sha256').update(git('-s') + loose.join('\n')).digest('hex')
}
let now; try { now = made() } catch {}
if (process.argv.includes('--if-changed') && now && fs.existsSync(path.join(out, 'fonts')) && fs.existsSync(note) && fs.readFileSync(note, 'utf8') === now) process.exit()
if (!has(path.dirname(npm))) throw new Error('No fonts here: run "npm ci" in renderer first.')
fs.rmSync(note, { force: true })
fs.rmSync(out, { recursive: true, force: true })
fs.mkdirSync(path.join(out, 'fonts'), { recursive: true })
const inter = path.join(npm, '@fontsource/inter/files')
for (const w of [400, 500, 600, 700]) {
  fs.writeFileSync(path.join(out, `fonts/Inter-${w}.ttf`), unwoff(fs.readFileSync(path.join(inter, `inter-latin-${w}-normal.woff`))))
}
const mono = path.join(npm, '@fontsource/jetbrains-mono/files/jetbrains-mono-latin-400-normal.woff')
fs.writeFileSync(path.join(out, 'fonts/JetBrainsMono-400.ttf'), unwoff(fs.readFileSync(mono)))
for (const f of ['Regular', 'SmallCaps', 'Bold', 'Italic']) {
  fs.copyFileSync(path.join(renderer, `src/assets/font/Fontin-${f}-Hinted.ttf`), path.join(out, `fonts/Fontin-${f}.ttf`))
}
fs.copyFileSync(path.join(npm, '@fortawesome/fontawesome-free/webfonts/fa-solid-900.ttf'), path.join(out, 'fonts/icons.ttf'))
fs.copyFileSync(path.join(npm, '@fortawesome/fontawesome-free/webfonts/fa-regular-400.ttf'), path.join(out, 'fonts/icons-outline.ttf'))
const images = path.join(renderer, 'public/images')
for (const d of ['poe-ui', 'maps', 'poe2-ui', 'item-frame', 'poe2-gem-art', 'poe2-skill-icons', 'quest-art', 'poe2-art', 'art', 'runeshape', 'app-icons', 'tag-icons', 'timeless', 'legacy', 'bestiary']) fs.cpSync(path.join(images, d), path.join(out, 'images', d), { recursive: true, filter: s => !s.endsWith('.md') })
fs.cpSync(path.join(images, 'poe2'), path.join(out, 'images/poe2'), { recursive: true, filter: s => !/\.\w+$/.test(s) || /(chaos|divine|exa)\.png$/.test(s) })
for (const f of fs.readdirSync(images)) if (/\.(png|webp|svg|jpg)$/.test(f)) fs.copyFileSync(path.join(images, f), path.join(out, 'images', f))
if (now) fs.writeFileSync(note, now)
console.log('assets in', out)
