// The site's content files, read and written for the editor (model.js).
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import { GAMES } from './model.js'

export const LANDING = new URL('../../.vitepress/theme/landing/', import.meta.url)
const FEATURES_JS = new URL('features.js', LANDING)
const SITE_JS = new URL('site.js', LANDING)
// The texts at the top of the page, by their name in site.js.
const PAGE = { tagline: 'TAGLINE', lead: 'LEAD', pcNote: 'PC_NOTE', phoneNote: 'PHONE_NOTE', how: 'HOW' }

export async function readSite () {
  const [f, site] = await Promise.all([import(FEATURES_JS), import(SITE_JS)])
  return { HEADLINES: f.HEADLINES, FEATURES: f.FEATURES, page: Object.fromEntries(Object.entries(PAGE).map(([k, name]) => [k, site[name]])) }
}

const q = (s) => `'${s.replaceAll('\\', '\\\\').replaceAll('\'', '\\\'').replace(/\s*\n\s*/g, ' ')}'`
const list = (a) => `[${a.map(q).join(', ')}]`
const texts = (o) => Object.entries(o).filter(([, v]) => v !== undefined).map(([k, v]) => `${k}: ${q(v)}`).join(', ')

function headline ({ id, subs }, { name, line, step, off }) {
  const base = (t) => t.both ?? t.poe1
  const poe2 = texts({ name: name.poe2, line: line.poe2 })
  return `  { id: ${q(id)}, step: ${q(step)}, name: ${q(base(name))},${off.length ? ` off: ${list(off)},` : ''}
    line: ${q(base(line))},
${poe2 && `    poe2: { ${poe2} },\n`}    subs: [
${subs.map(s => `      [${q(s.name)}, ${list(s.ids)}${s.off.length ? `, ${list(s.off)}` : ''}]`).join(',\n')}
    ] }`
}
const feature = (id, { name, text, off, keys }) => `  { id: ${q(id)}, name: ${q(name.both)},${keys ? ` keys: ${list(keys)},` : ''}${off.length ? ` off: ${list(off)},` : ''}
${['both', ...GAMES].filter(g => text[g] !== undefined).map(g => `    ${g}: ${q(text[g])}`).join(',\n')} }`

// features.js with this content in place of its HEADLINES and FEATURES. Each
// headline's features follow a comment with its name.
export function featuresFile (content, source = fs.readFileSync(FEATURES_JS, 'utf8')) {
  const swap = (src, name, body) => {
    const from = src.indexOf(`export const ${name} = [\n`)
    const to = src.indexOf('\n]\n', from)
    if (from < 0 || to < 0) throw new Error(`features.js has no ${name} list`)
    return `${src.slice(0, from)}export const ${name} = [\n${body}${src.slice(to)}`
  }
  const lists = content.tree.map(h => ({ name: content.h[h.id].name, all: h.subs.flatMap(s => s.ids).map(id => feature(id, content.f[id])) })).filter(h => h.all.length)
  const features = lists.map((h, i) => `  // ${h.name.both ?? h.name.poe1}\n${h.all.join(',\n')}${i < lists.length - 1 ? ',' : ''}`).join('\n\n')
  return swap(swap(source, 'HEADLINES', content.tree.map(h => headline(h, content.h[h.id])).join(',\n')), 'FEATURES', features)
}
export function siteFile (content, source = fs.readFileSync(SITE_JS, 'utf8')) {
  for (const [k, name] of Object.entries(PAGE)) source = source.replace(new RegExp(`^export const ${name} = .*$`, 'm'), () => `export const ${name} = ${q(content.page[k].text.both)}`)
  return source
}

export function writeSite (content, gone) {
  let src = featuresFile(content)
  // A link that was folded into a deleted feature has nowhere to go.
  src = src.replace(/^ {2}'[^']+': '([^']+)',?\n/gm, (line, to) => gone.includes(to) ? '' : line).replace(/',\n}/, '\'\n}')
  fs.writeFileSync(FEATURES_JS, src)
  fs.writeFileSync(SITE_JS, siteFile(content))
  const pictures = gone.flatMap(id => [`${id}-1`, `${id}-2`])
  for (const file of ['shots.json', 'shot-sizes.json']) {
    const at = new URL(file, LANDING)
    const lines = fs.readFileSync(at, 'utf8').split('\n').filter(l => !pictures.some(p => l.startsWith(` "${p}":`)))
    fs.writeFileSync(at, lines.join('\n').replace(/,\n}/, '\n}'))
  }
  for (const p of pictures) fs.rmSync(fileURLToPath(new URL(`../../public/f/${p}.webp`, import.meta.url)), { force: true })
}
