// Builds public/data/poe2/mod-tiers.json: every prefix and suffix that can
// roll on each kind of PoE 2 gear, with its tier, level, spawn weight and
// value ranges, plus the essence and desecrated mods that kind can take. Read
// from poe2db.tw's item class pages (the same ModsView data poedb.tw has for
// PoE 1, build-mod-tiers.mjs). PoE 2's price check uses it for tier labels
// ("T2 of 9") and craft hints (how likely a mod is, which essence gives it).
//
//   npm run poe2-mod-tiers            (reads the cache, fetches what's missing)
//   npm run poe2-mod-tiers -- --fresh (fetches every page again)
//
// Polite to poe2db: one page at a time, 2.5 s apart, each page cached in
// .poe2-mod-tiers-cache/ so a rerun reads nothing from the site. The list of
// pages comes from poe2db's Modifiers page, so a new item class is picked up
// on its own.
//
// Writes { v, source, built, texts, words, classes }:
//   texts: mod lines with their ranges, "+(30-39) to maximum Life"; several
//     lines joined by a newline. words: mod names, essence names and families.
//     Rows point into both by index.
//   classes[page]: one kind of gear (the poe2db page, "Helmets_str"):
//     cls: the base's item class in PoE 2's data ("Helmet")
//     tag: the base tag that picks this page among the class's ("str_armour");
//       items.ndjson lists it in the base's tags. Empty for one-page classes.
//     mods: [gen, family, level, text, name, weight, tier]
//       gen 1 prefix, 2 suffix. family: the mod's families joined by "+";
//       mods of one family and gen exclude each other. weight: spawn weight
//       on this kind of gear (0 on flasks and charms: poe2db gives none).
//       tier: 1 is the best (highest level) of its gen, family and wording
//       here, as the game's advanced copy numbers it.
//     essence: [gen, family, level, text, essence name]
//     desecrated: [gen, family, level, text, name]
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/mod-tiers.json')
const CACHE = join(RENDERER, '.poe2-mod-tiers-cache')
const SITE = 'https://poe2db.tw/us/'
const UA = { 'User-Agent': 'Mozilla/5.0 (woke-poe-trade poe2-mod-tiers; cached, one page at a time)' }
const PAUSE_MS = 2500
const FRESH = process.argv.includes('--fresh')

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))

let fetched = 0
async function page (slug) {
  const file = join(CACHE, `${slug}.html`)
  if (!FRESH && existsSync(file)) return readFileSync(file, 'utf8')
  if (fetched++) await sleep(PAUSE_MS)
  let res
  for (let attempt = 1; ; attempt++) {
    res = await fetch(SITE + slug, { headers: UA, signal: AbortSignal.timeout(120_000) })
    // Busy or rate-limited: back off and try again, a few times.
    if ((res.status === 429 || res.status >= 500) && attempt < 4) { await sleep(PAUSE_MS * 4 * attempt); continue }
    break
  }
  if (!res.ok) throw new Error(`${slug}: HTTP ${res.status}`)
  const html = await res.text()
  mkdirSync(CACHE, { recursive: true })
  writeFileSync(file, html)
  return html
}

// The first `new ModsView({...})` on the page: the item class's own mods.
export function modsView (html) {
  const at = html.indexOf('new ModsView(')
  if (at < 0) return null
  const start = at + 'new ModsView('.length
  let depth = 0
  let inStr = false
  let i = start
  for (; i < html.length; i++) {
    const c = html[i]
    if (inStr) {
      if (c === '\\') i++
      else if (c === '"') inStr = false
      continue
    }
    if (c === '"') inStr = true
    else if (c === '{') depth++
    else if (c === '}' && --depth === 0) { i++; break }
  }
  return JSON.parse(html.slice(start, i))
}

// "<span class='mod-value'>+(25<span class="ndash">—</span>39)</span> to maximum Life" -> "+(25-39) to maximum Life"
export function plain (html) {
  return String(html ?? '')
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<span class="ndash">[^<]*<\/span>/g, '-')
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&').replace(/&#39;/g, '\'').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/—/g, '-')
    .split('\n').map(l => l.trim()).filter(Boolean).join('\n')
}

// "?s=Data%5CMods%2FStrength1" -> "Strength1"
export function modId (hover) {
  const s = decodeURIComponent(String(hover ?? ''))
  const at = s.lastIndexOf('/')
  return at >= 0 ? s.slice(at + 1) : ''
}

// A mod line's wording with its numbers taken out, so "(46-50)% reduced
// Duration of Bleeding on You" and "(8-12)% ..." are one kind.
export function template (text) {
  return text.replace(/\+?\(-?[\d.]+-[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

// Tier 1 is the highest level of its kind on this kind of gear: same gen,
// family and wording (one family can hold several stats, bleed and poison
// duration both being ReducedAilmentDuration). rows: [gen, family, level,
// text, ...]; the tier is pushed onto each row.
export function addTiers (rows, textOf) {
  const groups = new Map()
  for (const m of rows) {
    const key = `${m[0]}|${m[1]}|${template(textOf(m[3]))}`
    if (!groups.has(key)) groups.set(key, [])
    groups.get(key).push(m)
  }
  for (const group of groups.values()) {
    group.sort((a, b) => b[2] - a[2])
    group.forEach((m, i) => { m.push(i + 1) })
  }
  return rows
}

async function main () {
  const index = await page('Modifiers')
  const slugs = [...new Set([...index.matchAll(/href="\/us\/([^"#?]+)#ModifiersCalc"/g)].map(m => m[1]))].sort()
  if (slugs.length < 30) throw new Error(`only ${slugs.length} item class pages on Modifiers: has the page changed?`)

  const pool = () => {
    const list = []
    const index = new Map()
    const id = (t) => {
      let i = index.get(t)
      if (i == null) { i = list.length; list.push(t); index.set(t, i) }
      return i
    }
    return { list, id }
  }
  const texts = pool()
  const words = pool()
  const fam = m => words.id((m.ModFamilyList ?? []).join('+'))
  // [gen, family, level, text, name] for a prefix or suffix with wording.
  const row = (m, name) => {
    const gen = Number(m.ModGenerationTypeID)
    const text = plain(m.str)
    name = plain(name)
    if ((gen !== 1 && gen !== 2) || !text || !name) return null
    return [gen, fam(m), Number(m.Level) || 1, texts.id(text), words.id(name)]
  }

  const classes = {}
  for (const slug of slugs) {
    const view = modsView(await page(slug))
    if (!view || !Array.isArray(view.normal)) { console.warn(`no mods on ${slug}`); continue }
    // Mods that never roll on their own (essence-only and the like) have no
    // weight and no tier. Flask and charm pages give no weights at all: keep
    // their mods, with weight 0 meaning unknown.
    const weighted = view.normal.some(m => Number(m.DropChance) > 0)
    const mods = []
    for (const m of view.normal) {
      const weight = Number(m.DropChance) || 0
      if (weighted && !(weight > 0)) continue
      const r = row(m, m.Name)
      if (r) mods.push([...r, weight])
    }
    if (!mods.length) { console.warn(`no rollable mods on ${slug}`); continue }
    addTiers(mods, i => texts.list[i])
    const essence = [...(view.essence ?? []), ...(view.perfect_essence ?? [])].map(m => row(m, m.Name)).filter(Boolean)
    const desecrated = (view.desecrated ?? []).map(m => row(m, m.Name)).filter(Boolean)
    classes[slug] = {
      cls: String(view.opt?.ItemClassesCode ?? view.baseitem?.cn ?? ''),
      tag: String(view.opt?.tags ?? ''),
      mods,
      essence,
      desecrated
    }
    console.log(`${slug}: ${mods.length} mods${weighted ? '' : ' (no weights)'}, ${essence.length} essence, ${desecrated.length} desecrated`)
  }

  const out = JSON.stringify({ v: 1, source: 'poe2db.tw', built: new Date().toISOString().slice(0, 10), texts: texts.list, words: words.list, classes })
  mkdirSync(dirname(OUT), { recursive: true })
  writeFileSync(OUT, out + '\n')
  console.log(`${Object.keys(classes).length} classes, ${texts.list.length} mod texts, ${out.length} bytes -> ${OUT} (${fetched} pages fetched)`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) await main()
