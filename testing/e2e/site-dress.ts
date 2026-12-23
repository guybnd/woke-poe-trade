// The website's pictures only (WOKE_SITE_SHOTS, see site-snap.ts): fills in
// what the specs' own replies leave out because no check needs it. A listing
// gets the checked item's name and mods with rolls of its own, an instant
// buyout, an age and a seller name like a real one; a poe.ninja reply gets
// the rest of today's list under the few rows a spec sets. What a spec does
// set stays as it is, so its checks still hold.
import type { Page, Route } from '@playwright/test'

/* eslint-disable @typescript-eslint/no-explicit-any */
type Json = any
interface MadeMod { text: string, domain: string, affix?: string, tier?: string, level?: number }

export interface DressState {
  // The item checked last, and the last search sent.
  item: string
  search: Json
  // The poe.ninja lists the app was given: PoE 1's, and PoE 2's prices in divines by name.
  dense?: Json
  poe2: Map<string, number>
  // The same by the trade site's tag ("annul"), for bulk offers.
  tags: Map<string, number>
  exalts?: number
  // A spec whose own prices make its picture: only its listings are dressed.
  ownPrices?: boolean
}
export const dressState = (ownPrices = false): DressState => ({ item: '', search: null, poe2: new Map(), tags: new Map(), ownPrices })

// Specs that check an order or a verdict their own prices give: today's list
// would change it, and their picture was never taken.
export const OWN_PRICES = /^(price-check-special-items|nightmare-maps|scrying|settlers-tattoos)\.|hl-mech-bestiary/

// Items a spec copies without their mods' headers, which the price check reads
// as "No mods": the same item as the game's advanced copy gives it.
export const SITE_ITEMS: Record<string, string> = { 'items/unique-headhunter.txt': 'items/unique-headhunter-advanced.txt' }

// A steady "random" number for a text: the same picture each run.
function rand (seed: string): number {
  let h = 2166136261
  for (let i = 0; i < seed.length; i++) h = Math.imul(h ^ seed.charCodeAt(i), 16777619)
  h ^= h >>> 15; h = Math.imul(h, 2246822507); h ^= h >>> 13
  return (h >>> 0) / 4294967296
}

const SELLERS = ['QuietMire', 'Tarnhollow', 'OldBrass', 'Vexmoor', 'SableFinch', 'NettleKing', 'Hexwright', 'DuneCartographer', 'PaleHarrow', 'CinderJack', 'Mossgrave', 'Lanternjaw', 'RustyVaal', 'Greymantle', 'TidewornMap', 'KettleWitch', 'BriarStag', 'Holloway', 'Fenwarden', 'AshenLark', 'IronQuill', 'Marrowmint', 'Stormcellar', 'Gildedcrow', 'Thornapple', 'NightHerring', 'Copperfield', 'Wintermead', 'DriftGlass', 'Oakhallow']
// "seller3", "exile0", "trader1": a test's names, the same one each time.
const FAKE_NAME = /^(?:seller|exile|trader|char|acc(?:ount)?|shop|user|s|a|c)[-_]?r?(\d+)(?:char|c)?(#\d+)?$/i
function sellerName (name: string): string {
  const m = FAKE_NAME.exec(name)
  return m ? `${SELLERS[Number(m[1]) % SELLERS.length]}${m[2] ? `#${1000 + Math.floor(rand(name) * 8999)}` : ''}` : name
}

const NOT_MODS = /^(Corrupted|Twice Corrupted|Mirrored|Unidentified|Split|Synthesised Item|Fractured Item|Note:|Sockets:|Item Level:|Quality|Requirements?:|Requires|Level:|Str:|Dex:|Int:|Stack Size:|Limited to:|Radius:|Place |Right click|Shift click|Travel |Can be used|Passives in Radius .* can be Allocated without)/
const STATUS = / Item$/

// The mods and numbers of a copied item, as the trade site would send them.
export function readItem (text: string) {
  const parts = text.replace(/\r\n/g, '\n').trim().split(/\n-{4,}\n/).map(p => p.split('\n').map(l => l.trim()).filter(Boolean))
  const head = parts[0] ?? []
  const at = head.findIndex(l => l.startsWith('Rarity:'))
  const rarity = head[at]?.slice(8) ?? ''
  const names = head.slice(at + 1)
  const mods: MadeMod[] = []
  const props: Record<string, string> = {}
  let past = false
  for (const lines of parts.slice(1)) {
    let kind: Omit<MadeMod, 'text'> | null = null
    for (const line of lines) {
      const prop = /^([A-Z][A-Za-z ]+): (.+?)(?: \(augmented\))?$/.exec(line)
      if (prop && !line.includes('{')) props[prop[1]] ??= prop[2]
      if (line.startsWith('Item Level:')) { past = true; continue }
      const h = /^\{ (.+?) \}$/.exec(line)
      if (h) {
        const affix = /"([^"]+)"/.exec(h[1])?.[1]
        const tier = /\(Tier: (\d+)\)/.exec(h[1])?.[1]
        const side = h[1].includes('Prefix') ? 'P' : h[1].includes('Suffix') ? 'S' : ''
        kind = {
          domain: /Implicit/.test(h[1]) ? 'implicit' : /Crafted/.test(h[1]) ? 'crafted' : /Fractured/.test(h[1]) ? 'fractured' : 'explicit',
          ...(affix ? { affix } : {}),
          ...(side && tier ? { tier: side + tier } : {})
        }
        continue
      }
      if (!past || NOT_MODS.test(line) || STATUS.test(line)) continue
      const tag = /\((implicit|crafted|fractured|enchant|rune|scourge|desecrated)\)$/.exec(line)?.[1]
      if (!kind && !tag && !/\d/.test(line)) continue
      if (/^\(.*\)$/.test(line)) continue
      mods.push({ domain: tag ?? 'explicit', ...kind, ...(tag ? { domain: tag } : {}), text: line.replace(/ \((implicit|crafted|fractured|enchant|rune|scourge|desecrated)\)$/, '').replace(/ — Unscalable Value$/, '') })
    }
  }
  return { rarity, name: names.length > 1 ? names[0] : '', base: names.at(-1) ?? '', unid: /^Unidentified$/m.test(text), mods, props }
}

const decimals = (n: string) => (n.split('.')[1] ?? '').length
// Its numbers rolled again: inside the range the item shows, or near its own
// number on a rare that shows none. `at` (0 to 1): how good this copy is.
export function reroll (mod: MadeMod, seed: string, at: number, rare: boolean): { text: string, magnitudes: Array<{ min: string, max: string }> } {
  const magnitudes: Array<{ min: string, max: string }> = []
  let i = 0
  const roll = (n: string, lo: number, hi: number) => {
    const r = Math.min(1, Math.max(0, at + (rand(`${seed}|${mod.text}|${i++}`) - 0.5) * 0.7))
    return (lo + r * (hi - lo)).toFixed(decimals(n))
  }
  const ranged = /(-?\d+(?:\.\d+)?)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g
  if (/\d\(-?\d/.test(mod.text)) {
    const text = mod.text.replace(ranged, (_m, n: string, lo: string, hi: string) => { magnitudes.push({ min: lo, max: hi }); return roll(n, Number(lo), Number(hi)) })
      .replace(/([A-Za-z])\([^)]*\)/g, '$1')
    return { text, magnitudes }
  }
  if (!rare) return { text: mod.text, magnitudes }
  return { text: mod.text.replace(/\d+(?:\.\d+)?/g, n => Number(n) < 6 ? n : roll(n, Number(n) * 0.82, Number(n) * 1.12)), magnitudes }
}

const template = (s: string) => s.replace(/[+-]?\d+(?:\.\d+)?/g, '#').toLowerCase()
const textOf = (m: Json): string => typeof m === 'string' ? m : m?.description ?? ''

function dressItem (own: Json, state: DressState, id: string, at: number): Json {
  const q = state.search?.query ?? {}
  const word = (v: Json): string => typeof v === 'string' ? v : v?.option ?? ''
  const read = readItem(state.item)
  const wants = [word(q.name), word(q.type)]
  // A search for something else than the item checked (a build's piece, a related unique).
  if ((wants[0] && wants[0] !== read.name) || (!wants[0] && wants[1] && !read.base.includes(wants[1]))) {
    return { ...(wants[1] ? { typeLine: wants[1], baseType: wants[1] } : {}), ...(wants[0] ? { name: wants[0], rarity: 'Unique', frameType: 3 } : {}), ...own }
  }
  const frame = ({ Normal: 0, Magic: 1, Rare: 2, Unique: 3, Gem: 4, Currency: 5, 'Divination Card': 6 } as Record<string, number>)[read.rarity]
  const stub = !own.name || /^(Listed|Item|x)\b/i.test(own.name)
  const have = new Set([...(own.explicitMods ?? []), ...(own.implicitMods ?? [])].map(textOf).map(template))
  const rare = read.rarity === 'Rare' || read.rarity === 'Magic'
  // A spec that gives each listing as many mods as the item has means those.
  const full = (own.explicitMods ?? []).length > 0 && own.explicitMods.length >= read.mods.filter(m => !['implicit', 'enchant', 'rune'].includes(m.domain)).length
  const made = (stub && !read.unid && !full ? read.mods : []).map(m => ({ m, r: reroll(m, id, at, rare) })).filter(({ r }) => !have.has(template(r.text)))
  const asMods = (list: typeof made) => list.map(({ m, r }) => ({
    description: r.text,
    domain: m.domain,
    ...(m.domain === 'crafted' || m.domain === 'fractured' ? { flags: { [m.domain]: true } } : {}),
    ...(m.affix || r.magnitudes.length ? { mods: [{ name: m.affix ?? '', ...(m.tier ? { tier: m.tier } : {}), magnitudes: r.magnitudes }] } : {})
  }))
  const near = (n: number) => Math.round(n * (0.93 + 0.1 * at + rand(`${id}|p`) * 0.04))
  const num = (k: string) => Number(/^\d+/.exec(read.props[k] ?? '')?.[0] ?? 0)
  const defences = (['Armour', 'Evasion Rating', 'Energy Shield', 'Ward', 'Block'] as const).filter(k => num(k))
  const ext: Record<string, number> = {}
  for (const [k, short] of [['Armour', 'ar'], ['Evasion Rating', 'ev'], ['Energy Shield', 'es']] as const) if (num(k)) ext[short] = near(num(k))
  const hits = /(\d+)-(\d+)/.exec(read.props['Physical Damage'] ?? '')
  const aps = Number(/[\d.]+/.exec(read.props['Attacks per Second'] ?? '')?.[0] ?? 0)
  if (hits && aps) { ext.pdps = near((Number(hits[1]) + Number(hits[2])) / 2 * aps); ext.dps = ext.pdps }
  const gem = read.rarity === 'Gem' ? ['Level', 'Quality'].filter(k => read.props[k]) : []
  const implicit = made.filter(({ m }) => m.domain === 'implicit')
  const enchant = made.filter(({ m }) => m.domain === 'enchant' || m.domain === 'rune')
  const explicit = made.filter(({ m }) => !['implicit', 'enchant', 'rune'].includes(m.domain))
  return {
    typeLine: read.base,
    baseType: read.base,
    ...(frame != null ? { frameType: frame, rarity: read.rarity } : {}),
    identified: !read.unid,
    ...(defences.length ? { properties: defences.map(k => ({ name: k, values: [[String(near(num(k))), 1]], displayMode: 0 })) } : {}),
    ...(gem.length ? { properties: gem.map(k => ({ name: k, values: [[read.props[k], 0]], displayMode: 0, type: k === 'Level' ? 5 : 6 })) } : {}),
    ...own,
    ...(stub && read.name ? { name: read.rarity === 'Rare' ? rareName(id) : read.name } : {}),
    ...(implicit.length && !own.implicitMods ? { implicitMods: asMods(implicit) } : {}),
    ...(enchant.length && !own.enchantMods ? { enchantMods: asMods(enchant) } : {}),
    ...(explicit.length || own.explicitMods ? { explicitMods: [...(own.explicitMods ?? []), ...asMods(explicit)] } : {}),
    ...(own.extended || Object.keys(ext).length ? { extended: { ...ext, ...own.extended } } : {})
  }
}

const FIRST = ['Doom', 'Kraken', 'Gale', 'Storm', 'Rage', 'Vengeance', 'Behemoth', 'Plague', 'Honour', 'Dread', 'Corruption', 'Armageddon', 'Bramble', 'Onslaught', 'Glyph', 'Cataclysm']
const LAST = ['Shell', 'Cloak', 'Ward', 'Suit', 'Veil', 'Keep', 'Pelt', 'Guardian', 'Mantle', 'Wrap', 'Hide', 'Shelter']
const rareName = (id: string) => `${FIRST[Math.floor(rand(`${id}f`) * FIRST.length)]} ${LAST[Math.floor(rand(`${id}l`) * LAST.length)]}`

// Eight sellers all asking 2 div, listed the same second: what the price check
// is given to test one thing. A real page is a ladder over some days.
const LADDER = [0.9, 0.95, 1, 1, 1, 1.05, 1.15, 1.3, 1.4, 1.5]
const AGES = [0.4, 3, 0.2, 19, 7, 1.5, 44, 0.7, 26, 11, 2, 71, 5, 0.1, 33, 15, 9, 52, 1, 21]
function priceStep (amount: number, by: number): number {
  const v = amount * by
  return amount >= 10 ? Math.round(v) : amount >= 1 && by !== 1 ? Math.round(v * 10) / 10 : amount
}

// What poe.ninja says the checked unique, gem or card is worth, as a seller would ask it.
function asked (state: DressState): { amount: number, currency: string } | null {
  const { name, base, rarity } = readItem(state.item)
  const known = rarity === 'Unique' ? name : base
  const inDiv = state.poe2.get(known)
  if (inDiv != null) return inDiv >= 1 ? { amount: inDiv, currency: 'divine' } : { amount: Math.max(1, inDiv * (state.exalts ?? 100)), currency: 'exalted' }
  const rows: Json[] = (state.dense?.itemOverviews ?? []).flatMap((o: Json) => o.type === 'BaseType' ? [] : o.lines).filter((l: Json) => l.name === known)
  if (!rows.length || !['Unique', 'Divination Card'].includes(rarity)) return null
  const links = Math.max(0, .../^Sockets: (.+)$/m.exec(state.item)?.[1].trim().split(' ').map(g => g.split('-').length) ?? [])
  const fits = (l: Json) => links >= 5 ? l.variant?.includes(`${links}L`) : !/\dL/.test(l.variant ?? '')
  const chaos = (rows.find(fits) ?? rows[0]).chaos
  const div = divOf(state.dense) ?? 200
  return chaos >= div ? { amount: chaos / div, currency: 'divine' } : { amount: Math.max(1, chaos), currency: 'chaos' }
}

const seen = new Map<string, number>()
// `anchor`: the recorded listings, or a spec's default ones: priced near what poe.ninja says.
// `now`: the page's own time, which some specs set.
export function dressFetch (body: Json, state: DressState, anchor = false, now = Date.now()): Json {
  const rows: Json[] = (body?.result ?? []).filter(Boolean)
  if (!rows.length || !rows[0].listing) return body
  const prices = rows.map(r => `${r.listing.price?.amount} ${r.listing.price?.currency}`)
  const flat = rows.length >= 4 && new Set(prices).size === 1
  const times = rows.map(r => Date.parse(r.listing.indexed ?? '') || now)
  const spread = Math.max(...times) - Math.min(...times)
  const steady = rows.length > 2 && times.every((t, i) => !i || Math.abs(Math.abs(t - times[i - 1]) - Math.abs(times[1] - times[0])) < 60_000)
  const near = anchor ? asked(state) : null
  // Every copy with the very same defences: a little apart, as real ones are.
  const own = rows.map(r => JSON.stringify(r.item?.extended ?? null))
  const same = rows.length >= 4 && own[0] !== 'null' && new Set(own).size === 1
  rows.forEach((row, i) => {
    const { listing } = row
    if (same) for (const k of ['ar', 'ev', 'es', 'dps', 'pdps', 'edps']) if (row.item.extended[k] > 20) row.item.extended[k] = Math.round(row.item.extended[k] * (1 + rand(`${row.id}|${k}`) * 0.06))
    // Later pages carry on where the first ended.
    if (!seen.has(row.id)) seen.set(row.id, seen.size)
    const nth = seen.get(row.id)!
    const at = rows.length > 1 ? 0.15 + 0.7 * i / (rows.length - 1) : 0.6
    if (near && listing.price) {
      const by = 0.88 + 0.5 * (nth % 40) / 20
      listing.price = { ...listing.price, currency: near.currency, amount: near.amount >= 10 ? Math.round(near.amount * by) : near.currency === 'divine' ? Math.round(near.amount * by * 10) / 10 : Math.max(1, Math.round(near.amount * by)) }
    } else if (flat && listing.price?.amount) listing.price.amount = priceStep(listing.price.amount, LADDER[Math.min(LADDER.length - 1, Math.round(i * (LADDER.length - 1) / (rows.length - 1)))])
    if (anchor || spread < 60_000 || Math.max(...times) > now || (steady && spread < 12 * 86_400_000)) listing.indexed = new Date(now - AGES[nth % AGES.length] * 3_600_000).toISOString()
    if (listing.account?.name) listing.account.name = sellerName(listing.account.name)
    if (listing.account?.lastCharacterName) listing.account.lastCharacterName = sellerName(listing.account.lastCharacterName.replace(/(?<=\d)(?:char|c)$/i, ''))
    // No fee and no note reads as "?": a stash listing that says nothing. Real ones are instant buyouts.
    if (listing.fee == null && !listing.whisper) {
      listing.fee = 400 + Math.floor(rand(row.id) * 9000)
      listing.method = 'psapi'
      if (listing.account) delete listing.account.online
    }
    if (listing.fee != null) { listing.hideout_token ??= `t${i}`; listing.method ??= 'psapi' }
    row.item = dressItem(row.item ?? {}, state, String(row.id), at)
  })
  return body
}

// A bulk exchange's offers: real names, and asking about what poe.ninja says.
export function dressExchange (body: Json, state: DressState, now = Date.now()): Json {
  const rows: Json[] = Object.values(body?.result ?? {}).filter((r: Json) => r?.listing?.offers?.length)
  const worth = (tag: string) => tag === 'divine' ? 1 : tag === 'exalted' && state.exalts ? 1 / state.exalts : state.tags.get(tag)
  const each = (r: Json) => r.listing.offers[0].exchange.amount / r.listing.offers[0].item.amount
  const least = new Map<string, number>()
  for (const r of rows) {
    const pay = r.listing.offers[0].exchange.currency
    least.set(pay, Math.min(least.get(pay) ?? Infinity, each(r)))
  }
  rows.forEach((r, i) => {
    const { exchange, item } = r.listing.offers[0]
    const [want, pay] = [worth(item.currency), worth(exchange.currency)]
    if (want && pay) {
      const by = want / pay * 0.98 / least.get(exchange.currency)!
      const n = exchange.amount * by
      exchange.amount = n / item.amount >= 10 ? Math.round(n) : Math.max(0.1, Math.round(n * 10) / 10)
    }
    r.listing.indexed = new Date(now - AGES[i % AGES.length] * 1_800_000).toISOString()
    if (r.listing.account?.name) r.listing.account.name = sellerName(r.listing.account.name)
    if (r.listing.account?.lastCharacterName) r.listing.account.lastCharacterName = sellerName(r.listing.account.lastCharacterName)
  })
  return body
}

// ---- poe.ninja: today's list under a spec's rows ----
const live = new Map<string, Promise<Json>>()
const get = (url: string) => {
  if (!live.has(url)) live.set(url, fetch(url).then(async r => { if (!r.ok) throw new Error(`${r.status} ${url}`); return await r.json() }))
  return live.get(url)!
}
// poe.ninja's PoE 1 exchange page of one category, with what is traded of each a day.
export const liveExchange = (type: string) => get(`https://poe.ninja/poe1/api/economy/exchange/current/overview?league=Covens&type=${encodeURIComponent(type)}`)
export const liveDense = () => get('https://poe.ninja/poe1/api/economy/current/dense/overviews?league=Covens')

// PoE 2's unique lists, by the app's own name for them (background/poe2/ninja.ts).
export const POE2_ITEM_TYPES: Record<string, string> = { UniqueWeapons: 'UniqueWeapon', UniqueArmours: 'UniqueArmour', UniqueAccessories: 'UniqueAccessory', UniqueFlasks: 'UniqueFlask', UniqueJewels: 'UniqueJewel', UniqueCharms: 'UniqueCharm' }

const divOf = (dense: Json): number | undefined => dense.currencyOverviews?.[0]?.lines.find((l: Json) => l.name === 'Divine Orb')?.chaos
// A spec's rows win, and the others are priced at the spec's divine.
export async function fillDense (own: Json): Promise<Json> {
  const full = await liveDense()
  const by = (divOf(own) ?? divOf(full) ?? 1) / (divOf(full) ?? 1)
  const merge = (key: 'currencyOverviews' | 'itemOverviews') => {
    const types = new Map<string, Json[]>((own[key] ?? []).map((o: Json) => [o.type, [...o.lines]]))
    const named = new Set((own[key] ?? []).flatMap((o: Json) => o.lines.map((l: Json) => l.name)))
    for (const o of full[key] ?? []) {
      const lines = types.get(o.type) ?? []
      // Every variant of a name the spec sets is the spec's.
      for (const l of o.lines) if (!named.has(l.name)) lines.push({ ...l, chaos: Number((l.chaos * by).toPrecision(4)) })
      types.set(o.type, lines)
    }
    return [...types].map(([type, lines]) => ({ type, lines }))
  }
  return { ...own, currencyOverviews: merge('currencyOverviews'), itemOverviews: merge('itemOverviews') }
}

// PoE 2's lists: exchange rows (items + lines by id) and stash rows (by name),
// prices in divines, so only the spec's own rates apply.
export function fillPoe2 (own: Json, full: Json): Json {
  const names = new Map((full.items ?? []).map((i: Json) => [i.id, i]))
  const ownNames = new Set([...(own.items ?? []).map((i: Json) => i.name), ...(own.lines ?? []).map((l: Json) => l.name).filter(Boolean)])
  const ownIds = new Set((own.lines ?? []).map((l: Json) => l.id))
  const lines = (full.lines ?? []).filter((l: Json) => l.name ? !ownNames.has(l.name) : !ownIds.has(l.id) && !ownNames.has((names.get(l.id) as Json)?.name))
  const ids = new Set((own.items ?? []).map((i: Json) => i.id))
  return { ...full, ...own, items: [...(own.items ?? []), ...(full.items ?? []).filter((i: Json) => !ids.has(i.id) && !ownNames.has(i.name))], lines: [...(own.lines ?? []), ...lines] }
}

// Keeps the prices the app was given, for asked().
export function learn (state: DressState, body: Json) {
  if (body.currencyOverviews) { state.dense = body; return }
  const perDiv = body.core?.rates?.exalted
  if (perDiv) state.exalts = perDiv
  const names = new Map((body.items ?? []).map((i: Json) => [i.id, i.name]))
  for (const l of body.lines ?? []) {
    if (l.id && l.primaryValue > 0) state.tags.set(String(l.id), l.primaryValue)
    const name = l.name ?? names.get(l.id)
    if (name && l.primaryValue > 0 && !state.poe2.has(name)) state.poe2.set(name, l.primaryValue)
  }
}

// The page's time, or the machine's when the page can't say.
const pageNow = (page: Page) => Promise.race([page.evaluate(() => Date.now()), new Promise<number>(resolve => { setTimeout(() => { resolve(Date.now()) }, 1000) })]).catch(() => Date.now())

// The week before today that the app keeps for PoE 2, ending at the price it's
// given now: a spec's price with today's week behind it read as "+2982%".
async function weekTo (page: Page, league: string, type: string, served: Json, full: Json) {
  const chaos = served.core?.rates?.chaos
  if (!chaos) return
  const names = new Map((served.items ?? []).map((i: Json) => [i.id, i.name]))
  const fullNames = new Map((full.items ?? []).map((i: Json) => [i.id, i.name]))
  const moves = new Map((full.lines ?? []).map((l: Json) => [l.name ?? fullNames.get(l.id), (l.sparkline ?? l.sparkLine)?.data]))
  const rows: Record<string, number[]> = {}
  for (const l of served.lines ?? []) {
    const name = l.name ?? names.get(l.id)
    const move: Array<number | null> = moves.get(name) as Json ?? (l.sparkline ?? l.sparkLine)?.data ?? []
    if (!name || !(l.primaryValue > 0) || move.length !== 7 || move.some(v => v == null)) continue
    rows[`${type}|${name}|`] = move.slice(0, 6).map(v => l.primaryValue * chaos * (1 + v! / 100) / (1 + move[6]! / 100))
  }
  await page.evaluate(([key, rows]) => {
    const kept = JSON.parse(localStorage.getItem(key as string) ?? 'null')
    if (kept?.days?.length !== 6) return
    Object.assign(kept.prices, rows)
    localStorage.setItem(key as string, JSON.stringify(kept))
  }, [`woke.poe2.priceDays.${league}`, rows] as const).catch(() => {})
}

// Every reply a spec gives on this page passes here on its way out.
export function dressRoutes (page: Page, state: DressState, livePoe2: (url: string) => Promise<string>) {
  const route = page.route.bind(page)
  const wrap = (r: Route): Route => new Proxy(r, {
    get (target, key) {
      if (key !== 'fulfill') { const v = Reflect.get(target, key); return typeof v === 'function' ? v.bind(target) : v }
      return async (reply: Json = {}) => {
        try {
          const url = target.request().url()
          const isFetch = /\/api\/trade2?\/fetch\//.test(url)
          const isDense = /\/dense\/overviews/.test(url)
          const isPoe2 = /poe\.ninja\/poe2\/api\/economy\/.*\/overview/.test(url)
          const isExchange = /\/api\/trade2?\/exchange\//.test(url)
          if ((isFetch || isExchange || ((isDense || isPoe2) && !state.ownPrices)) && (reply.status ?? 200) === 200 && !reply.path) {
            const own = structuredClone(reply.json ?? JSON.parse(String(reply.body)))
            const { siteDefault, ...given } = own
            const full = isPoe2 ? JSON.parse(await livePoe2(url)) : null
            const body = isFetch
              ? dressFetch(given, state, Boolean(siteDefault), await pageNow(page))
              : isExchange
                ? dressExchange(own, state, await pageNow(page))
                : isDense ? await fillDense(own) : fillPoe2(own, full)
            if (isDense || isPoe2) learn(state, body)
            if (isPoe2) {
              const q = new URL(url.slice(url.indexOf('poe.ninja/')).replace(/^/, 'https://')).searchParams
              await weekTo(page, q.get('league') ?? '', POE2_ITEM_TYPES[q.get('type') ?? ''] ?? q.get('type') ?? '', body, full)
            }
            const { json: _json, body: _body, ...rest } = reply
            return await target.fulfill({ contentType: 'application/json', ...rest, body: JSON.stringify(body) })
          }
        } catch (e) { console.log(`[site-dress] left as it was: ${e instanceof Error ? e.message : e}`) }
        return await target.fulfill(reply)
      }
    }
  })
  page.route = (url: Json, handler: Json, opts?: Json) => route(url, (r: Route, req: Json) => handler(wrap(r), req), opts)
  page.on('request', r => {
    if (!/\/api\/trade2?\/search\//.test(r.url())) return
    try { state.search = JSON.parse(r.postData() ?? 'null') } catch {}
  })
}
