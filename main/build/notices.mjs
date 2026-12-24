// @ts-check
// Writes THIRD_PARTY_NOTICES.txt: the licence text of everything from outside
// that ships in the app. Most of those licences (MIT, BSD, ISC, OFL, Apache,
// LGPL) ask for their text to travel with every copy.
//
//   node build/notices.mjs          (from main/, after both `npm run build`s)
//
// It reads the npm packages in the app from two places: the renderer's
// dependencies (Vite bundles them) and dist/bundled-packages.json, which
// build/script.mjs writes with what esbuild bundled into main.js. Then it adds
// notices/sources.mjs (ported code, fonts, data, game material). The file goes
// to build/ (electron-builder copies it next to the exe) and into
// renderer/dist, where Settings > Credits shows it.
//
// It fails when a package has no licence it can name, so a new dependency
// can't slip in unlisted.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { SOURCE_GROUPS } from './notices/sources.mjs'

const MAIN = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const ROOT = path.resolve(MAIN, '..')

/** @typedef {{ name: string, version: string, license: string, author: string, dir: string, text: string | null }} Pkg */

const LICENSE_FILE = /^(licen[cs]e|copying|notice)(\.(md|txt|markdown|mit))?$/i

/** @param {string} dir @returns {Pkg} */
export function readPackage (dir) {
  const pj = JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'))
  let license = pj.license ?? (Array.isArray(pj.licenses) ? pj.licenses.map(l => l.type ?? l).join(' OR ') : '')
  if (license && typeof license === 'object') license = license.type
  const files = fs.readdirSync(dir).filter(f => LICENSE_FILE.test(f)).sort()
  const text = files.length ? files.map(f => fs.readFileSync(path.join(dir, f), 'utf8').trim()).join('\n\n') : null
  const author = typeof pj.author === 'string' ? pj.author : (pj.author?.name ?? '')
  return { name: pj.name, version: pj.version, license: String(license || ''), author, dir, text }
}

/** Node's lookup: the nearest node_modules/<name> going up from `from`.
 * @param {string} from @param {string} name */
function resolveDir (from, name) {
  let d = from
  for (;;) {
    const p = path.join(d, 'node_modules', name, 'package.json')
    if (fs.existsSync(p)) return path.dirname(p)
    const up = path.dirname(d)
    if (up === d) return null
    d = up
  }
}

/** Every package `names` pulls in at run time (dependencies and optional
 * dependencies, transitively), starting from the folder `from`.
 * @param {string} from @param {string[]} names @param {Map<string, Pkg>} [seen] */
export function walkDeps (from, names, seen = new Map()) {
  for (const name of names) {
    const dir = resolveDir(from, name)
    if (!dir || seen.has(dir)) continue
    const pkg = readPackage(dir)
    seen.set(dir, pkg)
    const pj = JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'))
    walkDeps(dir, Object.keys({ ...pj.dependencies, ...pj.optionalDependencies }), seen)
  }
  return seen
}

/** The app's npm packages, one per name@version. */
export function appPackages () {
  const seen = new Map()
  const renderer = JSON.parse(fs.readFileSync(path.join(ROOT, 'renderer/package.json'), 'utf8'))
  walkDeps(path.join(ROOT, 'renderer'), Object.keys(renderer.dependencies ?? {}), seen)
  const main = JSON.parse(fs.readFileSync(path.join(MAIN, 'package.json'), 'utf8'))
  walkDeps(MAIN, Object.keys(main.dependencies ?? {}), seen)
  const bundledFile = path.join(MAIN, 'dist/bundled-packages.json')
  if (!fs.existsSync(bundledFile)) throw new Error('dist/bundled-packages.json is missing: run `npm run build` in main/ first')
  for (const rel of JSON.parse(fs.readFileSync(bundledFile, 'utf8'))) {
    const dir = path.resolve(MAIN, rel)
    if (seen.has(dir)) continue
    seen.set(dir, readPackage(dir))
    const pj = JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'))
    walkDeps(dir, Object.keys({ ...pj.dependencies, ...pj.optionalDependencies }), seen)
  }
  const byId = new Map()
  for (const p of seen.values()) byId.set(`${p.name}@${p.version}`, p)
  return [...byId.values()].sort((a, b) => a.name.localeCompare(b.name))
}

/** Packages we can't name a licence for. */
export function unlicensed (pkgs) {
  return pkgs.filter(p => !p.license && !p.text)
}

/** Each source's text, checked: a missing file is an error. */
export function sourceTexts () {
  return SOURCE_GROUPS.map(g => ({
    title: g.title,
    sources: g.sources.map(s => {
      if (s.file && !fs.existsSync(path.join(ROOT, s.file))) throw new Error(`notices: ${s.name}: ${s.file} not found`)
      return { ...s, text: s.file ? fs.readFileSync(path.join(ROOT, s.file), 'utf8').trim() : null }
    })
  }))
}

const RULE = '='.repeat(78)
const THIN = '-'.repeat(78)

/** `keep`: the sources that ship; the native app leaves some out.
 * @param {Pkg[]} pkgs @param {(s: { name: string }) => boolean} [keep] */
export function render (pkgs, keep = () => true) {
  const out = [
    'Woke PoE Trade: third-party notices',
    '',
    'Woke PoE Trade is free software under the MIT licence. It is built on',
    'Awakened PoE Trade by SnosMe and uses the work of many others, listed here',
    'with their licences. Thank you all.',
    ''
  ]
  for (const g of sourceTexts()) {
    const sources = g.sources.filter(keep)
    if (!sources.length) continue
    out.push(RULE, g.title.toUpperCase(), RULE, '')
    for (const s of sources) {
      out.push(`${s.name} (${s.license})`, s.url)
      if (s.notice) out.push('', s.notice)
      if (s.text) out.push('', s.text)
      out.push('', THIN, '')
    }
  }
  out.push(RULE, 'NPM PACKAGES IN THE APP', RULE, '')
  for (const p of pkgs) {
    out.push(`${p.name} ${p.version} (${p.license || 'see text'})`)
    out.push('', p.text ?? `Copyright ${p.author || 'the ' + p.name + ' authors'}. Licensed under ${p.license}; the package ships no licence file.`, '', THIN, '')
  }
  return out.join('\n').replace(/\r\n/g, '\n') + '\n'
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const pkgs = appPackages()
  const missing = unlicensed(pkgs)
  if (missing.length) {
    console.error('notices: no licence found for ' + missing.map(p => `${p.name}@${p.version}`).join(', '))
    process.exit(1)
  }
  const text = render(pkgs)
  fs.writeFileSync(path.join(MAIN, 'build/THIRD_PARTY_NOTICES.txt'), text)
  const rendererDist = path.join(ROOT, 'renderer/dist')
  if (fs.existsSync(rendererDist)) fs.writeFileSync(path.join(rendererDist, 'THIRD_PARTY_NOTICES.txt'), text)
  else console.warn('notices: renderer/dist not found, so Credits won\'t show the texts: run `npm run build` in renderer/ first')
  console.info(`notices: ${pkgs.length} packages, ${SOURCE_GROUPS.reduce((n, g) => n + g.sources.length, 0)} other sources, ${Math.round(text.length / 1024)} KB`)
}
