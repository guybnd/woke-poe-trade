// Currency weights (beta): endgame currency shows by what the pile is worth,
// not by NeverSink's tiers. Step 1 of moving the whole filter onto scores
// (plan: /mnt/project-files/filter-funnel/score-everything-else.html; the
// tab's design: currency-tab-redesign.html, Guy's picks A, S2, G1, E1).
//
// A pile counts as chaos each × stack; an item whose full stack is worth
// less than Decent counts × stack^0.75 instead (Guy 2026-11-27). Under the line it hides; over it it shows Small,
// and Normal, Decent, Big and Tink start at fixed prices whatever the line.
// Each section can have a Price bias; each item can be set by hand: its step,
// its price, a supply stack, its own look.
//
// The items are the ones NeverSink tiers as currency, essences, fossils,
// oils, delirium orbs, omens, tattoos and ducats. Splinters, lifeforce and
// the like wait for their own step. Prices are poe.ninja's; an item with no
// price gets a guess from NeverSink's tier (marked est.).
// Everywhere by default, the hideout too (levelling.ts: the gate, and the
// levelling floors below maps). The rules sit above everything NeverSink
// has and end with their own Hide, so NeverSink never sees these items. Off (the default), nothing is written.
//
// This file puts the rules in the filter. Its parts: the sections
// (loot-sections.ts), the priced rows (priced-rows.ts, loot-item.ts),
// Strictness (loot-strictness.ts), steps (loot-steps.ts), looks
// (loot-looks.ts), the rules themselves (loot-rules.ts), vendor recipes
// (loot-recipes.ts) and exceptional uniques (exceptional-uniques.ts).
import type { CardFacts } from './card-classes'
import type { ClusterPrice } from './cluster-prices'
import { CURRENCY_TYPE } from './currency-settings'
import type { CStep, CurrencySettings } from './currency-settings'
import type { PriceLookup } from './economy'
import { EXCEPTIONAL_SPECIALS, exceptionalBlocks } from './exceptional-uniques'
import { cond, copyActions, copyConds, firstBlockAt, insertBlocks } from './filter-parts'
import { FLASK_RULE_TYPE } from './flask-classes'
import type { GemLine } from './gem-classes'
import { CLUSTER_BASE_TYPE, JEWEL_TYPE } from './jewel-classes'
import { LV_UNIQUE_STEP, gateConds, lvConds } from './levelling'
import { isPoe2Loot } from './loot-game'
import { pushTo, splitPer } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { currencyLook } from './loot-looks'
import { gemFloors, recipeBlocks } from './loot-recipes'
import { block, charsOf, compileCurrency, compileCurrencyKept, currencyFloors, gemLvFloors } from './loot-rules'
import type { CurrencyCompiled } from './loot-rules'
import { forcedHidden, normalMapOwn } from './loot-steps'
import { faintOn, scaled, startCapped } from './loot-strictness'
import { BLIGHT_TYPE, MAP_KINDS, NORMAL_MAP_CAT, SPECIAL_MAP_CATS, normalMapLook, normalMapTier } from './map-classes'
import { plainMapAnchor } from './map-floor'
import { ownBottom, ownUniqueSpecials } from './own-base'
import type { OwnTables } from './own-lists'
import type { FilterBlock, FilterDoc } from './parse'
import { currencyItems } from './priced-rows'
import { SPECIAL_ROWS, retireSpecial, rowInside, specialAnchor } from './special-gear'
import { FOULBORN_TYPE, REPLICA_TYPE, SIXLINK_CAT, SPECIAL_ROLLS, UNIQUE_CLS, uniqueCategoryOf } from './unique-classes'
import { WEIGHT_TYPE } from './weight-settings'
import { GEAR_CLASSES } from './weights'

const NOTHING: CurrencyCompiled = { blocks: [], items: [], chars: 0 }
const joined = (parts: CurrencyCompiled[]): CurrencyCompiled =>
  ({ blocks: parts.flatMap(x => x.blocks), items: parts.flatMap(x => x.items), chars: parts.reduce((n, x) => n + x.chars, 0) })
// Rows placed by a function of their own below; the rest are one compile.
const PLACED_TYPES = new Set(['gems', 'maps', 'gold', 'jewels', 'league', 'special', 'flasks'])

// Writes the rules above everything else in the filter (like the rare
// weights: build rules, presets and your own rules then go on top).
// `adjust`: a last say on the priced items before they're stepped (sticky
// steps, step-hold.ts), with the settings at this strictness.
export function applyCurrency (doc: FilterDoc, cfg: CurrencySettings, lookup: PriceLookup | null, cards: CardFacts | null = null, gems: readonly GemLine[] | null = null, lists: OwnTables | null = null, clusters: readonly ClusterPrice[] | null = null, adjust?: (items: CurrencyItem[], eff: CurrencySettings) => CurrencyItem[]): CurrencyCompiled | null {
  // Without prices every item would be a guess: leave it to NeverSink. On
  // our own skeleton there's no NeverSink to leave it to, so the guesses
  // (item-guesses.json, day-1 prices) decide until prices come.
  if (!cfg.on) return null
  cfg = startCapped(cfg, doc.strictness)
  if (!lookup) {
    if (ownBottom(doc) < 0) return null
    lookup = () => null
  }
  const priced = currencyItems(doc, lookup, cfg.items, cards, gems, lists, clusters)
  if (!priced.length) return null
  const eff = scaled(cfg, doc.strictness)
  const all = adjust ? adjust(priced, eff) : priced
  const faint = faintOn(cfg, doc.strictness)
  const ofType = (type: string) => all.filter(it => it.type === type)
  const ofCat = (...cats: string[]) => all.filter(it => cats.includes(it.cat))
  const items = all.filter(it => it.cls !== UNIQUE_CLS && !PLACED_TYPES.has(it.type))
  const gemItems = ofType('gems')
  // Gold on its own, so its rules (the line's too) only ever name Gold.
  const gold = ofType('gold')
  const top = [
    items.length ? compileCurrencyKept(eff, items, { faint, lvl: currencyFloors(eff, items) }) : NOTHING,
    gemItems.length ? compileCurrencyKept(eff, gemItems, { faint, floors: gemFloors(eff, lookup), lvl: gemLvFloors(eff) }) : NOTHING,
    gold.length ? compileCurrencyKept(eff, gold, { faint }) : NOTHING
  ]
  insertBlocks(doc, firstBlockAt(doc), top.flatMap(x => x.blocks))
  // Recipes go where NeverSink's own socket recipes start: below Equipment
  // (rares, flasks) and NeverSink's valuable rules (influenced, top bases),
  // so a recipe never caps something worth more.
  // The 6-link one under NeverSink's top-base 6-links, above its other 6-links.
  const recipes = isPoe2Loot() ? [] : recipeBlocks(eff, lookup)
  const ns = doc.chunks.findIndex(ch => ch.kind === 'block' && !(ch as FilterBlock).type?.startsWith('woke->'))
  // On our own skeleton: above its rest rules, not under its catch-all.
  const bottom = ownBottom(doc)
  const anchor = (b?: FilterBlock) => b ? doc.chunks.indexOf(b) : ns >= 0 ? ns : bottom >= 0 ? bottom : doc.chunks.length
  const link6 = recipes.filter(b => b.comment.endsWith(': recipe: 6-link'))
  insertBlocks(doc, anchor(doc.blocks.find(b => b.type === '6l' && b.tier === 'others') ?? doc.blocks.find(b => b.type === '6l')), link6)
  insertBlocks(doc, anchor(doc.blocks.find(b => b.type === 'socketslinks')), recipes.filter(b => !link6.includes(b)))
  // Each goes in as it's made: the order here is the order they're placed in.
  const parts: Array<CurrencyCompiled | null> = [
    { blocks: recipes, items: [], chars: recipes.length * 220 },
    ...top,
    applyFoulborn(doc, eff, ofCat('uniqfoul'), faint),
    applySpecialRolls(doc, eff, ofCat('uniqspec', SIXLINK_CAT), faint),
    applyAt(doc, eff, ofCat('uniqrep'), faint, b => b.type === REPLICA_TYPE),
    applyUniques(doc, eff, all.filter(it => it.cls === UNIQUE_CLS && !['uniqfoul', 'uniqspec', SIXLINK_CAT, 'uniqrep'].includes(it.cat)), faint),
    applySpecialMaps(doc, eff, ofType('maps'), faint),
    cfg.mapNormal === 'auto' ? applyNormalMapPrices(doc, eff, ofCat(NORMAL_MAP_CAT).filter(it => !normalMapOwn(it.name, eff)), faint) : null,
    applyJewels(doc, eff, ofType('jewels').filter(it => it.cat !== 'jewclus'), faint),
    // Cluster jewels: the money enchant rows above NeverSink's cluster price
    // rules, so they win; the band rows under them, as before, so those rules
    // (and the Rules tab's Cluster page) still catch a valuable passive type
    // poe.ninja has no row for (no prices yet, thin listings).
    applyAt(doc, eff, ofCat('jewclus').filter(isEnchant), faint, b => b.type === CLUSTER_PRICE_RULES || b.type === CLUSTER_BASE_TYPE, true),
    applyAt(doc, eff, ofCat('jewclus').filter(it => !isEnchant(it)), faint, b => b.type === CLUSTER_BASE_TYPE, true, b => b.type === CLUSTER_PRICE_RULES),
    // Flasks above NeverSink's flask rules and the quality flask recipe, so the
    // recipe's Small never caps a 30% flask.
    applyAt(doc, eff, ofType('flasks'), faint, b => (b.type != null && FLASK_RULE_TYPE.test(b.type)) || (b.type === CURRENCY_TYPE && /: recipe: /.test(b.comment)), true),
    applyLeague(doc, eff, ofType('league'), faint),
    applySpecial(doc, eff, ofType('special'))
  ]
  return joined(parts.filter(x => x != null))
}
const isEnchant = (it: CurrencyItem): boolean => it.conds?.some(x => x.key === 'EnchantmentPassiveNode') === true

// Normal maps By price estimate (Guy 2026-11-30): each tier row by its
// price, in its tier's map look, just above the plain map rules (under the
// special maps). Rows set by hand are the map floor's (map-floor.ts).
function applyNormalMapPrices (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  const anchor = items.length ? plainMapAnchor(doc) : undefined
  if (!anchor) return null
  const looks = { ...cfg.items }
  for (const it of items) looks[it.name] = { ...looks[it.name], look: { ...normalMapLook(normalMapTier(it.name) ?? 16), ...looks[it.name]?.look } }
  const x = compileCurrency({ ...cfg, items: looks }, items, { faint })
  insertBlocks(doc, doc.chunks.indexOf(anchor), x.blocks)
  return x
}

// Just above the rule given, else above our own skeleton's catch-all rules
// (-1: neither).
const placeAbove = (doc: FilterDoc, b: FilterBlock | undefined): number => b ? doc.chunks.indexOf(b) : ownBottom(doc)
// Shown at a step: not hidden, not Faint.
const shows = (b: FilterBlock): boolean => b.visibility === 'Show' && b.tier !== 'faint'

// Compiled rows go in at `at`, loudest first and then the rest, so rows that
// overlap get the louder step (`asIs`: in the order they come). Nowhere to
// go (-1): at the top with the currency, or not at all.
function placeRows (doc: FilterDoc, parts: CurrencyCompiled[], at: number, { noAnchor, asIs }: { noAnchor: 'top' | 'skip', asIs?: boolean }): CurrencyCompiled | null {
  if (at < 0 && noAnchor === 'skip') return null
  const all = parts.flatMap(x => x.blocks)
  const blocks = asIs ? all : [...all.filter(shows).sort((x, y) => Number(y.tier?.slice(1) ?? 0) - Number(x.tier?.slice(1) ?? 0)), ...all.filter(b => !shows(b))]
  insertBlocks(doc, at < 0 ? firstBlockAt(doc) : at, blocks)
  return { ...joined(parts), blocks }
}

// Blighted and blight-ravaged maps go where NeverSink's blighted maps start,
// one compile per kind so each rule, the line's too, keeps its BlightedMap or
// UberBlightedMap condition and never touches plain maps of those tiers.
function applySpecialMaps (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const out: CurrencyCompiled[] = []
  const kinds = MAP_KINDS.map(k => items.filter(it => it.cat === k.cat)).filter(l => l.length).map(l => compileCurrency(cfg, l, { faint }))
  if (placeRows(doc, kinds, placeAbove(doc, doc.blocks.find(b => b.type === BLIGHT_TYPE)), { noAnchor: 'skip', asIs: true })) out.push(...kinds)
  // The special map folds go above NeverSink's first map rule (its
  // Originator and influenced maps). One compile per item, so each rule, the
  // line's and Faint's too, keeps that item's own conditions and never
  // touches plain maps. Loudest first: a map that is two kinds at once (an
  // Originator map with a Mirage) gets the louder one.
  const special = items.filter(it => SPECIAL_MAP_CATS.has(it.cat))
  if (special.length) {
    // A guessed price never hides a map. Under the line it shows Small in
    // its kind's tint from the tier normal maps show from (Guy 2026-11-28:
    // they fell to NeverSink's purple and all looked alike); lower tiers
    // fall through to NeverSink's rules. Only a section or item set Off by
    // hand hides it.
    const guessed = (it: CurrencyItem) => it.est && !it.own
    const floor = cfg.mapFrom > 1 ? [cond('MapTier', '>=', [Math.min(cfg.mapFrom, 17)])] : []
    const parts = special.map(it => {
      const x = compileCurrency(cfg, [it], { faint })
      if (!guessed(it) || forcedHidden(it, cfg)) return x
      const under = x.blocks.find(b => b.tier === 'faint' || b.comment.endsWith(': under the line'))
      const rest = x.blocks.filter(b => b.tier !== 'faint' && !b.comment.endsWith(': under the line'))
      if (under) rest.push(block(1, [...under.conditions, ...floor], `${it.cat}, guessed, under the line`, currencyLook(1, it.cat, cfg)))
      return { ...x, blocks: rest }
    }).map((x, i) => withPlainMapFloor(x, special[i], cfg))
    if (placeRows(doc, parts, placeAbove(doc, doc.blocks.find(b => b.type?.startsWith('maps'))), { noAnchor: 'skip' })) out.push(...parts)
  }
  return out.length ? { ...joined(out), items } : null
}

// A special map never looks quieter than a plain map of its tier (Guy's pick
// A, 2026-12-01, WOKEPOET-859): the base rules show plain T11-16 maps at 45
// with a sound (Big) and T6-10 at 40 with a sound (Decent), while a special
// row priced at a 1c guess (corrupted implicits, enchanted, unique maps)
// sat at Normal. A shown rule under that step gets a copy at the plain
// look's step for those tiers, above it. A row you set yourself (a step or a
// look) keeps exactly what you set.
export const PLAIN_MAP_STEPS: ReadonlyArray<{ from: number, to?: number, step: CStep }> = [{ from: 11, step: 4 }, { from: 6, to: 11, step: 3 }]
export function withPlainMapFloor (x: CurrencyCompiled, it: CurrencyItem, cfg: CurrencySettings): CurrencyCompiled {
  const e = cfg.items[it.name]
  if (e?.step != null || e?.look || forcedHidden(it, cfg)) return x
  const stepOf = (b: FilterBlock) => b.visibility === 'Show' && b.tier !== 'faint' ? Number(/^s([1-5])$/.exec(b.tier ?? '')?.[1] ?? 0) : 0
  // Shown rules with the same conditions: the loudest is the one that
  // matches (they go loudest first), so a quieter twin (a guess's "under
  // the line" rule) is dead weight and goes.
  const top = new Map<string, FilterBlock>()
  for (const b of x.blocks) {
    if (!stepOf(b)) continue
    const k = JSON.stringify(b.conditions)
    const was = top.get(k)
    if (!was || stepOf(b) > stepOf(was)) top.set(k, b)
  }
  const keep = new Set(top.values())
  const out: FilterBlock[] = []
  const added: FilterBlock[] = []
  for (const b of x.blocks) {
    const s = stepOf(b)
    if (s && !keep.has(b)) continue
    if (s > 0 && s < 4) {
      // The tiers the rule names, when it names them: no copy for a band it can't reach.
      const named = (b.conditions.find(x => x.key === 'BaseType')?.values ?? []).map(v => Number(/^Map \(Tier (\d+)\)$/.exec(v)?.[1])).filter(t => t > 0)
      for (const f of PLAIN_MAP_STEPS) {
        const from = Math.max(f.from, cfg.mapFrom > 1 ? cfg.mapFrom : 1)
        if (s >= f.step || (f.to != null && from >= f.to)) continue
        if (named.length && !named.some(t => t >= from && (f.to == null || t < f.to))) continue
        const tiers = [cond('MapTier', '>=', [from]), ...(f.to != null ? [cond('MapTier', '<', [f.to])] : [])]
        const copy = block(f.step, [...b.conditions, ...tiers], `${it.cat}, as a plain tier ${f.from}+ map`, currencyLook(f.step, it.cat, cfg), it.cat)
        out.push(copy)
        added.push(copy)
      }
    }
    out.push(b)
  }
  if (!added.length && out.length === x.blocks.length) return x
  const dropped = x.blocks.filter(b => !out.includes(b))
  return { ...x, blocks: out, chars: x.chars + charsOf(added) - charsOf(dropped) }
}

// Jewel rows go above NeverSink's first jewel rule (its special corrupted
// ones), one compile per row so each rule keeps its own rarity and item level
// conditions. Loudest first: a corrupted 5-mod abyss jewel of item level 86
// gets the louder of its two rows. Below area level 68 NeverSink decides.
function applyJewels (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const first = doc.blocks.find(b => b.type != null && JEWEL_TYPE.test(b.type))
  return placeRows(doc, items.map(it => compileCurrency(cfg, [it], { faint })), placeAbove(doc, first), { noAnchor: 'skip' })
}

// Rows (each compiled on its own, `rows`) or one list go above the first
// rule `at` finds, loudest first; without one, just under the last rule
// `after` finds, else at the top with the currency. Rows that overlap get
// the louder step.
const CLUSTER_PRICE_RULES = 'jewels->clustereco'
function applyAt (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean, at: (b: FilterBlock) => boolean, rows = false, after?: (b: FilterBlock) => boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const parts = rows ? items.map(it => compileCurrency(cfg, [it], { faint })) : [compileCurrency(cfg, items, { faint })]
  const anchor = doc.blocks.find(at)
  const tail = anchor || !after ? undefined : [...doc.blocks].reverse().find(after)
  return placeRows(doc, parts, tail ? doc.chunks.indexOf(tail) + 1 : placeAbove(doc, anchor), { noAnchor: 'top', asIs: !rows })
}

// League items go at the top with the currency: each row compiled on its own
// (they overlap: an enchanted blueprint is also item level 83+), the priced
// lists a section at a time. Loudest first.
function applyLeague (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const rows = items.filter(it => it.conds)
  const lists = new Map<string, CurrencyItem[]>()
  for (const it of items) if (!it.conds) pushTo(lists, it.cat, it)
  const parts = [...rows.map(it => compileCurrency(cfg, [it], { faint })), ...[...lists.values()].map(l => compileCurrency(cfg, l, { faint }))]
  const placed = placeRows(doc, parts, -1, { noAnchor: 'top' })
  return placed && { ...placed, items }
}

// Special gear (special-gear.ts) goes where NeverSink's influenced rules
// start, one compile per row so each rule keeps its row's conditions, loudest
// first. Nothing is hidden but a row you hid by hand: a row Off, or under the
// line, writes no rule, so the item meets the gear rules below. In maps
// NeverSink's copies of these rules stop.
function applySpecial (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[]): CurrencyCompiled | null {
  if (!items.length) return null
  // Loudest first, but a row set quieter than a wider one goes above that
  // one, or it would never decide.
  const rowOf = new Map(SPECIAL_ROWS.map(r => [r.name, r]))
  const parts = items.map(it => {
    const blocks = compileCurrency(cfg, [it]).blocks
    const loud = blocks.filter(shows)
    const row = rowOf.get(it.name)
    return { row, blocks: cfg.items[it.name]?.step === 0 ? blocks : loud, step: Math.max(0, ...loud.map(b => Number(b.tier?.slice(1)))) }
  })
  const place = (x: typeof parts[number]) => {
    const over = parts.filter(w => w.step > x.step && x.row && w.row && rowInside(x.row, w.row)).map(w => w.step)
    return over.length ? Math.max(...over) + 0.5 : x.step
  }
  const shown = parts.map(x => [place(x), x.blocks] as const).sort((x, y) => y[0] - x[0]).flatMap(x => x[1])
  const at = specialAnchor(doc)
  insertBlocks(doc, at < 0 ? firstBlockAt(doc) : at, shown)
  floorOverWeights(doc, shown)
  retireSpecial(doc, gateConds(cfg))
  return { blocks: shown, items, chars: shown.length * 400 }
}

// Special gear over Rare weights' Hide (NeverSink retirement M8, Guy's pick
// Floor): white, magic and identified rare gear the weights would hide shows
// at its row's step. White and magic go above the weights (they score low
// there), identified rares just above the weights' Hide for them (their mod
// rules above still show them louder). Unidentified rares stay the weights'
// call; their marks are pinned there. Copies: the rows below still take
// what the weights leave (low areas, item levels).
function floorOverWeights (doc: FilterDoc, shown: FilterBlock[]) {
  const first = doc.blocks.find(b => b.type === WEIGHT_TYPE)
  if (!first) return
  const idHide = doc.blocks.find(b => b.type === WEIGHT_TYPE && b.tier === 's0' && b.comment.endsWith(': the rest') && b.conditions.some(x => x.key === 'Identified' && x.values[0] === 'True'))
  const copy = (b: FilterBlock, rarity: string[], identified: boolean): FilterBlock => ({
    ...b,
    comment: `${b.comment}, over the rare weights`,
    conditions: [...copyConds(b.conditions.filter(x => x.key !== 'Rarity' && !(identified && x.key === 'Identified'))), cond('Rarity', '', rarity), ...(identified ? [cond('Identified', '', ['True'])] : [])],
    actions: copyActions(b.actions),
    raw: [],
    dirty: true
  })
  const top: FilterBlock[] = []
  const ids: FilterBlock[] = []
  for (const b of shown) {
    const cls = b.conditions.find(x => x.key === 'Class')
    if (cls && !cls.values.some(v => GEAR_CLASSES.includes(v))) continue
    const rarity = b.conditions.find(x => x.key === 'Rarity')?.values ?? ['Normal', 'Magic', 'Rare']
    const id = b.conditions.find(x => x.key === 'Identified')?.values[0]
    const low = rarity.filter(r => r === 'Normal' || r === 'Magic')
    if (low.length) top.push(copy(b, low, false))
    if (idHide && rarity.includes('Rare') && id !== 'False') ids.push(copy(b, ['Rare'], true))
  }
  if (idHide) insertBlocks(doc, doc.chunks.indexOf(idHide), ids)
  insertBlocks(doc, doc.chunks.indexOf(first), top)
}

// Special unique rolls go just above NeverSink's own special rules, one
// compile per rule so each of its rules, the line's too, keeps that rule's
// conditions. NeverSink's rules stay below for whatever poe.ninja can't price.
function applySpecialRolls (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const anchor = doc.blocks.find(b => b.type === 'uniques' && b.tier != null && b.tier in SPECIAL_ROLLS)
  const byTier = new Map<string, CurrencyItem[]>()
  for (const it of items) for (const x of splitPer(it, cfg)) pushTo(byTier, x.tier ?? '', x)
  const placed = placeRows(doc, [...byTier.values()].map(l => compileCurrency(cfg, l, { faint })), placeAbove(doc, anchor), { noAnchor: 'skip', asIs: true })
  return placed && { ...placed, items }
}

// Foulborn uniques go where NeverSink's Foulborn tiers start, so the plain
// unique rules below never see them. Every rule matches `Foulborn True`.
function applyFoulborn (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  return placeRows(doc, [compileCurrency(cfg, items, { faint })], placeAbove(doc, doc.blocks.find(b => b.type === FOULBORN_TYPE)), { noAnchor: 'skip', asIs: true })
}

// Uniques go where NeverSink's unique tiers start, under its special rules
// that come first (6-link, synthesised, abyss sockets; Foulborn and replicas
// earlier still). The specials NeverSink lists among its tiers (corrupted
// implicits, 5-link, 6 sockets, Vestigial...) are copied in between, so a
// valuable base keeps its loud look, a special one on a cheap base keeps
// NeverSink's, and nothing special is hidden by a price. Below area level 68
// NeverSink's own rules still decide.
function applyUniques (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const anchor = doc.blocks.find(b => b.type === 'uniques' && uniqueCategoryOf(b.tier) != null)
  const at = anchor ? doc.chunks.indexOf(anchor) : ownBottom(doc)
  if (at < 0) return null
  const lv = lvConds(cfg)
  const compiled = compileCurrency(cfg, items, { faint, lvl: lv ? [{ step: LV_UNIQUE_STEP, conds: lv, names: null }] : [] })
  // A plain base's hide never catches its Foulborn uniques: they have their
  // own rows (a cheap plain Agate Amulet hid a 12c Foulborn one).
  for (const b of compiled.blocks) if (b.visibility === 'Hide' && !b.conditions.some(x => x.key === 'Foulborn')) b.conditions.push(cond('Foulborn', '', ['False']))
  const loud = compiled.blocks.filter(b => b.visibility === 'Show' && Number(b.tier?.slice(1)) >= 3)
  const quiet = compiled.blocks.filter(b => !loud.includes(b))
  const area = gateConds(cfg)
  // NeverSink's special unique tiers below the anchor; on our own skeleton
  // our own (own-base.ts).
  const specials = (anchor ? doc.blocks.filter(b => b.index > anchor.index && b.type === 'uniques' && uniqueCategoryOf(b.tier) == null && b.visibility === 'Show' && !b.disabled) : ownUniqueSpecials())
    .map(b => ({
      ...b,
      comment: `$type->${CURRENCY_TYPE} $tier->u-${b.tier} woke: currency weights, NeverSink's ${b.tier} uniques kept above the priced ones`,
      type: CURRENCY_TYPE,
      tier: `u-${b.tier}`,
      conditions: [...area, ...copyConds(b.conditions)],
      actions: copyActions(b.actions),
      dirty: true,
      added: true,
      inherited: true
    }) as FilterBlock)
  // PoE 2: exceptional uniques by their multiplied price, above everything
  // (our own skeleton's always-show specials for them make way).
  const exceptional = isPoe2Loot() ? exceptionalBlocks(cfg, items) : []
  const kept = exceptional.length && !anchor ? specials.filter(b => !EXCEPTIONAL_SPECIALS.has(b.tier?.replace(/^u-/, '') ?? '')) : specials
  const blocks = [...exceptional, ...loud, ...kept, ...quiet]
  insertBlocks(doc, at, blocks)
  return { ...compiled, blocks }
}
