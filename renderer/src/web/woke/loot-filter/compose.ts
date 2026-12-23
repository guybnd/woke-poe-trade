// The filter the editor writes: NeverSink's text with everything applied, in
// order: build rules, the presets' own rules, your rules, price moves, your
// edits, the presets' changes to NeverSink's rules, then the safety net.
// Pure, so the tests run the same path the save does (store.ts compose).
import { setTuning } from './tuning'
import { applyFlasks } from './flask-weights'
import { GEAR_TO_LOOT, SPECIAL_ROWS, casePts } from './special-gear'
import type { WeightSettings } from './weight-settings'
import type { ItemEdit, CurrencySettings } from './currency-settings'
import { parseFilterCopy } from './parse'
import type { FilterBlock, FilterDoc } from './parse'
import { ownBaseText, ownGearHideFrom } from './own-base'
import { ownBaseText2, oversocketBlocks2, vaalUniqueBlocks } from './own-base2'
import { gameKinds, gameNameCheck, nameCheck, ruleBlocks } from './rules'
import type { OwnRule } from './rules'
import { applyPresetChanges, colourBlindActions, presetBlocks, scaleVolume, speedBootsBlock } from './preset-rules'
import { levellingOnly, lootPresets, migratedPresets } from './loot-presets'
import type { Presets } from './presets'
import type { UniqueBreakdown } from './preset-rules'
import { applyEdits } from './edits'
import { applyGear } from './gear'
import type { EditStatus, FilterEdit } from './edits'
import { POE2_BUILD_RULES, buildRuleBlocks, insertBuildBlocks } from './build-rules'
import type { BuildRuleInput, BuildRuleSwitches } from './build-rules'
import { NET_GROUPS, applyPriceMoves, movesOutOfPlace } from './economy'
import type { EconomyGroup, PriceLookup, PriceMove } from './economy'
import { SAFETY_RULE_TYPE, auditBases, lastLookup, netFromAudit, safetyBlocks, stackNet, valuableFromAudit, withLast } from './safety'
import type { BaseVerdict, NetList, SafetyNet } from './safety'
import { applyLook } from './look'
import { gemBaseName, renameBases } from './gem-bases'
import { CLUSTER_PRICE_TYPE, applyClusterPrices } from './cluster-prices'
import type { ClusterPrice } from './cluster-prices'
import type { BaseRename } from './gem-bases'
import { applyWeights, filterBases, gearClasses, ilvlSteps, loudAt, stepOf, withLine } from './weights'
import type { IdGroup } from './id-mods'
import { applyCurrency } from './currency-weights'
import { recipeStep } from './loot-recipes'
import { scaled, shownLevel, startCapped, withStart } from './loot-strictness'
import { stacksFor } from './loot-steps'
import { levellingGearBlocks, questlikeBlocks, retireNeverSinkLevelling } from './levelling-gear'
import { lvConds } from './levelling'
import { applyMapFloor, applyMapLooks } from './map-floor'
import type { CardFacts } from './card-classes'
import type { GemLine } from './gem-classes'
import type { OwnTables } from './own-lists'
import type { CurrencyItem } from './loot-item'
import { holdSteps } from './step-hold'
import type { PriceReview, ReviewMode, StepHold, StepMove } from './step-hold'
import type { BaseRow } from './weights'
import { keepPoe2Conditions } from './game-conditions'
import { isPlaceholderName } from './item-search'
import { chancingBlocks, chancingShown, retireNeverSinkChancing } from './chancing'
import type { ChanceBase } from './chancing'

// The safety net's rule names (safetyBlocks): items, uniques, stacks20...
const NET_TIER = /^(items|uniques|stacks\d+)$/

export interface ComposeInput {
  presets: Presets
  rules: OwnRule[]
  edits: FilterEdit[]
  buildRules: BuildRuleSwitches
  build: BuildRuleInput | null
  // Price moves in effect (price tiers on, this league's).
  moves: PriceMove[]
  safetyNet: SafetyNet
  prices: {
    lookup: PriceLookup | null
    // The Loot tab's lookup (always a base's best unique); lookup when unset.
    loot?: PriceLookup | null
    // The safety net's own lookup (never the "cheapest unique" setting).
    safety: PriceLookup | null
    breakdown: UniqueBreakdown | null
    // Types the price snapshot has at all.
    pricedTypes?: Set<string> | null
    // PoE 2's safety net (poe2/safety2.ts, loaded on demand): what it lists
    // for a filter; null before PoE 2's item lists and prices are in.
    net2?: ((doc: FilterDoc) => NetList) | null
    // Every base's chancing worth (chancing.ts chanceBases), and a divine in
    // the same unit (chaos; exalts in PoE 2). Without them NeverSink's
    // chancing tiers stay.
    chance?: readonly ChanceBase[] | null
    divine?: number | null
  }
  // Bases for the dust preset's price rule, or null.
  dustList: string[] | null
  // What you held back from the net: "Not for me", or moved down yourself.
  heldBack: (v: BaseVerdict) => boolean
  stackHeld: (group: EconomyGroup, base: string) => boolean
  // poe.ninja's cluster jewel prices for this league, or null.
  clusterPrices?: ClusterPrice[] | null
  // Names the game's filter can't take and what to write instead; the game
  // data's transfigured gems unless given (tests).
  renameBase?: BaseRename
  // Divination cards' set sizes and reward folds, once read (card-facts.ts).
  cards?: CardFacts | null
  // poe.ninja's gem lines, each a band (gem-classes.ts).
  gems?: readonly GemLine[] | null
  // The Loot tab's own item lists and guesses (own-lists.ts), once read.
  own?: OwnTables | null
  // Identified gear's mod lists for Rare weights (id-mods.ts), once read.
  ids?: IdGroup[] | null
  // Write onto our own skeleton (own-base.ts) instead of NeverSink's file,
  // at the strictness NeverSink's file has (NeverSink retirement M3).
  ownBase?: boolean
  // Sticky steps (step-hold.ts): the prices items counted at last time, for
  // this league. Absent: prices step as they are (tests, before it's read).
  // review: Review price moves is on (step-hold.ts).
  // doubt: a price that needs a second look before it moves an item (price-review.ts itemDoubt).
  stepHold?: { hold: StepHold | null, league: string, now: number, review?: ReviewMode, doubt?: (it: CurrencyItem) => boolean } | null
  // Work out lootSig (only the written filter needs it).
  lootSig?: boolean
  // League start mode's cap (league-start.ts), or null when it's off.
  startCap?: number | null
  // Which game the filter is for: PoE 2 writes onto its own skeleton
  // (own-base2.ts) and leaves out what only PoE 1's items have (rare
  // weights, flasks, cluster jewels, map tiers, levelling gear, build rules).
  game?: 'poe1' | 'poe2'
  // PoE 2: keeps only names the game knows (poe2/filter-names.ts
  // keepGameNames, loaded on demand by the store).
  gameNames?: ((doc: FilterDoc) => unknown) | null
}

export interface Composed {
  doc: FilterDoc
  results: Map<number, EditStatus>
  buildCount: number
  netCount: number
  // Of netCount, the bases caught only as small stacks (Prices lists items, not these).
  netStackCount: number
  netList: string
  netFresh: NetList | null
  movesFit: number
  outOfPlace: PriceMove[]
  presetChanges: number
  presetSig: string
  // Rules the Gear page wrote, and NeverSink rules it replaced.
  gearBlocks: number
  gearReplaced: number
  // What the cluster price rules name after following prices ('' when untouched).
  clusterSig: string
  // The Loot tab's rules as written (what prices step): the store writes the
  // file by itself when only these moved (store.ts lootSig).
  lootSig: string
  // Rules the rare weights wrote (0 when off), and about how many characters.
  weightRules: number
  weightChars: number
  // The bases the weights were written from (empty when off).
  weightBases: BaseRow[]
  // Rules the currency weights wrote (0 when off), about how many
  // characters, and the items they priced.
  currencyRules: number
  currencyChars: number
  currencyItems: CurrencyItem[]
  // What sticky steps counted each item at in this build (null: not run).
  stepHold: StepHold | null
  // Review mode: the price moves waiting for you, and the ones you kept.
  priceReview: PriceReview[]
  // Moves the build made by itself, and the ones about to (step-hold.ts).
  priceMoved: StepMove[]
  priceSoon: StepMove[]
}

// One name the game doesn't know in a BaseType list and it refuses the whole
// filter (Guy 2026-11-28: "Vaal Absolution (Absolution of ..." from a price
// list). The rules woke writes keep only names the game data knows (or our
// own item lists, from the same data), not ones only NeverSink's file names;
// a rule left with an empty list is written commented out.
export function dropUnknownBases (doc: FilterDoc, own?: OwnTables | null): number {
  const known = gameNameCheck(own?.lists)
  let dropped = 0
  for (const b of doc.blocks) {
    if (!b.type?.startsWith('woke->') || b.disabled) continue
    for (const c of b.conditions) {
      if (c.key !== 'BaseType') continue
      const keep = c.values.filter(v => known('BaseType', v))
      if (keep.length === c.values.length) continue
      dropped += c.values.length - keep.length
      c.values = keep
      b.dirty = true
      if (!keep.length) b.disabled = true
    }
  }
  return dropped
}

// What prices step: the Loot tab's rules and the chancing rule. Without a
// chancing rule it reads as it did before there was one.
function lootSigOf (currency: readonly FilterBlock[], chancing: readonly FilterBlock[]): string {
  if (!currency.length && !chancing.length) return ''
  const loot = currency.map(b => [b.type, b.tier, b.disabled, b.conditions])
  return JSON.stringify(chancing.length ? [...loot, ...chancing.map(b => [b.type, b.tier, b.conditions])] : loot)
}

export function composeFilter (text: string, cfg: ComposeInput): Composed {
  // The tuning's numbers for every level (tuning.ts).
  setTuning(cfg.presets.currency.tuning)
  const poe2 = cfg.game === 'poe2'
  const header = /^#\s*TYPE:\s*(\S+)/m.exec(text.slice(0, 4000))?.[1] ?? null
  const next = parseFilterCopy(poe2 ? ownBaseText2(header, cfg.startCap ?? null, cfg.presets.currency.on ? cfg.presets.currency.mapFrom : 1) : cfg.ownBase ? ownBaseText(header, cfg.startCap ?? null) : text)
  // The Loot tab's first-time carry-over, even before the tab is opened.
  const presets0 = migratedPresets(cfg.presets)
  // League start mode: Strictness no stricter than its cap, everywhere it's read.
  const migrated = cfg.startCap == null ? presets0 : { ...presets0, currency: startCapped(withStart(presets0.currency, cfg.startCap), next.strictness) }
  // Rare weights (beta) first, so everything below goes on top of them.
  // PoE 2 scores its gear the same way, on its own bases, ranks and item
  // levels (weights.ts); the identified-mod rows read PoE 1's affix table, so
  // they stay off there.
  const weightBases = cfg.presets.weights.on ? filterBases(next, cfg.presets.weights.ranks, cfg.presets.weights.extra) : []
  // The line where Strictness puts it (Guy's A, 2026-11-29).
  const weights = applyWeights(next, { ...withLine(cfg.presets.weights, shownLevel(migrated.currency, next.strictness)), level: shownLevel(migrated.currency, next.strictness) }, weightBases, poe2 ? [] : cfg.ids ?? [])
  // Utility flasks score on the same line (Equipment › Flasks).
  // PoE 2: charms and life and mana flasks (flask-weights.ts FLASK_SETS2).
  applyFlasks(next, cfg.presets.weights, migrated.currency.palette !== 'vivid', shownLevel(migrated.currency, next.strictness))
  // Currency weights (beta) the same way: above everything NeverSink has.
  // Special cases (Guy's S5): each special row's points on the Gear line set
  // its step; off or under the line, it has no rule and the rest decides.
  const level = shownLevel(migrated.currency, next.strictness)
  const cur = { ...migrated.currency, items: { ...migrated.currency.items, ...specialCaseEdits(cfg.presets.weights, migrated.currency.items, level) } }
  let stepHold: StepHold | null = null
  let priceReview: PriceReview[] = []
  let priceMoved: StepMove[] = []
  let priceSoon: StepMove[] = []
  const sh = cfg.stepHold
  const adjust = sh ? (items: CurrencyItem[], eff: CurrencySettings) => {
    const r = holdSteps(items, eff, stacksFor, sh.hold, sh.league, sh.now, sh.review ?? false, sh.doubt)
    stepHold = r.next
    priceReview = r.review
    priceMoved = r.moved
    priceSoon = r.soon
    return r.items
  } : undefined
  const currency = applyCurrency(next, cur, cfg.prices.loot ?? cfg.prices.lookup, cfg.cards, cfg.gems, cfg.own, cfg.clusterPrices, adjust)
  // Maps under the Loot tab's tier slider hide.
  if (!poe2) {
    applyMapFloor(next, migrated.currency)
    applyMapLooks(next, migrated.currency)
  }
  const input = cfg.build
  // Gear while levelling (Loot › Levelling): over NeverSink's levelling
  // gear, under the build rules, presets and your own rules. PoE 2 gets the
  // same template rules on its own classes (levelling-gear.ts).
  if (currency) {
    if (!poe2) retireNeverSinkLevelling(next, migrated.currency)
    insertBuildBlocks(next, [...(poe2 ? [...vaalUniqueBlocks(), ...oversocketBlocks2(weights && !cfg.presets.weights.off?.includes('xsock') ? { classes: gearClasses(), from: ilvlSteps().i68 } : undefined)] : questlikeBlocks()), ...levellingGearBlocks(migrated.currency, cfg.presets.weapons, input ? { weaponClasses: input.weaponClasses, rareBases: input.rareBases } : null, shownLevel(migrated.currency, next.strictness))])
  }
  if (cfg.ownBase || poe2) ownGearHideFrom(next, currency && !poe2 ? lvConds(migrated.currency) : null, poe2)
  // Build rules go in first, so edits to them (restyles) apply on top.
  let buildCount = 0
  if (input) {
    // PoE 2: gems drop uncut and sockets have no colours (build-rules.ts).
    const blocks = poe2
      ? buildRuleBlocks({ ...input, gems: [], linkColours: [] }, { ...cfg.buildRules, gems: false, links: false }, POE2_BUILD_RULES)
      : buildRuleBlocks(input, cfg.buildRules)
    insertBuildBlocks(next, blocks)
    buildCount = blocks.length
  }
  // Presets the Loot tab covers leave maps to it (lootPresets).
  const presets = lootPresets(migrated, currency != null, recipeStep(scaled(migrated.currency, next.strictness), 'rgb', cfg.prices.loot ?? cfg.prices.lookup))
  // Presets' rules, then your own rules above them: yours win.
  // PoE 2 has only the movement speed boots one (Loot › Levelling).
  const presetTop = poe2 ? (presets.msBoots.on ? [speedBootsBlock()] : []) : presetBlocks(next, presets, cfg.prices.lookup, cfg.dustList, {
    breakdown: cfg.presets.cheapUniques.on ? cfg.prices.breakdown : null,
    build: input ? { uniqueBases: input.uniqueBases, weaponClasses: input.weaponClasses } : null
  })
  insertBuildBlocks(next, presetTop)
  // Chancing bases from today's prices replace NeverSink's fixed tiers, in
  // both games; your own rules still go above them.
  const chance = cfg.prices.chance
  const divine = cfg.prices.divine
  let chancing: FilterBlock[] = []
  if (cfg.presets.chancing.on && chance && divine && divine > 0) {
    retireNeverSinkChancing(next)
    chancing = chancingBlocks(chancingShown(chance, cfg.presets.chancing.div * divine, cfg.presets.chancing), `${cfg.presets.chancing.div} div`)
    insertBuildBlocks(next, chancing)
  }
  insertBuildBlocks(next, ruleBlocks(cfg.rules, nameCheck(next), gameKinds(poe2)))
  // Price moves next: your own moves (edits) are applied after them and win.
  let movesFit = 0
  let outOfPlace: PriceMove[] = []
  if (cfg.moves.length) {
    outOfPlace = movesOutOfPlace(next, cfg.moves)
    movesFit = applyPriceMoves(next, cfg.moves)
  }
  // Cluster jewel price rules from poe.ninja, before your edits so they win.
  let clusterSig = ''
  if (!poe2 && cfg.clusterPrices?.length && applyClusterPrices(next, cfg.clusterPrices, cfg.presets.clusterPrices)) {
    clusterSig = JSON.stringify(next.blocks.filter(b => b.type === CLUSTER_PRICE_TYPE).map(b => [b.tier, b.disabled, b.conditions.find(c => c.key === 'EnchantmentPassiveNode')?.values ?? []]))
  }
  const isNetEdit = (e: FilterEdit) => e.type === SAFETY_RULE_TYPE
  const results = new Map(applyEdits(next, cfg.edits.filter(e => !isNetEdit(e))).map(r => [r.edit.id, r]))
  // The Gear page's table takes over NeverSink's tiered gear rules, with
  // their looks as you left them; the presets below then treat it as theirs.
  const gear = poe2 ? { blocks: 0, replaced: 0 } : applyGear(next, cfg.presets.gear, input?.rareBases ?? [])
  // Quiet mode, bigger labels, colour-blind colours: over NeverSink's rules
  // as you left them.
  const presetChanges = applyPresetChanges(next, presets)
  if (currency && !poe2) levellingOnly(next)
  // Before the net reads what the rules hide: as the game will read them.
  // PoE 2 has no transfigured gems: names stay as they are.
  const renameBase = cfg.renameBase ?? (poe2 ? () => undefined : gemBaseName)
  renameBases(next, renameBase)
  // The safety net goes on top, listing only what the rest still hides.
  // Restyles of the net apply after it exists.
  let netCount = 0
  let netStackCount = 0
  let netList = ''
  let netFresh: NetList | null = null
  // PoE 2's safety net (poe2/safety2.ts): every item PoE 2's data knows,
  // judged in an end-game waystone, shown when poe.ninja prices it at a tenth
  // of a divine or more and the rest of the filter hides it. No prices: no net.
  if (cfg.safetyNet.on && poe2 && cfg.prices.net2) {
    const bases = cfg.prices.net2(next)
    const netBlocks = safetyBlocks(bases)
    if (cfg.presets.colourBlind.on) netBlocks.forEach(colourBlindActions)
    const volume = cfg.presets.volume
    if (volume.on && volume.percent < 100) netBlocks.forEach(b => scaleVolume(b, volume.percent))
    insertBuildBlocks(next, netBlocks)
    netStackCount = Object.values(bases.stacks ?? {}).reduce((n, l) => n + l.length, 0)
    netCount = bases.plain.length + bases.unique.length + netStackCount
    netList = JSON.stringify(bases)
  }
  if (cfg.safetyNet.on && !poe2) {
    // woke: no prices (a new league, a fresh install) must not take the net
    // out of the file: the last list stays until there are prices again.
    const lookup = cfg.prices.safety
    const line = cfg.safetyNet.minChaos
    const types = cfg.prices.pricedTypes
    const known = lookup
      ? (types ? withLast(lookup, cfg.safetyNet.last, line, t => types.has(t)) : lookup)
      : lastLookup(cfg.safetyNet.last, line)
    const verdicts = auditBases(next, known, line)
    const bases = netFromAudit(verdicts, v => cfg.heldBack(v))
    const last = cfg.safetyNet.last
    if (lookup) {
      const stacks = stackNet(next, lookup, line, cfg.stackHeld)
      if (Object.keys(stacks).length) bases.stacks = stacks
    } else if (last?.stacks && !(last.line != null && line > last.line)) {
      // Only names this filter lists, as with the rest of the list, and not
      // what you held back since. A line raised since can't rely on them.
      const listed = new Set(next.blocks.flatMap(b => b.conditions.flatMap(c => c.key === 'BaseType' ? c.values : [])))
      const held = (base: string) => NET_GROUPS.some(g => !g.unique && cfg.stackHeld(g, base))
      const kept = Object.entries(last.stacks).map(([size, list]) => [size, list.filter(b => listed.has(b) && !held(b))] as const).filter(([, list]) => list.length)
      if (kept.length) bases.stacks = Object.fromEntries(kept)
    }
    const netBlocks = safetyBlocks(bases)
    if (cfg.presets.colourBlind.on) netBlocks.forEach(colourBlindActions)
    // The drop sound volume preset reaches the net's sound too.
    const volume = cfg.presets.volume
    if (volume.on && volume.percent < 100) netBlocks.forEach(b => scaleVolume(b, volume.percent))
    insertBuildBlocks(next, netBlocks)
    if (lookup) netFresh = { ...valuableFromAudit(verdicts), line, ...(bases.stacks ? { stacks: bases.stacks } : {}) }
    netStackCount = Object.values(bases.stacks ?? {}).reduce((n, l) => n + l.length, 0)
    netCount = bases.plain.length + bases.unique.length + netStackCount
    if (lookup || netCount) netList = JSON.stringify(bases)
  }
  // A net rule shows up only while the net lists something for it (none on a
  // new league's first day): a change to it waits for the rule, it isn't broken.
  for (const r of applyEdits(next, cfg.edits.filter(isNetEdit))) {
    const tier = 'tier' in r.edit ? r.edit.tier : undefined
    const waiting = !r.ok && cfg.safetyNet.on && typeof tier === 'string' && NET_TIER.test(tier) && !next.blocks.some(b => b.type === SAFETY_RULE_TYPE && b.tier === tier)
    results.set(r.edit.id, waiting ? { ...r, ok: true, blocks: 0, message: 'Waits until the safety net lists something for this rule.' } : r)
  }
  // The look strip last, over every rule the net included. Bigger labels
  // stays the floor for NeverSink's shown rules, as it was set.
  const bigger = cfg.presets.bigger
  applyLook(next, cfg.presets.look, b => bigger.on && b.visibility !== 'Hide' && !b.type?.startsWith('woke->') ? bigger.size : null)
  // Again over the net's and restyled rules: one transfigured gem name in a
  // BaseType list and the game refuses to load the whole filter.
  renameBases(next, renameBase)
  dropUnknownBases(next, cfg.own)
  // PoE 2 refuses a whole filter that names a base or class it doesn't know:
  // only the names in the game's own list (poe2/filter-names.ts).
  if (poe2) cfg.gameNames?.(next)
  // And no condition PoE 2 can't parse (PoE 1's socket colours, links...).
  if (poe2) keepPoe2Conditions(next)
  return { doc: next, results, buildCount, netCount, netStackCount, netList, netFresh, movesFit, outOfPlace, presetChanges, presetSig: JSON.stringify(presetTop.map(b => b.conditions)), gearBlocks: gear.blocks, gearReplaced: gear.replaced, clusterSig, lootSig: cfg.lootSig ? lootSigOf(currency?.blocks ?? [], chancing) : '', weightRules: weights?.blocks.length ?? 0, weightChars: weights?.chars ?? 0, weightBases, currencyRules: currency?.blocks.length ?? 0, currencyChars: currency?.chars ?? 0, currencyItems: currency?.items.filter(i => !isPlaceholderName(i.name)) ?? [], stepHold, priceReview, priceMoved, priceSoon }
}

// Each special row's step from its points on the Gear line at this level.
export function specialCaseEdits (w: WeightSettings, items: Record<string, ItemEdit>, level: number): Record<string, ItemEdit> {
  const out: Record<string, ItemEdit> = {}
  const at = withLine(w, level)
  const line = at.need
  const loud = loudAt(line, at.loud)
  for (const r of SPECIAL_ROWS) {
    const e = items[r.name]
    if (w.caseOff?.includes(r.name)) { out[r.name] = { ...e, gone: true }; continue }
    const pts = casePts(r, w.cases, e?.step)
    let step = GEAR_TO_LOOT[stepOf(Math.pow(2, pts / 10), line, loud)]
    if (w.caseAlways?.includes(r.name)) step = Math.max(1, step) as typeof step
    out[r.name] = step ? { ...e, step } : { ...e, gone: true }
  }
  return out
}
