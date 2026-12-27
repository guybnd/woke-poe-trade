// Shared by price-search-poe1.golden.ts and price-search-poe2.golden.ts: the
// search today's app sends for item texts the price goldens don't hold, and for
// the same items read another way: every settings choice, and the text as a
// plain Ctrl + C, a hand-typed note or a forum post would have it.
//
// One line per case: { id, how, text, set?, unread? | presets: [[id, body]], active }.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { loadWantedMods } from '@/web/price-check/filters/wanted-mods'
import { applyTickPrefs } from '@/web/woke/price-insight/tick-prefs'
import { applyMagicBase } from '@/web/woke/price-insight/magic-base'
import { loadImplicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { fixture } from '../../../../renderer/test/helpers/game-data'
import { FILES, attempt, bodyOf, type Game } from './price-golden'

const FIXTURES = path.join(__dirname, '../../../../testing/fixtures')
const PLAIN = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api', activateStockFilter: false, searchStatRange: 10, useEn: false } as const
/** What Settings › Price check can change about a search. */
const SETS: Record<string, object> = {
  'range 0': { searchStatRange: 0 },
  'range 25': { searchStatRange: 25 },
  'range 100': { searchStatRange: 100 },
  everyone: { merchantOnly: false },
  'divine only': { currency: 'divine' },
  'app collapse': { collapseListings: 'app' },
  stock: { activateStockFilter: true }
}

/** Every item text a file holds: as it is, inside JSON, or packed the way the trade site sends it. */
function textsIn (file: string): string[] {
  const raw = fs.readFileSync(file, 'utf-8')
  if (!file.endsWith('.json')) return raw.startsWith('Item Class: ') ? [raw] : []
  const out: string[] = []
  const walk = (v: unknown): void => {
    if (typeof v === 'string') {
      if (v.startsWith('Item Class: ')) out.push(v)
      // "Item Class: " in base64.
      else if (v.startsWith('SXRlbSBDbGFzczog')) out.push(Buffer.from(v, 'base64').toString('utf-8'))
    } else if (v && typeof v === 'object') Object.values(v).forEach(walk)
  }
  try { walk(JSON.parse(raw)) } catch { /* not JSON after all */ }
  return out
}
function filesUnder (dir: string): string[] {
  return fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : 1)
    .flatMap(e => e.isDirectory() ? filesUnder(path.join(dir, e.name)) : /\.(txt|json)$/.test(e.name) ? [path.join(dir, e.name)] : [])
}

/** The same item, copied or typed another way. */
const HOW: Record<string, (text: string) => string> = {
  // Ctrl + C without Alt: no mod headers, no ranges, no words after a dash.
  plain: t => t.split(/\r?\n/).filter(l => !/^\{ .* \}$/.test(l) && !/^\(.*\)$/.test(l))
    .map(l => l.replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1').replace(/ — Unscalable Value$/, '')).join('\n'),
  crlf: t => t.replace(/\r?\n/g, '\r\n'),
  lf: t => t.replace(/\r\n/g, '\n'),
  'no last line end': t => t.replace(/\s+$/, ''),
  'spaces after lines': t => t.split(/\r?\n/).map(l => l + ' ').join('\n'),
  'spaces before lines': t => t.split(/\r?\n/).map(l => '  ' + l).join('\n'),
  'empty lines around': t => `\n${t}\n\n`,
  'short dashes': t => t.replace(/^--------(\r?)$/gm, '---$1'),
  'no item class': t => t.replace(/^Item Class: .*\r?\n/, ''),
  'no item level': t => t.replace(/^Item Level: .*\r?\n--------\r?\n/m, ''),
  // The mods' own dashes forgotten, so they run on from the lines above.
  'one block': t => { const at = t.search(/^--------\r?\n(?!.*(Item Level|Requirements|Quality|Sockets))/m); return at < 0 ? t : t.slice(0, at) + t.slice(at).replace(/^--------\r?\n/gm, '') },
  'lower case': t => { const [a, b, c, ...rest] = t.split('\n'); return [a, b, c, ...rest.map(l => l.toLowerCase())].join('\n') }
}

export async function writeSearches (game: Game) {
  await loadWantedMods()
  await loadImplicitTable()
  const known = FILES[game]()
  const { log, warn } = console
  console.log = console.warn = () => {}
  const lines: string[] = []
  const n = { texts: 0, cases: 0, unread: 0, bodies: 0, fails: 0 }
  function save (id: string, how: string, text: string, set: object = {}) {
    n.cases += 1
    const line: any = { id, how, text }
    const res = parseClipboard(text)
    if (res.isErr()) {
      n.unread += 1
      line.unread = String(res.error)
    } else {
      const item = res.value
      const made = attempt(() => {
        const out = createPresets(item, { ...PLAIN, ...set } as any)
        for (const p of out.presets) if (p.id !== 'filters.preset_bulk') applyTickPrefs(p.stats)
        applyMagicBase(item, out.presets)
        return out
      }) as any
      if (made.throws) { n.fails += 1; line.throws = true } else {
        line.active = made.active
        line.presets = made.presets.map((p: any) => { n.bodies += 1; return [p.id, attempt(() => bodyOf(p.filters, p.stats))] })
      }
    }
    lines.push(JSON.stringify(line))
  }
  const poe2 = game === 'poe2'
  const elsewhere: Array<[string, string]> = []
  for (const file of filesUnder(FIXTURES)) {
    const rel = path.relative(FIXTURES, file).replaceAll('\\', '/')
    if (known.includes(rel) || /poe2/.test(rel) !== poe2) continue
    textsIn(file).forEach((text, i) => elsewhere.push([`${rel}${i ? `/${i}` : ''}`, text]))
  }
  for (const [id, text] of elsewhere) { n.texts += 1; save(id, 'as it is', text) }
  for (const [id, text] of [...known.map(id => [id, fixture(id)] as [string, string]), ...elsewhere]) {
    for (const [how, change] of Object.entries(HOW)) {
      const changed = change(text)
      if (changed !== text) save(id, how, changed)
    }
    for (const [how, set] of Object.entries(SETS)) save(id, how, text, set)
  }
  console.log = log
  console.warn = warn
  const file = path.join(__dirname, `search-${game}.ndjson.gz`)
  fs.writeFileSync(file, gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${JSON.stringify(n)} -> ${file}`)
}
