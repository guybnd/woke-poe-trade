// Writes THIRD_PARTY_NOTICES.txt for the native app: the licence text of
// everything from outside that ships in it. As main/build/notices.mjs does for
// today's app, with the Rust crates in place of what only Electron needs.
//
//   node packaging/notices.mjs <folder of the app, with page/ in it>
//
//   node packaging/notices.mjs --check     writes nothing: would it work?
//
// Fails when a crate names no licence.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { render, unlicensed, walkDeps } from '../../../main/build/notices.mjs'

const NATIVE = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const ROOT = path.resolve(NATIVE, '../..')
const TARGET = 'x86_64-pc-windows-msvc'
const RULE = '='.repeat(78)
const THIN = '-'.repeat(78)
const LICENCE = /^(licen[cs]e|copying|notice|unlicense)/i

const same = (a) => a.replace(/\r\n/g, '\n').trim()

/** Every crate that ends up in the programs, ours left out. */
export function crates () {
  const meta = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--filter-platform', TARGET, '--manifest-path', path.join(NATIVE, 'Cargo.toml')], { maxBuffer: 1 << 28, encoding: 'utf8' }))
  const nodes = new Map(meta.resolve.nodes.map(n => [n.id, n]))
  const start = meta.packages.filter(p => p.name === 'woke-app' || p.name === 'woke-install').map(p => p.id)
  const seen = new Set()
  for (const todo = [...start]; todo.length;) {
    const id = todo.pop()
    if (seen.has(id)) continue
    seen.add(id)
    // Neither for tests nor for building only.
    for (const d of nodes.get(id).deps) if (d.dep_kinds.some(k => k.kind == null)) todo.push(d.pkg)
  }
  return meta.packages.filter(p => seen.has(p.id) && !p.name.startsWith('woke-')).map((p) => {
    const dir = path.dirname(p.manifest_path)
    const files = fs.readdirSync(dir, { withFileTypes: true }).filter(f => f.isFile() && LICENCE.test(f.name)).map(f => f.name)
    if (p.license_file && !files.includes(p.license_file) && fs.existsSync(path.join(dir, p.license_file))) files.push(p.license_file)
    return { name: p.name, version: p.version, license: p.license ?? (p.license_file ? 'see text' : ''), url: p.repository ?? '', authors: p.authors.join(', '), texts: files.sort().map(f => same(fs.readFileSync(path.join(dir, f), 'utf8'))) }
  }).sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version))
}

/** The C code beside them. */
const LIBRARIES = [
  { name: 'Tesseract', license: 'Apache-2.0', url: 'https://github.com/tesseract-ocr/tesseract', file: 'crates/screen/vendor/tesseract/LICENSE' },
  { name: 'Leptonica', license: 'BSD-2-Clause', url: 'http://www.leptonica.org/', file: 'crates/screen/vendor/leptonica/leptonica-license.txt' }
]

/** Most crates carry the same few texts: each is printed once, and pointed at. */
export function nativePart (list) {
  const out = [RULE, 'LIBRARIES IN THE NATIVE APP', RULE, '']
  for (const l of LIBRARIES) out.push(`${l.name} (${l.license})`, l.url, '', same(fs.readFileSync(path.join(NATIVE, l.file), 'utf8')), '', THIN, '')
  out.push(RULE, 'RUST CRATES IN THE NATIVE APP', RULE, '')
  const texts = new Map()
  for (const c of list) {
    const which = c.texts.map((t) => { if (!texts.has(t)) texts.set(t, texts.size + 1); return `text ${texts.get(t)}` })
    out.push(`${c.name} ${c.version} (${c.license})${c.url ? ` ${c.url}` : ''}`, which.length ? `    ${which.join(', ')} below` : `    Copyright ${c.authors || `the ${c.name} authors`}; the crate ships no licence file.`)
  }
  out.push('')
  for (const [text, n] of texts) out.push(THIN, `TEXT ${n}`, THIN, '', text, '')
  return out.join('\n') + '\n'
}

/** Today's list without what only Electron needs. */
const NOT_HERE = /^(electron-overlay-window|uiohook-napi|libuiohook|GNU General Public License|OpenCV and Tesseract)/
function todaysPart () {
  const seen = walkDeps(path.join(ROOT, 'renderer'), Object.keys(JSON.parse(fs.readFileSync(path.join(ROOT, 'renderer/package.json'), 'utf8')).dependencies ?? {}))
  const pkgs = [...new Map([...seen.values()].map(p => [`${p.name}@${p.version}`, p])).values()].sort((a, b) => a.name.localeCompare(b.name))
  const missing = unlicensed(pkgs)
  if (missing.length) throw new Error('no licence found for ' + missing.map(p => p.name).join(', '))
  return render(pkgs, s => !NOT_HERE.test(s.name))
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const app = process.argv[2]
  if (!app) throw new Error('which folder?')
  const list = crates()
  const missing = list.filter(c => !c.license && !c.texts.length)
  if (missing.length) throw new Error('no licence found for ' + missing.map(c => c.name).join(', '))
  const text = todaysPart() + nativePart(list)
  if (app !== '--check') fs.writeFileSync(path.join(app, 'THIRD_PARTY_NOTICES.txt'), text)
  // Settings › Credits shows it from there.
  if (fs.existsSync(path.join(app, 'page'))) fs.writeFileSync(path.join(app, 'page/THIRD_PARTY_NOTICES.txt'), text)
  console.info(`notices: ${list.length} crates, ${Math.round(text.length / 1024)} KB`)
}
