// Fills PoE 1 unique tooltips (public/data/tips/uniques.json) that poe.ninja
// leaves with only a name: uniques it doesn't list (rare idols, contracts,
// The Wellhook) and ones it lists with no mod lines (Split Personality and the
// other random-mod jewels, unique maps, Atziri's Reign). Run it after tip-data:
//
//   npm run tip-data -- <league> --add-only && npm run poe1-wiki-uniques
//
// Source: the PoE wiki's item table (poewiki.net, CC BY-NC-SA 3.0). Only the
// uniques the app knows (en/items.ndjson) with no mod lines are asked for; an
// entry poe.ninja already gave mods is never touched. A unique with no mods on
// the wiki either (Vaal Aspects, Harbinger pieces) stays as it is.
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { plainText } from './build-poe2-wiki-data.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const TIPS = join(RENDERER, 'public/data/tips/uniques.json')
const API = 'https://www.poewiki.net/w/api.php'
const UA = 'woke-poe-trade poe1-wiki-uniques'
const BATCH = 40

// Mod lines as the game shows them: the wiki wraps long ones with a <br>
// (a next line that starts lower case goes back on its line), writes some
// brackets as "&#60;", and lists stats the game hides, marked "(Hidden)":
// those are left out, or with hidden set, are the only ones returned.
export function modLines (s, { hidden = false } = {}) {
  const t = plainText(String(s ?? '').replace(/&(?:amp;)?#60;/g, '&lt;').replace(/&(?:amp;)?#62;/g, '&gt;'), { lines: true })
  const out = []
  for (const line of t ? t.split('\n') : []) {
    const isHidden = /\s*\(Hidden\)$/.test(line)
    if (hidden) { if (isHidden) out.push(line.replace(/\s*\(Hidden\)$/, '')); continue }
    if (isHidden) continue
    if (out.length && /^[a-z]/.test(line)) out[out.length - 1] += ` ${line}`
    else out.push(line)
  }
  return out
}
const lines = modLines
export const hasMods = (entry) => !!entry?.v?.some(r => r.i?.length || r.e?.length || r.m?.length)

// Folds wiki rows into the tips file, in place, for the app's uniques that
// have no mod lines yet. Returns the names it filled.
export function fillFromWiki (tips, rows, appNames) {
  const filled = []
  for (const r of rows) {
    const name = plainText(r.name)
    if (!appNames.has(name) || hasMods(tips[name]) || r['is in game'] === '0') continue
    const i = lines(r['implicit stat text'])
    const e = lines(r['explicit stat text'])
    // What the game hides but the tooltip must honour (Skin of the Lords, Tabula
    // Rasa: "Has no Attribute Requirements or Energy Shield"): kept as h.
    const h = [...modLines(r['implicit stat text'], { hidden: true }), ...modLines(r['explicit stat text'], { hidden: true })]
    if (!i.length && !e.length && !h.length) continue
    const level = parseInt(r['required level'], 10)
    const flavour = plainText(r['flavour text'], { lines: true })
    const old = tips[name]
    tips[name] = {
      b: old?.b ?? plainText(r['base item']),
      ...(old?.f || flavour ? { f: old?.f || flavour } : {}),
      ...(h.length ? { h } : {}),
      v: [{ ...(level > 1 ? { l: level } : {}), ...(i.length ? { i } : {}), ...(e.length ? { e } : {}) }]
    }
    filled.push(name)
  }
  return filled
}

async function cargo (names) {
  const where = `rarity_id="unique" AND name IN (${names.map(n => `"${n.replace(/"/g, '\\"')}"`).join(',')})`
  const url = `${API}?${new URLSearchParams({
    action: 'cargoquery', format: 'json', limit: '500', tables: 'items',
    fields: 'name,base_item,required_level,implicit_stat_text,explicit_stat_text,flavour_text,is_in_game',
    where
  })}`
  const res = await fetch(url, { headers: { 'User-Agent': UA }, signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${res.status} from the wiki`)
  const body = await res.json()
  if (!Array.isArray(body.cargoquery)) throw new Error(`No rows: ${JSON.stringify(body).slice(0, 200)}`)
  return body.cargoquery.map(r => Object.fromEntries(Object.entries(r.title).map(([k, v]) => [k.replace(/_/g, ' '), v])))
}

async function main () {
  const tips = JSON.parse(readFileSync(TIPS, 'utf8'))
  const appNames = new Set(readFileSync(join(RENDERER, 'public/data/en/items.ndjson'), 'utf8').split('\n').filter(Boolean)
    .map(l => JSON.parse(l)).filter(i => i.namespace === 'UNIQUE').map(i => i.name))
  const want = [...appNames].filter(n => !hasMods(tips[n]))
  const rows = []
  for (let k = 0; k < want.length; k += BATCH) {
    rows.push(...await cargo(want.slice(k, k + BATCH)))
    await new Promise(resolve => setTimeout(resolve, 1000))
  }
  const filled = fillFromWiki(tips, rows, appNames)
  const sorted = Object.fromEntries(Object.entries(tips).sort(([a], [b]) => a < b ? -1 : 1))
  writeFileSync(TIPS, JSON.stringify(sorted))
  console.log(`filled from the wiki (${filled.length}): ${filled.join(', ')}`)
  const left = want.filter(n => !hasMods(tips[n]))
  console.log(`still no mod lines (${left.length}): ${left.join(', ')}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  main().catch(e => { console.error(e); process.exit(1) })
}
