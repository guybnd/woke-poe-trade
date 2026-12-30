// The Loot tab's rows: every item the filter can price, from our own item
// lists and the base filter's rules, each with its price now. loot-rows.ts is
// the way in for screens; the filter's compile takes them from here.
//
// The items are the ones NeverSink tiers as currency, essences, fossils,
// oils, delirium orbs, omens, tattoos and ducats, and since then fragments,
// cards, uniques, gems, maps, jewels, flasks, special gear and league items.
// Prices are poe.ninja's; an item with no price gets a guess (marked est.).
import { ITEMS_ITERATOR, ITEM_BY_REF } from '@/assets/data'
import { replicaBases, uniquesOnBase } from '../shared/uniques-on-base'
import type { CardFacts } from './card-classes'
import type { ClusterPrice } from './cluster-prices'
import { craftedOnly2 } from './crafted2'
import type { CStep, ItemEdit } from './currency-settings'
import { NET_GROUPS } from './economy'
import type { EconomyGroup, PriceLookup, PricePoint } from './economy'
import { baseTypeCond, cond, copyConds } from './filter-parts'
import { FLASK_PAGE, FLASK_ROWS } from './flask-classes'
import { LINEAGE_CAT, LINEAGE_FLOOR, gemBand, gemCategoryOf } from './gem-classes'
import type { GemBand, GemLine } from './gem-classes'
import { CLUSTER_ROWS, JEWEL_ROWS, JEWEL_ROWS2, JEWEL_TYPE, clusterEnchantRows, clusterFloor } from './jewel-classes'
import { CHRONICLE, LEAGUE_PRICED, LEAGUE_ROWS, WOMBGIFTS, WOMBGIFT_BANDS, corpseGuess, wombgiftGuess } from './league-classes'
import { wombgiftRow } from './wombgift-rows'
import { ASSUMED_LEVEL, wombgiftLevel } from '../shared/price-row'
import { isPoe2Loot } from './loot-game'
import { SHARD_OF, pushTo, withEdits } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { GOLD_NAME, THREAD, categoryOf, kindOf } from './loot-sections'
import { BLIGHT_TYPE, MAP_KINDS, NORMAL_MAP_CAT, SPECIAL_MAPS } from './map-classes'
import { ownBottom } from './own-base'
import { itemSource } from './own-lists'
import type { OwnTables } from './own-lists'
import type { FilterBlock, FilterCondition, FilterDoc } from './parse'
import { SPECIAL_ROWS } from './special-gear'
import { fullStack } from './stack-sizes'
import { FOULBORN_PREFIX, FOULBORN_TYPE, REPLICA_GUESS, REPLICA_PREFIX, SIXLINK_CAT, SPECIAL_ROLLS, UNIQUE_CLS, foulCategoryOf, foulGuess, uniqueCategoryOf, uniqueGuess } from './unique-classes'

// NeverSink's currency types this step covers.
const SCOPE = /^(p2->\w+|currency(->(essence|fossil|oil|deliriumorbs|trial->omen|trial->tattoo|ducats|others|deadmansulphur|harvest|heist|splinter|splinter->simulacrum))?|mapenchantments|runesgrafts)$/
// A guess in chaos for an item without a usable price, by NeverSink's tier
// number (t1exalted, t4chaos, t3...): rough, and marked est. in the tab.
const TIER_GUESS = [150, 150, 60, 20, 5, 1.5, 0.5, 0.2, 0.1, 0.05]
const UNTIERED_GUESS = 0.3
// PoE 2 pages whose items are one to a pile.
const P2_SINGLE = new Set(['gems', 'jewels', 'league'])
// NeverSink tiers that it hides: worth nothing much.
const HIDDEN_TIERS = /^(exhide|restex)$/
// PoE 2's Precursor tablet bases (a unique on one goes to Unique tablets).
const TABLET_BASE2 = / Tablet$/
const NOT_UNIQUE = cond('Rarity', '', ['Normal', 'Magic', 'Rare'])

// How many make the whole: 20 shards, 5 scroll fragments.
const SHARDS_IN: Record<string, number> = { 'Scroll Fragment': 5 }
const ANY_PAGE: EconomyGroup = { type: 'any', label: 'Any', ninja: ['*'] }
const UNIQUE_PAGE = NET_GROUPS.find(g => g.unique)!
const FOULBORN_PAGE: EconomyGroup = { ...UNIQUE_PAGE, foulborn: true }
const REPLICA_PAGE: EconomyGroup = { ...UNIQUE_PAGE, replica: true }
function groupOf (type: string): EconomyGroup {
  return NET_GROUPS.find(g => g.type === type) ?? NET_GROUPS[0]
}

// Odd utility items poe.ninja doesn't price (Facetor's Lens, Imprint, Scrying
// Orb): the Other category, not shards or scraps, and not hidden by NeverSink.
function isFree (name: string, cat: string, tier: string | null): boolean {
  return cat === 'other' && !/(Shard|Fragment|Splinter|Scrap)$/.test(name) && !(tier && HIDDEN_TIERS.test(tier))
}

// Names from the game data (empty before it loads, as in some tests).
function gameNames (q: string, keep: (b: { gem?: { transfigured?: boolean } }) => boolean = () => true): string[] {
  try {
    return [...new Set([...ITEMS_ITERATOR(q)].filter(keep).map(b => b.refName))]
  } catch { return [] }
}

export function tierGuess (tier: string | null): number {
  if (tier && HIDDEN_TIERS.test(tier)) return 0.05
  const m = tier?.match(/^t(\d)/)
  return m ? TIER_GUESS[Number(m[1])] ?? UNTIERED_GUESS : UNTIERED_GUESS
}

// A thin price counts, held within ×10 of the tier guess either way.
function thinPrice (p: number, guess: number): number {
  return Math.min(guess * 10, Math.max(guess / 10, p))
}
// A thin price that counts as it is.
const asListed = (p: number): number => p

// A row at its price, before any edit of yours: `quote` (poe.ninja's), a thin
// one as `thin` says, else `guess`.
type Quote = Pick<PricePoint, 'chaos' | 'thin' | 'day1'>
function priceRow (seed: Omit<CurrencyItem, 'chaos' | 'est'>, quote: Quote | null, guess: number, thin: (p: number, guess: number) => number = thinPrice): CurrencyItem {
  const p = quote != null && quote.chaos > 0 ? quote : null
  return { ...seed, chaos: !p ? guess : p.thin ? thin(p.chaos, guess) : p.chaos, est: !p || p.thin || Boolean(p.day1) }
}
// The unique a base's price is for, and of how many (the price's note).
function topOf (note: string | undefined): Pick<CurrencyItem, 'top' | 'of'> {
  const m = note?.match(/^(.*?)(?:, 1 of (\d+))?$/)
  return m?.[1] ? { top: m[1], of: Number(m[2] ?? 1) } : {}
}
// A unique base's size, from the item data (none until it has loaded).
function sizeOf (base: string): { size?: string } {
  const b = ITEM_BY_REF('ITEM', base)?.[0]
  return b ? { size: `${b.w ?? 1}x${b.h ?? 1}` } : {}
}

// Cheap cards and stackables NeverSink keeps loud for their stack (the
// NeverSink diff's pick page): even one shows at least Small up to Very
// strict, however low its price.
export const STACK_CARDS = new Set(['Rain of Chaos', 'The Catalyst', 'Loyalty', "The Flora's Gift", "The Saint's Treasure", 'Glimmer of Hope', 'Jack in the Box'])
export const STACK_SINGLES = new Set(['Primal Crystallised Lifeforce', 'Vivid Crystallised Lifeforce', 'Wild Crystallised Lifeforce', 'Timeless Karui Splinter', 'Timeless Vaal Splinter', 'Timeless Eternal Empire Splinter', 'Clear Oil', 'Sepia Oil', 'Instilling Orb', "Rogue's Marker"])
const STACK_CARDS_TO = 4

// Every row with your edits on it, as the filter file has them (withEdits).
// `cards`: each card's set size and reward fold (card-classes.ts), once read.
// `gems`: poe.ninja's gem lines, each a band (gem-classes.ts).
// `lists`: the Loot tab's own item lists and guesses (own-lists.ts), once read:
// currency, fragments and cards come from them, not NeverSink's lists.
// `clusters`: poe.ninja's cluster jewel lines (cluster-ninja.ts), once read.
export function currencyItems (doc: FilterDoc, lookup: PriceLookup | null, edits: Record<string, ItemEdit> = {}, cards: CardFacts | null = null, gems: readonly GemLine[] | null = null, lists: OwnTables | null = null, clusters: readonly ClusterPrice[] | null = null): CurrencyItem[] {
  return withEdits(pricedRows({ doc, lookup, cards, gems, lists, clusters }), edits)
}

interface Source {
  doc: FilterDoc
  lookup: PriceLookup | null
  cards: CardFacts | null
  gems: readonly GemLine[] | null
  lists: OwnTables | null
  clusters: readonly ClusterPrice[] | null
}
// The rows so far, by name: the first of a name stays, unless a kind that
// owns its names writes it again.
interface Rows extends Source {
  seen: Map<string, CurrencyItem>
  add: (...row: Parameters<typeof priceRow>) => void
  // By the filter's own group, else on any poe.ninja page.
  find: (type: string, name: string) => PricePoint | null
  // The base filter has rules a section stands for. Our own skeleton (no
  // NeverSink file) has every section.
  has: (rule: (b: FilterBlock) => boolean) => boolean
}

// Every row at its price now, none of your edits in it.
function pricedRows (src: Source): CurrencyItem[] {
  const { doc, lookup, lists } = src
  const seen = new Map<string, CurrencyItem>()
  const ownSkeleton = ownBottom(doc) >= 0
  const r: Rows = {
    ...src,
    seen,
    add: (...row) => { seen.set(row[0].name, priceRow(...row)) },
    find: (type, name) => lookup?.(groupOf(type), name) ?? lookup?.(ANY_PAGE, name) ?? null,
    has: rule => ownSkeleton || doc.blocks.some(rule)
  }
  for (const b of itemSource(doc.blocks, lists, lookup, groupOf, ANY_PAGE, UNIQUE_PAGE)) {
    const ucat = b.type === 'uniques' ? uniqueCategoryOf(b.tier) : null
    if (ucat) uniqueRows(r, b, ucat)
    else if (b.type === FOULBORN_TYPE && foulCategoryOf(b.tier)) foulbornRows(r, b)
    else stackRows(r, b)
  }
  // PoE 2 (own-lists2.ts): its own item lists, gold, jewels and tablets only;
  // PoE 1's gems, special rolls, maps, flasks, special gear and league rows
  // aren't PoE 2's.
  if (isPoe2Loot()) {
    goldRow(r)
    for (const j of JEWEL_ROWS2) setRow(r, j, 'jewels', j.bts[0])
    uniqueTabletRows(r)
    return [...seen.values()]
  }
  gemRows(r)
  specialRollRows(r)
  blightedMapRows(r)
  goldRow(r)
  mapRows(r)
  replicaRows(r)
  // Abyss and plain jewels: a row per rarity and item level band; most have a
  // fixed step (no price can judge them), the low abyss bands a guess you set
  // the step or price of.
  if (r.has(b => b.type != null && JEWEL_TYPE.test(b.type))) for (const j of JEWEL_ROWS) setRow(r, j, 'jewels', j.bts[0])
  clusterRows(r)
  flaskRows(r)
  // Corpses (M4a) and Wombgifts (they only had our fallback rule, so Alt+F
  // showed the old card).
  nameRows(r, 'Corpses', 'lgcorpse', 'corpses', corpseGuess, [])
  giftRows(r)
  // Special gear (special-gear.ts): a row per thing a filter can see (a
  // mod's name, fractured, influence...), each at a fixed step you can change.
  for (const s of SPECIAL_ROWS) setRow(r, s, 'special', s.tip)
  leagueRows(r)
  return [...seen.values()]
}

// Uniques: NeverSink's plain tiers, a list of bases and nothing else.
function uniqueRows ({ lookup, lists, seen, add }: Rows, b: FilterBlock, ucat: string) {
  const bt = baseTypeCond(b)
  if (!bt || b.conditions.some(x => x !== bt && x.key !== 'Rarity')) return
  for (const name of bt.values) {
    if (seen.has(name)) continue
    const p = lookup?.(UNIQUE_PAGE, name) ?? null
    // Last league's usual price (its first days' for Early league),
    // else NeverSink's tier guess.
    const last = lists?.rules?.baseGuess(lists, name) ?? null
    // High variance with no world drop among its uniques is a base like any other.
    const own = ucat === 'uniqvar' && p?.drop && !p.drop.uniques.some(u => !u.boss && !u.noDrop && lists?.variable?.has(u.name)) ? (last?.early ? 'uniqearly' : 'uniqplain') : ucat
    const guess = last ? (own === 'uniqearly' ? Math.max(last.chaos, last.first) : last.chaos) : uniqueGuess(b.tier)
    // A boss base that also drops world uniques is priced by those (the
    // boss's own unique is left out); a boss-only one stays Boss drops. A
    // base with a chase unique on it goes to Chase uniques. A base with no
    // world-drop unique at all (Cabalist Regalia, Fishing Rod...) goes
    // there too, whatever NeverSink's tier. A base with a world unique and
    // a boss-only one (Onyx Amulet: Astramentis, Yoke of Suffering) goes to
    // Boss drops, also world drops, from Uniques or High variance; Early
    // league and Chase uniques keep theirs, and so does High variance when
    // the unique with the roll is a world drop. NeverSink's boss tier alone
    // used to decide it, and the Loot tab's own unique lists never use that
    // tier.
    const cat = isPoe2Loot() && craftedOnly2(name) ? 'uniqcraft2' : p?.noWorld ? 'uniqboss' : p?.drop && (own === 'uniqboss' || (p.boss && own === 'uniqplain')) ? 'uniqbossmix' : own
    add({
      name,
      cls: UNIQUE_CLS,
      type: 'uniques',
      tier: b.tier,
      // A base whose only uniques are boss or league drops stays Boss drops,
      // unless one is a chase (PoE 2's Mythic Rite of Passage, prices2.ts).
      cat: p?.drop?.chase.length && (cat !== 'uniqboss' || p.noWorld) && cat !== 'uniqcraft2' ? 'uniqchase' : cat,
      full: 1,
      ...(p?.drop ? {} : topOf(p?.note)),
      ...sizeOf(name),
      ...(p?.drop ? { of: p.drop.of, avg: true, uniques: p.drop.uniques, ...(p.drop.unpriced ? { unpriced: p.drop.unpriced } : {}), ...(p.drop.chase.length ? { chase: p.drop.chase } : {}) } : {})
      // Early league: a thin price never takes it below the guess.
    }, p, guess, own === 'uniqearly' ? Math.max : thinPrice)
  }
}

// Foulborn uniques: NeverSink's Foulborn tiers, a list of bases. Named
// "Foulborn <base>" so they never meet the plain unique on that base.
function foulbornRows ({ lookup, seen, add }: Rows, b: FilterBlock) {
  const bt = baseTypeCond(b)
  if (!bt || b.conditions.some(x => x !== bt && x.key !== 'Rarity' && x.key !== 'Foulborn')) return
  for (const base of bt.values) {
    const name = FOULBORN_PREFIX + base
    if (seen.has(name)) continue
    const p = lookup?.(FOULBORN_PAGE, base) ?? null
    add({
      name,
      cls: UNIQUE_CLS,
      type: 'uniques',
      tier: b.tier,
      cat: foulCategoryOf(b.tier)!,
      full: 1,
      bt: base,
      conds: [cond('Foulborn', '', ['True'])],
      ...topOf(p?.note)
    }, p, foulGuess(b.tier))
  }
}

// Currency and everything listed by name like it: fragments (their own class
// on the Loot tab, but for league threads, which Guy counts as currency),
// divination cards and PoE 2's lists.
function stackRows ({ lists, cards, seen, add, find }: Rows, b: FilterBlock) {
  const frags = b.type === 'fragments'
  const card = b.type === 'divination'
  if (!b.type || !(SCOPE.test(b.type) || frags || card)) return
  const cls = b.conditions.find(x => x.key === 'Class')?.values ?? []
  const bt = baseTypeCond(b)
  const p2 = b.type.startsWith('p2->')
  if (!bt || !cls.length || (!frags && !card && !p2 && !cls.every(x => /Stackable/.test(x)))) return
  for (const name of bt.values) {
    if (seen.has(name)) continue
    const cat = card ? cards?.get(name)?.cat ?? 'cardother' : categoryOf(name, b.type)
    // Prices are in chaos, so poe.ninja doesn't list chaos itself.
    // Threads (and anything poe.ninja lists on another page than the
    // filter's group) are found by name on any page.
    const listed = name === 'Chaos Orb' ? { chaos: 1, thin: false } : find(b.type, name)
    // 20 shards make the orb, so a shard is worth at most a twentieth of
    // it. poe.ninja's shard lines are thin and can be far off (Alchemy
    // Shard at 1.12c): the orb's price caps them.
    const orb = SHARD_OF[name]
    const whole = orb ? (orb === 'Chaos Orb' ? 1 : find(b.type, orb)?.chaos) : undefined
    const part = whole != null && whole > 0 ? whole / (SHARDS_IN[name] ?? 20) : null
    const p = part != null && !(listed != null && listed.chaos > 0 && listed.chaos <= part) ? { chaos: part, thin: false } : listed
    const priced = p != null && !p.thin && p.chaos > 0
    // No price now or last league: the number is a placeholder.
    const none = !priced && lists != null && !lists.guesses.has(name) && !(listed != null && listed.chaos > 0)
    // Last league's typical price, else (NeverSink's lists) its tier's.
    const guess = lists?.guesses.get(name) ?? tierGuess(b.tier)
    add({
      name,
      cls: frags || card ? cls.join('|') : cls.length === 1 ? cls[0] : 'Stackable Currency',
      type: b.type,
      tier: b.tier,
      cat,
      ...(none ? { none: true as const } : {}),
      // Odd items with no solid price (none, or a thin one) always show, and
      // so does one with no price now or last league (it used to fall to our
      // fallback rule, which showed it). A shard priced from its orb has a
      // price (it showed to Very strict as an unpriced 1c).
      ...(none || (!priced && !card && isFree(name, cat, b.tier)) ? { free: true } : {}),
      // Fragments don't stack: one is the whole pile. A card's pile is at
      // most a set (10 until the sizes are read).
      // PoE 2's gems, jewels and relics don't stack either.
      full: card ? cards?.get(name)?.stack ?? 10 : (frags && !THREAD.test(name)) || (p2 && P2_SINGLE.has(kindOf(cat))) ? 1 : fullStack(name),
      ...((card ? STACK_CARDS : STACK_SINGLES).has(name) ? { floor: 1 as CStep, floorTo: STACK_CARDS_TO } : {}),
      ...(p2 && cat === LINEAGE_CAT ? { floor: LINEAGE_FLOOR as CStep } : {}),
      // A plain tablet's row leaves unique ones to Unique tablets' rows.
      ...(p2 && cat === 'tablets2' ? { conds: [NOT_UNIQUE] } : {})
    }, p, guess)
  }
}

function gemRows ({ gems, seen, add }: Rows) {
  if (!gems?.length) return
  const names = new Set(gems.map(g => g.name))
  const clsOf = (name: string) => name.endsWith(' Support') ? 'Support Gems' : 'Skill Gems'
  // A thin band (poe.ninja had no price most days) is often a few hand-set
  // listings: "More Duration Support 21/23c" at 150 div. It counts at most
  // 3× the most valuable solid band of the same gem that is at least as
  // good (level and quality as high, corrupted or not the same): a better
  // copy can't be worth less than a worse one.
  const solidBands = new Map<string, Array<{ band: GemBand, chaos: number }>>()
  for (const g of gems) {
    const band = gemBand(g.variant)
    if (g.thin || !band || !(g.chaos > 0)) continue
    pushTo(solidBands, g.name, { band, chaos: g.chaos })
  }
  const thinCap = (g: GemLine, b: GemBand): number => {
    const better = (solidBands.get(g.name) ?? []).filter(x => x.band.level >= b.level && x.band.quality >= b.quality && x.band.corrupted === b.corrupted)
    return better.length ? Math.max(...better.map(x => x.chaos)) * 3 : Infinity
  }
  for (const g of gems) {
    const band = gemBand(g.variant)
    const name = `${g.name} ${g.variant}`
    if (!band || seen.has(name) || !(g.chaos > 0)) continue
    const conds = [cond('GemLevel', '>=', [band.level])]
    if (band.quality > 0) conds.push(cond('Quality', '>=', [band.quality]))
    if (band.corrupted) conds.push(cond('Corrupted', '', ['True']))
    const cat = gemCategoryOf(g.name, names)
    // The filter names a transfigured gem by its base gem (renameBases):
    // a plain gem's band mustn't catch its transfigured versions.
    if (cat !== 'gemtrans') conds.push(cond('TransfiguredGem', '', ['False']))
    add({ name, cls: clsOf(g.name), type: 'gems', tier: null, cat, full: 1, bt: g.name, conds },
      { chaos: g.thin ? Math.min(g.chaos, thinCap(g, band)) : g.chaos, thin: g.thin }, g.chaos, asListed)
  }
  // A gem poe.ninja has no band for (Vaal and Awakened gems fell to our
  // fallback rule, so Alt+F showed the old card): one row by name from the
  // game data, shown until it has a price.
  for (const name of gameNames('"namespace":"GEM"', b => !b.gem?.transfigured)) {
    if (names.has(name) || seen.has(name)) continue
    add({ name, cls: clsOf(name), type: 'gems', tier: null, cat: gemCategoryOf(name, names), free: true, full: 1, bt: name, conds: [cond('TransfiguredGem', '', ['False'])] }, null, 1)
  }
}

// Special unique rolls: each base of each of NeverSink's special rules,
// with that rule's conditions (6 links, both influences, no sockets...).
function specialRollRows ({ doc, lookup, seen, add, find }: Rows) {
  if (!lookup) return
  const fusing = find('currency', 'Orb of Fusing')
  // No Fusing price yet: about what 20 have cost in past leagues.
  const linkFloor = fusing && fusing.chaos > 0 ? fusing.chaos * 20 : 10
  const linkPrice: Quote = { chaos: linkFloor, thin: !(fusing && fusing.chaos > 0) }
  const plainBases = [...seen.values()].filter(it => it.cls === UNIQUE_CLS && it.type === 'uniques' && !it.conds).map(it => it.name)
  for (const b of doc.blocks) {
    const label = b.type === 'uniques' && b.tier ? SPECIAL_ROLLS[b.tier] : undefined
    if (!label || b.visibility !== 'Show' || b.disabled) continue
    const bt = baseTypeCond(b)
    const conds = copyConds(b.conditions.filter(x => x !== bt && x.key !== 'Rarity'))
    const links = conds.some(x => x.key === 'LinkedSockets')
    const group: EconomyGroup = { ...UNIQUE_PAGE, special: true, links }
    // NeverSink's any-base 6-link rule is one row. A random 6-linked unique
    // is worth its 20 Fusings, not the best 6-linked unique there is ("any
    // unique 6link should not be tink"): priced at the Fusings, never below
    // Big, in the 6-links section's own look. A base whose plain unique is
    // worth more keeps that price (per).
    if (!bt) {
      const name = `Any unique, ${label}`
      if (seen.has(name)) continue
      const lines = plainBases.map(base => ({ base, p: lookup(group, base) })).filter(x => x.p && x.p.chaos > 0)
      if (!lines.length) continue
      const top = lines.reduce((x, y) => y.p!.chaos > x.p!.chaos ? y : x)
      add({
        name,
        cls: UNIQUE_CLS,
        type: 'uniques',
        tier: b.tier,
        cat: links ? SIXLINK_CAT : 'uniqspec',
        full: 1,
        bts: lines.map(x => x.base),
        conds,
        of: lines.length,
        ...(links ? { floor: 4 as CStep, link: linkFloor } : {})
      }, links ? linkPrice : top.p, linkFloor, asListed)
      continue
    }
    for (const base of bt.values) {
      const name = `${base}, ${label}`
      if (seen.has(name)) continue
      const p = lookup(group, base)
      if (!p || !(p.chaos > 0)) continue
      add({
        name,
        cls: UNIQUE_CLS,
        type: 'uniques',
        tier: b.tier,
        cat: links ? SIXLINK_CAT : 'uniqspec',
        // A 6-link (Tabula) by its Fusings, or its base's plain unique when
        // that's worth more, never its 6-link market: late in the league a
        // 6-link Tabula is near worthless.
        ...(links ? { floor: 4 as CStep, link: linkFloor } : {}),
        full: 1,
        bt: base,
        ...sizeOf(base),
        conds,
        ...topOf(p.note)
      }, links ? linkPrice : p, linkFloor, asListed)
    }
  }
}

// Blighted and blight-ravaged maps: a tier poe.ninja prices is an item;
// one it doesn't stays NeverSink's.
function blightedMapRows ({ doc, lookup, add }: Rows) {
  if (!lookup || !doc.blocks.some(b => b.type === BLIGHT_TYPE)) return
  for (const k of MAP_KINDS) {
    const group: EconomyGroup = { type: k.cat, label: k.prefix, ninja: [k.ninja] }
    // Blighted maps stop at tier 16 (no "Map (Tier 17)" base to name).
    for (let t = 1; t <= 16; t++) {
      const name = `${k.prefix} (Tier ${t})`
      const p = lookup(group, name)
      if (!p || !(p.chaos > 0)) continue
      add({ name, cls: 'Maps', type: 'maps', tier: null, cat: k.cat, full: 1, bt: `Map (Tier ${t})`, conds: [cond(k.cond, '', ['True'])] }, p, p.chaos, asListed)
    }
  }
}

// Gold ("we also missing a gold section"): no trade price, so one row, its
// piles stepped by size on the Gold ruler.
function goldRow ({ seen, has }: Rows) {
  if (!has(b => b.conditions.some(x => x.key === 'BaseType' && x.values.includes('Gold')))) return
  seen.set(GOLD_NAME, { name: GOLD_NAME, cls: '', type: 'gold', tier: null, cat: 'gold', chaos: 0, est: true, full: 1e7, bt: 'Gold' })
}

function mapRows ({ lookup, add, has }: Rows) {
  if (!lookup || !has(b => b.type?.startsWith('maps') === true)) return
  const group: EconomyGroup = { type: 'maps', label: 'Maps', ninja: ['Map'] }
  // Normal maps: a row per tier, priced by poe.ninja when it lists the
  // tier, else a guess. They show by the Maps slider, not price.
  for (let t = 1; t <= 16; t++) {
    const name = `Map (Tier ${t})`
    add({
      name,
      cls: 'Maps',
      type: 'maps',
      tier: null,
      cat: NORMAL_MAP_CAT,
      full: 1,
      bt: name,
      conds: [cond('MapTier', '==', [t]), cond('BlightedMap', '', ['False']), cond('UberBlightedMap', '', ['False'])]
    }, lookup(group, name), 0.5, asListed)
  }
  // Special maps: endgame and guardian maps priced by poe.ninja, the rest
  // from a guess.
  for (const m of SPECIAL_MAPS) {
    // Unique maps: every one the item data knows, on poe.ninja's
    // UniqueMap page; the cheapest solid line is what any of them sells
    // for at least. The most valuable one shows on the row.
    const names = m.uniqueMaps ? uniquesOnBase('Map') : m.ninja ?? []
    const all = names.map(n => ({ n, p: m.uniqueMaps ? lookup(ANY_PAGE, n) : lookup(group, n) })).filter((x): x is { n: string, p: NonNullable<typeof x.p> } => !!x.p && x.p.chaos > 0)
    const solid = m.uniqueMaps ? all.filter(x => !x.p.thin) : all
    const prices = (solid.length ? solid : all).map(x => x.p)
    if (m.ninja && !prices.length) continue
    const top = m.uniqueMaps && all.length ? all.reduce((a, b) => (b.p.chaos > a.p.chaos ? b : a)).n : null
    add({
      name: m.name,
      cls: 'Maps',
      type: 'maps',
      tier: null,
      cat: m.cat,
      full: 1,
      ...(top ? { bt: top, top, of: all.length } : m.bts.length ? { bt: m.bts[m.bts.length - 1] } : {}),
      bts: m.bts,
      conds: copyConds(m.conds)
    }, cheapest(prices), m.guess ?? 1, asListed)
  }
}

// Replica uniques (M4a): a row per base a Replica drops on, priced by its
// most valuable Replica. Every rule matches `Replica True`.
function replicaRows ({ lookup, seen, add }: Rows) {
  if (!lookup) return
  for (const base of replicaBases()) {
    const name = REPLICA_PREFIX + base
    if (seen.has(name)) continue
    const p = lookup(REPLICA_PAGE, base)
    add({ name, cls: UNIQUE_CLS, type: 'uniques', tier: null, cat: 'uniqrep', full: 1, bt: base, conds: [cond('Replica', '', ['True'])], ...topOf(p?.note) }, p, REPLICA_GUESS)
  }
}

// A row of conditions with a guess or a fixed step (jewels, special gear,
// league items).
function setRow ({ add }: Rows, r: { name: string, cls: string, cat: string, guess: number, fixed?: CStep, floor?: CStep, offFrom?: number, bts: string[], conds: FilterCondition[], of?: number, uniques?: CurrencyItem['uniques'], unpriced?: string }, type: string, bt: string | undefined) {
  add({
    name: r.name,
    cls: r.cls,
    type,
    tier: null,
    cat: r.cat,
    full: 1,
    ...(r.fixed != null ? { fixed: r.fixed } : {}),
    ...(r.floor ? { floor: r.floor } : {}),
    ...(r.offFrom != null ? { offFrom: r.offFrom } : {}),
    ...(bt ? { bt } : {}),
    bts: [...r.bts],
    conds: copyConds(r.conds),
    ...(r.uniques ? { of: r.of, uniques: r.uniques, ...(r.unpriced ? { unpriced: r.unpriced } : {}) } : {})
  }, null, r.guess)
}

// PoE 2's unique Precursor tablets: a row per tablet base with uniques, in
// Unique tablets (Always show), apart from the plain tablet's row; priced
// by its uniques, else 1 ex.
function uniqueTabletRows (r: Rows) {
  for (const [base] of r.lists?.bases?.() ?? []) {
    if (!TABLET_BASE2.test(base)) continue
    const p = r.lookup?.(UNIQUE_PAGE, base) ?? null
    setRow(r, { name: `Unique ${base}`, cls: 'Tablet', cat: 'uniqtablet2', guess: p != null && p.chaos > 0 ? p.chaos : 1, bts: [base], conds: [cond('Rarity', '', ['Unique'])], ...(p?.drop ? { of: p.drop.of, uniques: p.drop.uniques, unpriced: p.drop.unpriced } : {}) }, 'uniques', base)
  }
}

// Cluster jewels: band rows at the cheapest cluster jewel of the band on
// poe.ninja, else a guess, and a row for each money enchant.
function clusterRows ({ clusters, add }: Rows) {
  const enchants = clusters?.length ? clusterEnchantRows(clusters) : []
  for (const r of [...enchants, ...CLUSTER_ROWS]) {
    const floor: number | null = 'chaos' in r ? (r as { chaos: number }).chaos : clusters?.length ? clusterFloor(r, clusters) : null
    add({ name: r.name, cls: r.cls, type: 'jewels', tier: null, cat: r.cat, full: 1, bt: r.bts[0], bts: r.bts, conds: copyConds(r.conds) },
      floor == null ? null : { chaos: floor, thin: false }, r.guess)
  }
}

// Life and mana flasks and tinctures (M4a): a guess each.
// White rows at a trade guess (poe.ninja's Flask page prices aren't white
// bases, flask-classes.ts); quality rows at their cheapest base's
// poe.ninja price as a floor (it doesn't split by quality), est.
function flaskRows ({ lookup, add }: Rows) {
  const group: EconomyGroup = { type: 'flasks', label: 'Flasks', ninja: [FLASK_PAGE] }
  for (const r of FLASK_ROWS) {
    const base = cheapest(solidPrices(lookup, group, r.ninja?.bases ?? []))?.chaos ?? null
    const quality = r.conds.some(x => x.key === 'Quality' && x.op === '>=')
    const price = base == null ? null : r.ninja?.max ? Math.max(base, r.guess) : base
    add({
      name: r.name,
      cls: r.cls,
      type: 'flasks',
      tier: null,
      cat: r.cat,
      ...(!r.ninja ? { why: 'A guess from trade: poe.ninja\'s flask prices aren\'t what a white base sells for' } : {}),
      ...(price != null && quality ? { why: r.ninja?.max && price === r.guess ? 'A guess: its base sells for less on poe.ninja, and poe.ninja doesn\'t count quality' : 'Its cheapest base on poe.ninja; quality not counted' } : {}),
      ...(r.floor ? { floor: r.floor } : {}),
      ...(r.off ? { off: true as const } : {}),
      full: 1,
      bt: r.tip,
      bts: r.bts,
      conds: copyConds(r.conds)
    }, price == null ? null : { chaos: price, thin: quality }, r.guess, asListed)
  }
}

// League items priced by name: the names from the game data's lists, else the
// filter's own rules (`group` a rule type), else a known list.
function nameRows ({ doc, lookup, lists, seen, add }: Rows, cls: string, cat: string, group: string | EconomyGroup, guessOf: (name: string) => number, fallback: string[]) {
  const fromLists = lists?.lists.filter(r => r[1] === cls).map(r => r[0]) ?? []
  const fromRules = typeof group !== 'string' ? [] : [...new Set(doc.blocks.filter(b => b.type === group).flatMap(b => baseTypeCond(b)?.values ?? []))]
  const page = typeof group === 'string' ? groupOf(group) : group
  for (const name of fromLists.length ? fromLists : fromRules.length ? fromRules : fallback) {
    if (seen.has(name)) continue
    const p = lookup?.(page, name) ?? null
    // No price at all: it counts as 1c (shows while 1c clears the line).
    add({ name, cls, type: 'league', tier: null, cat, ...(!(p != null && p.chaos > 0) ? { free: true } : {}), full: 1 }, p, guessOf(name))
  }
}

// PoE 1's Wombgifts: poe.ninja prices each by item level and the low ones are
// the dear ones, so a row per level. A level it doesn't list counts as a map
// drop; with that one missing too, a guess (never another level's price).
const GIFT_PAGES = new Map(WOMBGIFT_BANDS.map(b => [b.level, { ...groupOf('wombgifts'), level: b.level }]))
function giftRows ({ lookup, lists, add }: Rows) {
  const names = lists?.lists.filter(r => r[1] === 'Wombgifts').map(r => r[0]) ?? []
  const mapDrop = GIFT_PAGES.get(wombgiftLevel(WOMBGIFTS[0], ASSUMED_LEVEL)!)!
  for (const name of names.length ? names : WOMBGIFTS) {
    for (const b of WOMBGIFT_BANDS) {
      const p = lookup?.(GIFT_PAGES.get(b.level)!, name) ?? lookup?.(mapDrop, name) ?? null
      add({
        name: wombgiftRow(name, b.text),
        cls: 'Wombgifts',
        type: 'league',
        tier: null,
        cat: 'lgwomb',
        ...(!(p != null && p.chaos > 0) ? { free: true } : {}),
        full: 1,
        bt: name,
        level: b.level,
        conds: copyConds(b.conds)
      }, p, wombgiftGuess(name))
    }
  }
}

// League items (Guy's League A): priced sections by name, the rest a row
// per thing a filter can see, each a guess you can change.
function leagueRows (r: Rows) {
  const { doc, lookup, lists, seen, add } = r
  const pageOf = (sec: { cat: string, ninja: string[] }): EconomyGroup => ({ type: sec.cat, label: sec.cat, ninja: sec.ninja })
  if (r.has(b => b.type === 'expedition->logbook' || b.type?.startsWith('heist->') === true || b.type === 'viscera' || b.type === 'miscmapitemsextra')) {
    for (const row of LEAGUE_ROWS) setRow(r, row, 'league', row.tip ?? row.bts[0])
    for (const sec of LEAGUE_PRICED) {
      for (const b of doc.blocks) {
        if (b.type !== sec.type || !sec.tiers.includes(b.tier ?? '')) continue
        for (const name of baseTypeCond(b)?.values ?? []) {
          if (seen.has(name)) continue
          add({ name, cls: sec.cls, type: 'league', tier: b.tier, cat: sec.cat, full: 1 }, lookup?.(pageOf(sec), name) ?? null, sec.guess(b.tier), asListed)
        }
      }
    }
    const named = lookup?.(pageOf(CHRONICLE), CHRONICLE.name) ?? null
    const p = named ?? cheapest(solidPrices(lookup, pageOf(CHRONICLE), CHRONICLE.rooms))
    add({
      name: CHRONICLE.name,
      cls: '',
      type: 'league',
      tier: null,
      cat: CHRONICLE.cat,
      ...(!named && p ? { why: 'The cheapest Chronicle on poe.ninja, which lists them by room' } : {}),
      full: 1
    }, p, CHRONICLE.guess, asListed)
  }
  // Viscera and Reliquary keys the base filter's tiers didn't list (our own
  // skeleton has none): a row each from the game data, priced by name
  // (every item gets a Loot row, so Alt+F's Loot card).
  if (!lists?.lists.length) return
  for (const sec of LEAGUE_PRICED) {
    nameRows(r, sec.cat === 'lgkeys' ? 'Vault Keys' : sec.cls, sec.cat, pageOf(sec), () => sec.guess(null), sec.cat === 'lgviscera' ? gameNames('"category":"Viscera"') : [])
  }
}

const cheapest = (prices: PricePoint[]): PricePoint | null => prices.length ? prices.reduce((a, b) => (b.chaos < a.chaos ? b : a)) : null
const solidPrices = (lookup: PriceLookup | null, group: EconomyGroup, names: readonly string[]): PricePoint[] =>
  names.map(n => lookup?.(group, n) ?? null).filter((p): p is PricePoint => p != null && !p.thin && p.chaos > 0)
