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
//     mods: [gen, family, level, text, name, weight, tier, tiers, guessed?]
//       gen 1 prefix, 2 suffix. family: the mod's families joined by "+";
//       mods of one family and gen exclude each other. weight: spawn weight
//       on this kind of gear; 0 when poe2db has none (flasks, charms, jewels,
//       some weapons); guessed 1 when borrowed from the nearest tier of its
//       ladder. tier: 1 is the best (highest level) of its ladder here (gen,
//       family and mod id stem), as the game's advanced copy numbers it;
//       tiers: how many the ladder has.
//     essence: [gen, family, level, text, essence name]
//     desecrated: [gen, family, level, text, name, tier, tiers]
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

// "?s=Data%5CMods%2FManaLeechLocal5" -> "ManaLeechLocal5"
export function modId (hover) {
  const s = decodeURIComponent(String(hover ?? ''))
  const at = s.lastIndexOf('/')
  return at >= 0 ? s.slice(at + 1) : ''
}

// A tier ladder's id: the mod id without its tier number ("ManaLeechLocal5",
// "LocalIncreasedPhysicalDamageReductionRatingPercent8_" -> ...Percent).
// Wording can change between tiers ("Loads an additional bolt", "Loads 2
// additional bolts"), the id stem doesn't.
export function ladderOf (id) {
  return id.replace(/[\d_]+$/, '')
}

// A mod line's wording with its numbers taken out ("(-10--5)" too).
export function template (text) {
  return text.replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

// Lines poe2db shows for stats the game never prints
// ("local jewel effect base radius [150]").
const INTERNAL = /^[a-z][a-z0-9 %+_-]*\[[-\d, .]+\]$/

// Tier 1 is the highest level of its ladder on this kind of gear. A ladder is
// one gen and family, and within that the mods that share either their
// wording or their mod id stem: one family can hold several stats (bleed and
// poison duration are both ReducedAilmentDuration), the wording can change
// between tiers ("an additional bolt", "2 additional bolts"), and so can the
// id (rings' "of the Goliath" Strength). rows: [gen, family, level, ...];
// ladder(row) and wording(row) give the stem and the wording. The tier and
// the ladder's length are pushed onto each row; returns row -> its ladder.
export function addTiers (rows, ladder, wording) {
  const parent = rows.map((_, i) => i)
  const root = i => { while (parent[i] !== i) i = parent[i] = parent[parent[i]]; return i }
  const seen = new Map()
  rows.forEach((m, i) => {
    for (const key of [`s|${m[0]}|${m[1]}|${ladder(m)}`, `w|${m[0]}|${m[1]}|${wording(m)}`]) {
      if (seen.has(key)) parent[root(i)] = root(seen.get(key))
      else seen.set(key, i)
    }
  })
  const groups = new Map()
  rows.forEach((m, i) => {
    const r = root(i)
    if (!groups.has(r)) groups.set(r, [])
    groups.get(r).push(m)
  })
  const of = new Map()
  for (const group of groups.values()) {
    group.sort((a, b) => b[2] - a[2])
    group.forEach((m, i) => { m.push(i + 1, group.length); of.set(m, group) })
  }
  return of
}

// poe2db gives a weight as a string ("1000"). The number 1 is its stand-in
// for a weight it couldn't work out for this page.
export function weightOf (dropChance) {
  return typeof dropChance === 'string' ? Number(dropChance) || 0 : null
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
  const ladders = new Map()
  // [gen, family, level, text, name] for a prefix or suffix with wording.
  const row = (m, name) => {
    const gen = Number(m.ModGenerationTypeID)
    const text = plain(m.str).split('\n').filter(l => !INTERNAL.test(l)).join('\n')
    name = plain(name)
    if ((gen !== 1 && gen !== 2) || !text || !name) return null
    const r = [gen, fam(m), Number(m.Level) || 1, texts.id(text), words.id(name)]
    ladders.set(r, ladderOf(modId(m.hover) || m.Code || text))
    return r
  }
  const wording = r => template(texts.list[r[3]])
  const ladder = r => { const l = ladders.get(r); if (l == null) throw new Error("row without a ladder"); return l }

  const classes = {}
  let guessed = 0
  for (const slug of slugs) {
    const view = modsView(await page(slug))
    if (!view || !Array.isArray(view.normal)) { console.warn(`no mods on ${slug}`); continue }
    // Mods with weight "0" never roll on their own (essence-only and the
    // like): no tier. Mods poe2db has no weight for are kept; on a page with
    // weights they borrow the nearest known weight of their ladder (flagged),
    // and on a page without any (flasks, charms, jewels, some weapons) their
    // weight is 0, meaning unknown.
    const mods = []
    for (const m of view.normal) {
      const weight = weightOf(m.DropChance)
      if (weight === 0) continue
      const r = row(m, m.Name)
      if (r) { r.push(weight ?? -1); mods.push(r) }
    }
    if (!mods.length) { console.warn(`no rollable mods on ${slug}`); continue }
    const ladderOfRow = addTiers(mods, ladder, wording)
    const weighted = mods.some(m => m[5] > 0)
    for (const m of mods) {
      if (m[5] >= 0) continue
      const kin = ladderOfRow.get(m).filter(k => k[5] > 0)
        .sort((a, b) => Math.abs(a[2] - m[2]) - Math.abs(b[2] - m[2]))
      if (weighted && kin.length) { m[5] = kin[0][5]; m.push(1); guessed++ } else m[5] = 0
    }
    // One row per essence and wording (poe2db repeats them per family), and
    // only essences: the perfect bucket holds alloys too.
    const seen = new Set()
    const essence = [...(view.essence ?? []), ...(view.perfect_essence ?? [])]
      .map(m => row(m, m.Name))
      .filter(r => r && /\bEssence\b/.test(words.list[r[4]]) && !seen.has(`${r[4]}|${r[3]}`) && seen.add(`${r[4]}|${r[3]}`))
    const desecrated = (view.desecrated ?? []).map(m => row(m, m.Name)).filter(Boolean)
    addTiers(desecrated, ladder, wording)
    classes[slug] = {
      cls: String(view.opt?.ItemClassesCode ?? view.baseitem?.cn ?? ''),
      tag: String(view.opt?.tags ?? ''),
      mods,
      essence,
      desecrated
    }
    console.log(`${slug}: ${mods.length} mods${weighted ? '' : ' (no weights)'}, ${essence.length} essence, ${desecrated.length} desecrated`)
  }
  console.log(`${guessed} weights borrowed from their ladder`)

  const out = JSON.stringify({ v: 1, source: 'poe2db.tw', built: new Date().toISOString().slice(0, 10), texts: texts.list, words: words.list, classes })
  mkdirSync(dirname(OUT), { recursive: true })
  writeFileSync(OUT, out + '\n')
  console.log(`${Object.keys(classes).length} classes, ${texts.list.length} mod texts, ${out.length} bytes -> ${OUT} (${fetched} pages fetched)`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) await main()
