<template>
  <div v-if="result || sections.length || keystones || showTier" v-show="tierShown || result || sections.length || keystones" ref="root" :class="$style.wrapper" class="w-pc-side" data-goto-spot="related">
    <RelatedError v-if="result && 'error' in result" :error="result.error" @retry="retry" />
    <!-- woke: a unique's drop rarity and loot filter tier (UniqueTierLine.vue). -->
    <UniqueTierLine v-if="showTier" :item="item!" @shown="tierShown = $event" />
    <!-- woke: a Timeless jewel's keystones, one per conqueror. A click ticks that
         conqueror's line alone with no number and searches once (CheckedItem.vue). -->
    <template v-if="keystones">
      <div :class="$style.hd"><span>Keystones</span><span :class="$style.count">any number</span></div>
      <div :class="$style.list">
        <button v-for="k in keystones" :key="k.id" type="button" v-item-tip="k.tip" data-keystone-row
          :class="[$style.row, $style.click, { [$style.me]: k.own }]" @click="pickKeystone(k.id)">
          <span :class="$style.ks" />
          <span :class="$style.kname">{{ k.name }}<span :class="$style.kby">{{ k.by }}</span></span>
          <span />
        </button>
      </div>
      <div :class="$style.ft">Click: search that keystone, any number</div>
    </template>
    <!-- woke: the item's family, its drop group, what it drops: one row and one
         click for every section. A click price checks the row's item the way the
         item menu's Price button does; nothing searches before that. -->
    <!-- woke: each group folds to one line with its count and what matters (the
         priciest row, or the set's total); as many open as fit on screen, the rest
         folded (Guy's pick S1, 2026-11-25). A click opens or folds one. -->
    <template v-for="sec in sections" :key="sec.key">
      <button type="button" :class="[$style.hd, $style.fold]" :aria-expanded="isOpen(sec)" data-related-head @click="toggle(sec)">
        <span :class="$style.chev">▶</span>
        <span :class="$style.title">{{ sec.title }}</span>
        <span v-if="countOf(sec)" :class="$style.count">{{ countOf(sec) }}</span>
        <span v-if="summary(sec)" :class="$style.top">{{ summary(sec)!.text }}<img v-if="summary(sec)!.coin" :class="$style.coin" :src="summary(sec)!.coin" alt=""></span>
      </button>
      <template v-if="isOpen(sec)">
      <!-- woke: a unique's Foulborn kinds: the mod each adds and the one it
           gives up, priced, against a plain copy. Hover: the Foulborn copy's
           tooltip. Click: the trade site's search for that kind. Folded to the
           first few kinds, one line per mod, until "N more" (WOKEPOET-933). -->
      <template v-if="sec.foul">
      <div :class="[$style.list, { [$style.short]: !expanded.has(sec.key) }]" data-goto-spot="foulborn">
        <button v-for="(k, i) in shownFoul(sec)" :key="i" type="button" v-item-tip="foulTip(k)" data-foul-kind :data-own="k.own ? 'true' : undefined"
          :class="[$style.row, $style.foulRow, $style.click, { [$style.me]: k.own }]" @click="openFoul(k)">
          <span :class="$style.foulLines">
            <span v-for="(l, j) in k.adds" :key="'a' + j" :class="$style.foul">{{ l }}</span>
            <span v-for="(l, j) in k.replaces" :key="'r' + j" :class="$style.gone">{{ l }}</span>
          </span>
          <span :class="$style.price">
            <template v-if="k.chaos != null">
              <span :class="$style.foulPrice">
                <span>{{ priceText(autoPrice(k.chaos)) }}<img :class="$style.coin" :src="coin(autoPrice(k.chaos))" alt=""></span>
                <span v-if="k.ratio != null" :class="$style.ratio" title="Against a plain copy's price">×{{ ratioText(k.ratio) }}</span>
              </span>
            </template>
            <span v-else :class="$style.none" title="poe.ninja has no price for this kind">?</span>
          </span>
        </button>
      </div>
      <button v-if="shownFoul(sec).length < sec.foul.length" type="button" :class="$style.more" data-foul-more
        @click="expanded = new Set([...expanded, sec.key])">{{ sec.foul.length - shownFoul(sec).length }} more</button>
      </template>
      <!-- woke: the unique's versions, priced: the lines each one has alone.
           Click: a price check of that version. -->
      <div v-else-if="sec.versions" :class="$style.list">
        <component :is="v.own ? 'div' : 'button'" v-for="v in sec.versions" :key="v.variant" :type="v.own ? undefined : 'button'" v-item-tip="versionTip(v)" data-unique-version
          :class="[$style.row, $style.foulRow, { [$style.me]: v.own, [$style.click]: !v.own }]" @click="openVersion(v)">
          <span :class="$style.foulLines">
            <span :class="$style.verName">{{ v.label }}<span v-if="v.own" :class="$style.kby">this one</span></span>
            <span v-for="(l, j) in v.lines" :key="j" :class="$style.verLine">{{ l }}</span>
          </span>
          <span :class="$style.price">{{ priceText(autoPrice(v.chaos)) }}<img :class="$style.coin" :src="coin(autoPrice(v.chaos))" alt=""></span>
        </component>
      </div>
      <!-- woke: the Vestigial mod the unique leaves on another unique of its slot. -->
      <div v-else-if="sec.vest" :class="$style.list">
        <div v-for="(mod, i) in sec.vest" :key="i" :class="$style.vestRow" data-vestigial-mod>
          <span v-if="sec.vest.length > 1" :class="$style.kindName">{{ i === 0 ? 'One of' : 'or' }}</span>
          <span v-for="(l, j) in mod" :key="j" :class="$style.vest">{{ l }}</span>
        </div>
      </div>
      <div v-else :class="[$style.list, { [$style.tight]: sec.family }]">
        <template v-for="row in shownRows(sec)" :key="row.key">
          <div v-if="row.lead" :class="$style.lead">{{ row.lead }}</div>
          <WItemRow :item="tipOf(row)" :art="false" :info="row.info" :action="canOpen(row) ? 'pick' : null"
            :class="[$style.row, { [$style.me]: row.highlight, [$style.click]: canOpen(row) }]"
            @pick="open(row)">
            <PriceArt v-if="poe2" :img-class="$style.art" :src="row.icon" :name="row.info.refName" alt="" />
            <img v-else :class="$style.art" :src="row.icon" :alt="''">
            <span :class="$style.name"><span v-if="row.qty && row.qty > 1" :class="$style.qty">{{ row.qty }} ×</span>{{ row.name }}<span v-if="row.gives" :class="$style.gives">→ {{ row.gives }}</span><span v-if="row.tag" :class="row.ownTag ? $style.kby : $style.tag" :title="row.tagTip">{{ row.tag }}</span><span v-if="row.sub?.tip" v-item-tip="row.sub.tip" :class="$style.ksub">{{ row.sub.text }}</span><span v-else-if="row.sub" :class="$style.ksub">{{ row.sub.text }}</span></span>
            <span :class="$style.price">
              <template v-if="row.price">{{ priceText(row.price) }}<img :class="$style.coin" :src="coin(row.price)" :alt="row.price.currency"></template>
              <span v-else :class="$style.none" title="poe.ninja has no price for this">?</span>
            </span>
          </WItemRow>
        </template>
        <button v-if="shownRows(sec).length < sec.rows.length" type="button" :class="$style.more" data-related-more @click="expanded = new Set([...expanded, sec.key])">{{ sec.rows.length - shownRows(sec).length }} more</button>
      </div>
      <!-- woke: what the recipe's parts (or a full set) cost, against what it makes. -->
      <div v-if="sec.sum" :class="$style.sum">
        <span>{{ sec.sum.label }} <b>{{ sec.sum.value }}</b><span v-if="sec.sum.missing" :class="$style.none"> + {{ sec.sum.missing }} unpriced</span></span>
        <span v-if="sec.sum.makes">Makes <b>{{ sec.sum.makes }}</b></span>
        <span v-if="sec.sum.gain">Gain <b>{{ sec.sum.gain }}</b></span>
      </div>
      <div v-if="sec.note" :class="$style.note">{{ sec.note }}</div>
      </template>
    </template>
  </div>
</template>

<script lang="ts">
import { computed, defineComponent, inject, nextTick, PropType, shallowRef, watch } from 'vue'
import { lazyPart } from '@/web/price-check/lazy-part'
import { priceCoin } from '@/web/woke/ui/coins'
import { BaseType, DropEntry, ITEM_BY_REF, ITEM_DROP, ITEMS_ITERATOR, isPoe2Data } from '@/assets/data'
import { usePoeninja, CurrencyValue, displayRounding, chaosOfValue, unitText } from '@/web/background/Prices'
import { getDetailsId } from '../trends/getDetailsId'
import WItemRow from '@/web/woke/ui/WItemRow.vue'
import RelatedError from './RelatedError.vue'
// The row's art; PoE 2 marks a Greater/Perfect orb's tier on it.
import PriceArt from '@/web/woke/price-insight/PriceArt.vue'
import type { ItemTipRef } from '@/web/woke/ui/tooltip/item-tip'
import { ParsedItem, ItemCategory, ItemRarity } from '@/parser'
import { priceCheckRequest } from '@/web/woke/ui/tooltip/item-price-check'
import { sideRow, type SideRow } from './side-row'
import { uniqueChaos } from './unique-chaos'
import { familiesOf, familyRows, type Family } from '@/web/woke/related-family/family'
import { isRelatedGroup, cardsFor, rewardOf, isFragmentSet, realDrops, recipeBook, recipesOf, recipeSum, recipeTitle, resolveParts } from '@/web/woke/related-family/recipe'
import { loadTipDrops, loadTipDropTiers, loadTipItems, loadTipUniques, loadTipVestigial, loadUniqueMods, vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import { uniqueItemText } from '@/web/woke/ui/tooltip/item-menu-logic'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { usePrice } from '@/web/woke/shared/price'
import { dropOf, type TipPack } from '@/web/woke/ui/tooltip/tip-content'
import { uniquesOnOneBase } from '@/web/woke/shared/uniques-on-base'
import { baseUniquesCap, checksBase, foldRows, sortByPrice } from '@/web/woke/price-insight/base-uniques'
import type { VaultTable, Vault } from '@/web/woke/vaults/vaults'
import { bossOf } from '@/web/woke/related-family/boss-drops'
import type { Conqueror } from '@/web/woke/related-family/conquest'
import { conquestPick } from '@/web/woke/related-family/conquest-pick'
import type { ChanceInfo, FoulKindRow, UniqueInfo, VersionRow } from '@/web/woke/related-family/unique-info'
import { useLeagues } from '@/web/background/Leagues'
import { AppConfig, poeWebApi } from '@/web/Config'
import { isModuleOn } from '@/web/woke/modules'
import { Host } from '@/web/background/IPC'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import { storedPref } from '@/web/woke/ui/stored-pref'

// Asked for on each call, never as this file loads: the settings file loads every
// window, so this one can come in before the prices are ready to be used.
type Prices = ReturnType<typeof usePoeninja>
const findPriceByQuery: Prices['findPriceByQuery'] = (...args) => usePoeninja().findPriceByQuery(...args)
const findPricesByName: Prices['findPricesByName'] = (...args) => usePoeninja().findPricesByName(...args)
const autoCurrency: Prices['autoCurrency'] = (...args) => usePoeninja().autoCurrency(...args)
const rewardOfPrice: ReturnType<typeof usePrice>['rewardOf'] = (...args) => usePrice().rewardOf(...args)

function findItemByQueryId (queryId: string): BaseType | undefined {
  const [ns, encodedName] = queryId.split('::')
  const [name, variant] = encodedName.split(' // ')
  let found = ITEM_BY_REF(ns as unknown as BaseType['namespace'], name)
  if (found && ns === 'UNIQUE') {
    const filtered = found.filter(unique => unique.unique!.base === variant)
    if (filtered.length) found = filtered
  }
  // return any first item
  if (found && found.length) return found[0]
}

function findPriceByQueryId (queryId: string) {
  const [ns, encodedName] = queryId.split('::')
  const [name, variant] = encodedName.split(' // ')
  const priceEntry = findPriceByQuery({ ns, name, variant })
  if (priceEntry) {
    return autoCurrency(priceEntry.chaos)
  }
}

// woke: the rest of a bulk item's family (fossils, catalysts, essences of its
// tier...), priciest first, from the item data and poe.ninja rows already loaded.
// Members come from a scan of the item data, so each family is read once.
// An item can be in more than one (Tainted Exalted Orb: tainted currency and exalts).
const familyCache = new Map<string, Family[]>()
function cachedFamilies (info: BaseType): Family[] {
  const key = `${info.namespace}::${info.refName}`
  if (!familyCache.has(key)) {
    familyCache.set(key, familiesOf(info, needle => ITEMS_ITERATOR(needle), ref => ITEM_BY_REF('ITEM', ref)?.[0]))
  }
  return familyCache.get(key)!
}

function familySection (fam: Family, own: string) {
  const rows = familyRows(fam, own, ref => findPriceByQuery({ ns: 'ITEM', name: ref, variant: undefined })?.chaos ?? null)
  return {
    label: fam.label,
    related: rows.map(row => sideRow(row.info, row.chaos != null ? autoCurrency(row.chaos) : undefined, row.own, row.info.refName))
  }
}

function getFamily (item: ParsedItem) {
  const fam = cachedFamilies(item.info)[0]
  return fam ? familySection(fam, item.info.refName) : null
}

// The item's other families, after its own.
function otherFamilies (item: ParsedItem) {
  return cachedFamilies(item.info).slice(1).map(fam => familySection(fam, item.info.refName))
}

// woke: the vendor recipes the item makes or is a part of (Lost Unity for one of
// its rings): every part, then what it makes, each with its poe.ninja price.
const findRecipeItem = (name: string) => ITEM_BY_REF('UNIQUE', name)?.[0] ?? ITEM_BY_REF('ITEM', name)?.[0]
// A unique's row is named by its base (as a checked unique's is), else its
// cheapest variant that isn't linked (a 6L price isn't the part's), else the
// row with no variant.
function chaosOf (info: BaseType): number | null {
  const ns = info.namespace
  if (ns === 'UNIQUE') {
    // A unique on several bases (Precursor's Emblem) takes its cheapest, not the first base's.
    // PoE 2: its own base, never a Runemastered copy's row (unique-chaos.ts).
    const chaos = uniqueChaos({
      base: info.unique?.base,
      oneBase: (ITEM_BY_REF('UNIQUE', info.refName)?.length ?? 1) <= 1,
      poe2: isPoe2Data(),
      byBase: base => findPriceByQuery({ ns, name: info.refName, variant: base }),
      rows: findPricesByName(ns, info.refName)
    })
    if (chaos != null) return chaos
  }
  return findPriceByQuery({ ns, name: info.refName, variant: undefined })?.chaos ?? null
}
const book = () => recipeBook(findRecipeItem, ITEM_DROP)

// The sum line under a section: "Parts 130 c + 1 unpriced", "Makes 5 div".
interface SumLine { label: string, value: string, missing: number, makes?: string | null, gain?: string }
function sumLine (label: string, chaos: number, missing: number, count: number, makes?: number | null): SumLine {
  const none = missing === count
  return {
    label,
    value: none ? '?' : currencyText(autoCurrency(chaos)),
    missing: none ? 0 : missing,
    makes: makes != null ? currencyText(autoCurrency(makes)) : null
  }
}

function getRecipes (item: ParsedItem) {
  const own = item.info.refName
  return recipesOf(own, book()).map(r => {
    const parts = resolveParts(r, own, chaosOf)
    const sum = recipeSum(parts, r.makes, chaosOf)
    const rows = parts.map(p => {
      const each = chaosOf(p.info)
      return { ...sideRow(p.info, each != null ? autoCurrency(each * p.qty) : undefined, p.info.refName === own, `part:${p.info.refName}`), qty: p.qty, lead: p.label }
    })
    const title = recipeTitle(r)
    return {
      key: `recipe:${title}`,
      title,
      rows: [...rows, { ...sideRow(r.makes, sum.makes != null ? autoCurrency(sum.makes) : undefined, r.makes.refName === own, `makes:${r.makes.refName}`), lead: 'Makes' }],
      sum: sumLine('Parts', sum.parts, sum.missing, parts.length, sum.makes),
      note: r.note
    }
  })
}

// woke: the divination cards that give the item, each priced as a full stack.
function getCards (item: ParsedItem, tips: Record<string, { d?: string, n?: number }>) {
  const rows: SideRow[] = []
  for (const c of cardsFor(item.info, tips)) {
    const info = ITEM_BY_REF('DIVINATION_CARD', c.card)?.[0]
    if (!info) continue
    const each = findPriceByQuery({ ns: 'DIVINATION_CARD', name: c.card, variant: undefined })?.chaos
    rows.push({ ...sideRow(info, each != null ? autoCurrency(each * c.stack) : undefined, false, `card:${c.card}`), qty: c.stack, gives: c.gives > 1 ? c.gives : undefined, tag: c.corrupted ? 'corrupted' : undefined })
  }
  return rows.length ? [{ key: 'cards', title: 'Related cards', rows }] : []
}

// woke: what a checked card's full stack gives, when that's one named unique
// or currency: the stack's price against the reward's, and the gain.
function getReward (item: ParsedItem, tips: Record<string, { d?: string, n?: number }>) {
  const tip = tips[item.info.refName]
  const r = tip?.d && tip.n ? rewardOf(tip.d) : null
  const info = r ? ITEM_BY_REF(r.namespace, r.name)?.[0] : undefined
  if (!r || !info || !tip?.n) return []
  const card = findPriceByQuery({ ns: 'DIVINATION_CARD', name: item.info.refName, variant: undefined })?.chaos
  // A unique at a random roll, or corrupted, is an estimate (reward-price.ts):
  // "~" on the gain, and the reason on the row's tag.
  const worth = rewardOfPrice(info.refName, r.namespace, r.corrupted)
  const stack = card != null ? card * tip.n : null
  const makes = worth ? worth.chaos * r.gives : null
  const rows: SideRow[] = [
    { ...sideRow(item.info, stack != null ? autoCurrency(stack) : undefined, true, `stack:${item.info.refName}`), qty: tip.n },
    { ...sideRow(info, makes != null ? autoCurrency(makes) : undefined, false, `reward:${r.name}`), qty: r.gives, lead: 'Gives', tag: r.corrupted ? (worth ? 'corrupted, estimate' : 'corrupted') : worth?.approx ? 'estimate' : undefined, ownTag: !r.corrupted && !!worth?.approx, tagTip: worth?.approx }
  ]
  const sum = sumLine('Stack', stack ?? 0, stack == null ? 1 : 0, 1, makes)
  if (stack != null && makes != null) sum.gain = (worth?.approx ? '~' : '') + signed(makes - stack)
  return [{ key: 'reward', title: 'Full stack', rows, sum }]
}
const signed = (chaos: number) => `${chaos < 0 ? '−' : '+'}${currencyText(autoCurrency(Math.abs(chaos)))}`

// A base gem's transfigured kinds, read from the item data once per base.
const gemKindsCache = new Map<string, BaseType[]>()
function gemKindsOf (base: string): BaseType[] {
  let kinds = gemKindsCache.get(base)
  if (!kinds) {
    kinds = [...ITEMS_ITERATOR(`"normalVariant":"${base}"`)].filter(g => g.gem?.transfigured && g.gem.normalVariant === base)
    if (kinds.length) gemKindsCache.set(base, kinds)
  }
  return kinds
}

// woke: a gem with transfigured kinds lists them all, base first, each priced
// at the checked gem's level and quality: the Divine Font in the Labyrinth
// turns one into another, keeping both.
function getGemKinds (item: ParsedItem, variant: string | undefined) {
  const gem = item.info.gem
  // The Font takes no corrupted gem, and a Vaal gem has no transfigured kind.
  if (item.info.namespace !== 'GEM' || gem?.vaal || item.isCorrupted) return []
  const base = gem?.transfigured ? gem.normalVariant : item.info.refName
  if (!base) return []
  const baseInfo = ITEM_BY_REF('GEM', base)?.[0]
  const kinds = gemKindsOf(base)
  if (!baseInfo || !kinds.length) return []
  const priced = (info: BaseType) => {
    const chaos = variant != null ? findPriceByQuery({ ns: 'GEM', name: info.refName, variant })?.chaos : undefined
    return sideRow(info, chaos != null ? autoCurrency(chaos) : undefined, info.refName === item.info.refName, `gem:${info.refName}`)
  }
  const priciest = (a: SideRow, b: SideRow) => chaosOfPrice(b.price) - chaosOfPrice(a.price)
  return [{
    key: 'gem-kinds',
    title: `${base}, transfigured`,
    rows: [priced(baseInfo), ...kinds.map(priced).sort(priciest)],
    note: `${variant ? `Priced as ${gemStateText(variant)}. ` : ''}The Divine Font in the Labyrinth turns one into another.`
  }]
}

// woke: a gear base lists the uniques it can become (Guy, 12 Dec, pick B:
// normal, magic and rare, both games), priciest first, each priced on this
// base. A normal one that isn't corrupted or mirrored is what an Orb of
// Chance works on: with the drop data (PoE 1) it lists only those that drop
// at random on that base (a boss-only or league unique never comes from one),
// and says so. A Heist replica never drops as the base.
function getChanceTargets (item: ParsedItem, drops: TipPack['drops'] | null, dropTiers: Record<string, number> | null) {
  const normal = item.rarity === ItemRarity.Normal
  if (!normal && !checksBase(item)) return []
  // PoE 2 has no drop data to tell boss-only uniques apart, so no Chance note there.
  const chance = normal && !item.isCorrupted && !item.isMirrored && !isPoe2Data()
  const base = item.info.refName
  const rows: SideRow[] = []
  // One base's uniques, not the whole index (the price check's memory budget).
  for (const name of uniquesOnOneBase(base)) {
    // Not every replica is flagged in the drop data (Replica Dragonfang's Flight).
    if (name.startsWith('Replica ')) continue
    const d = drops ? dropOf(drops, name) : undefined
    if (chance && (d?.d || d?.r)) continue
    const all = ITEM_BY_REF('UNIQUE', name) ?? []
    const info = all.find(u => u.unique?.base === base) ?? all[0]
    if (!info) continue
    const chaos = findPriceByQuery({ ns: 'UNIQUE', name, variant: base })?.chaos ?? chaosOf(info)
    const row = sideRow(info, chaos != null ? autoCurrency(chaos) : undefined, false, `chance:${name}`)
    // How rare a drop each is (Guy, 2026-11-27): the odds aren't known, only which are rarer.
    const tier = dropTiers?.[name]
    rows.push(tier != null ? { ...row, tag: `T${tier}`, ownTag: true } : row)
  }
  if (!rows.length) return []
  const sorted = sortByPrice(rows, r => r.price ? chaosOfPrice(r.price) : undefined)
  // A magic or rare jewel: the priciest few, the rest behind "N more".
  const cap = baseUniquesCap(item)
  const tiered = rows.some(r => r.tag)
  const tierNote = tiered ? 'T0 is the rarest drop, T5 the most common.' : ''
  const note = chance ? `An Orb of Chance can make one of these.${tierNote ? ` ${tierNote}` : ''}` : tierNote
  return [{ key: 'chance', title: `Uniques on ${item.info.name}`, rows: sorted, ...(cap ? { cap } : {}), ...(note ? { note } : {}) }]
}

// woke: a Templar Vault reward: the vault that gives it and its other
// rewards that are one item, each priced as the vault table prices it
// (gems at level 1). A vault with no other such reward (Machinist's: only
// Stacked Decks) adds nothing, so it isn't listed. A Nightmare Map gets
// none while Boss runs is on: its map check's Worth running shows the vaults
// (Guy, 2026-11-28: Arkhon's rewards beside it were a duplicate).
function getVaults (item: ParsedItem, vaults: Vault[]) {
  const own = item.info.refName
  if (own === 'Nightmare Map' && isModuleOn(AppConfig(), 'boss-runs')) return []
  return vaults.flatMap(v => {
    const rows: SideRow[] = []
    const seen = new Set<string>()
    for (const r of v.rewards) {
      for (const it of r.items ?? []) {
        if (seen.has(it.name)) continue
        seen.add(it.name)
        const info = ITEM_BY_REF('ITEM', it.name)?.[0] ?? ITEM_BY_REF('GEM', it.name)?.[0]
        if (!info) continue
        const chaos = findPriceByQuery({ ns: info.namespace, name: it.name, variant: it.variant })?.chaos
        rows.push(sideRow(info, chaos != null ? autoCurrency(chaos) : undefined, it.name === own, `vault:${it.name}`))
      }
    }
    if (!rows.some(r => !r.highlight)) return []
    rows.sort((a, b) => chaosOfPrice(b.price) - chaosOfPrice(a.price))
    // The rewards that aren't one item, named ("Threads"), not counted:
    // no count ("#x"), and "Valuable" isn't a name mid-sentence.
    const others = v.rewards.filter(r => !r.items?.length).map(r => r.text.replace(/^[\d#-]+x\s+/, '').replace(/^Valuable /, 'valuable '))
    const gems = rows.some(r => r.info.namespace === 'GEM')
    return [{
      key: `vault:${v.id}`,
      title: `Drops from ${v.name}`,
      rows,
      note: `The vault offers four rewards and you take one.${others.length ? ` It can also give ${others.join('; ')}.` : ''}${gems ? ' Gems are priced at level 1.' : ''}`
    }]
  })
}

// poe.ninja's gem variant in words: "20/20c" is "level 20, 20% quality, corrupted".
function gemStateText (variant: string) {
  const m = /^(\d+)(?:\/(\d+))?(c?)$/.exec(variant)
  if (!m) return variant
  return [`level ${m[1]}`, m[2] ? `${m[2]}% quality` : '', m[3] ? 'corrupted' : ''].filter(Boolean).join(', ')
}

// woke: a fragment set's total, under its list: "Full set 3.2 div".
function setSum (group: DropEntry): SumLine | undefined {
  if (!isFragmentSet(group)) return undefined
  let total = 0
  let missing = 0
  for (const id of group.query) {
    const info = findItemByQueryId(id)
    const each = info ? chaosOf(info) : null
    if (each == null) missing++
    else total += each
  }
  return sumLine('Full set', total, missing, group.query.length)
}

// woke: where the item drops: each drop group that lists it, with what opens it
// (Nimis: the Devouring Fragment), then what else that boss drops, priciest
// first (Dawnbreaker: Forbidden Flame, Dawnstrider...). Recipe groups are
// recipes, not drops. A group of only cards (The Doctor, The Nurse, The
// Patient) goes when the cards that give the item are listed already.
// A drop group named by its league mechanic when one opener says it (Guy,
// 2026-11-25: "should just say 'sanctum'... reads less weird" than "Drops from").
const DROP_CONTENT: Record<string, string> = {
  'ITEM::Forbidden Tome': 'Sanctum',
  'ITEM::Expedition Logbook': 'Expedition'
}
function sourceTitle (query: string[]): string {
  for (const id of query) if (DROP_CONTENT[id]) return DROP_CONTENT[id]
  return 'Drops from'
}
function getSources (item: ParsedItem, queryId: string, cardsShown: boolean, shown: Set<string>) {
  const priciest = (a: SideRow, b: SideRow) => chaosOfPrice(b.price) - chaosOfPrice(a.price)
  return ITEM_DROP
    .filter(g => !book().used.has(g) && realDrops(g).includes(queryId))
    .filter(g => !cardsShown || !g.query.every(id => id.startsWith('DIVINATION_CARD::')))
    .map((g, i) => {
      const rows: SideRow[] = []
      for (const id of g.query) {
        const info = findItemByQueryId(id)
        if (info) rows.push(sideRow(info, findPriceByQueryId(id), false, `from:${id}`))
      }
      const also: SideRow[] = []
      for (const id of realDrops(g)) {
        if (id === queryId) continue
        const info = findItemByQueryId(id)
        if (info && info.name !== item.info.name && !shown.has(info.name)) also.push(sideRow(info, findPriceByQueryId(id), false, `also:${id}`))
      }
      also.sort(priciest)
      if (also.length) also[0] = { ...also[0], lead: 'Also drops' }
      return { key: `from:${i}`, title: sourceTitle(g.query), rows, also, sum: setSum(g) }
    })
    .filter(sec => sec.rows.length && !sec.rows.some(r => r.name === item.info.name))
    .map(({ also, ...sec }) => ({ ...sec, rows: [...sec.rows, ...also] }))
}

// woke: a unique only one boss drops, when the drop groups don't list it
// (Delve, Abyss, Harvest, Expedition bosses...): the boss and its other
// uniques, priciest first. From boss-drops.ts, checked on poedb.
function getBossDrops (item: ParsedItem) {
  if (item.info.namespace !== 'UNIQUE') return []
  const own = item.info.refName
  const entry = bossOf(own)
  if (!entry) return []
  const rows: SideRow[] = []
  for (const name of entry.uniques) {
    const info = name === own ? item.info : ITEM_BY_REF('UNIQUE', name)?.[0]
    if (!info) continue
    const chaos = chaosOf(info)
    rows.push(sideRow(info, chaos != null ? autoCurrency(chaos) : undefined, name === own, `boss:${name}`))
  }
  rows.sort((a, b) => chaosOfPrice(b.price) - chaosOfPrice(a.price))
  return [{ key: 'boss', title: `Drops from ${entry.boss}`, rows }]
}

// A row's price in chaos, for sorting: unpriced last.
function chaosOfPrice (price?: CurrencyValue) {
  return !price ? -1 : chaosOfValue(price, usePoeninja().xchgRate.value)
}

// woke: a keystone's tooltip, framed as the passive tree frames keystones.
function keystoneTip (c: Conqueror, jewel?: string): ItemTipRef | null {
  if (!c.keystone) return null
  return {
    name: c.keystone.name,
    noMenu: true,
    content: { kind: 'passive', name: c.keystone.name, stats: c.keystone.stats, frame: 'unique', note: jewel ? `${jewel} (${c.name}) turns keystones in its area into this.` : `${c.name} turns keystones in the ring into this, whatever the number.` }
  }
}

// woke: the Abyss conquest jewels have one lord each: wherever one is listed
// (the Reclaimed Malevolence recipe lists all five), its keystone goes under it.
// The keystone data loads with the first Timeless or Eye jewel checked, not
// at startup (the startup JS budget).
type ConquestData = typeof import('@/web/woke/related-family/conquest')
const conquest = shallowRef<ConquestData | null>(null)
let conquestJob: Promise<void> | null = null
function needsConquest (item: ParsedItem) {
  const base = item.info.unique?.base
  // woke: PoE 1's conquerors; PoE 2's Timeless jewels aren't these.
  if (base == null || conquest.value || conquestJob || isPoe2Data()) return
  if (base !== 'Timeless Jewel' && !base.endsWith(' Eye Jewel')) return
  conquestJob = import('@/web/woke/related-family/conquest')
    .then(m => { conquest.value = m })
    .catch(() => { conquestJob = null })
}
function withKeystone (row: SideRow, data: ConquestData): SideRow {
  const a = data.ABYSS.find(x => x.jewel === row.info.refName)
  return a ? { ...row, sub: { text: a.keystone?.name ?? a.name, tip: keystoneTip(a, a.jewel) } } : row
}

// woke: a Legion Timeless jewel drops in the Domain of Timeless Conflict: the
// five emblems that open it, its own faction's marked.
function getEmblems (item: ParsedItem, data: ConquestData | null) {
  if (!data?.EMBLEMS.some(e => e.jewel === item.info.refName)) return []
  const rows: SideRow[] = []
  for (const e of data.EMBLEMS) {
    const info = ITEM_BY_REF('ITEM', e.emblem)?.[0]
    if (!info) continue
    const chaos = chaosOf(info)
    const row = sideRow(info, chaos != null ? autoCurrency(chaos) : undefined, false, `emblem:${e.emblem}`)
    rows.push(e.jewel === item.info.refName ? { ...row, tag: 'its own', ownTag: true } : row)
  }
  return [{ key: 'emblems', title: 'Drops in Timeless Conflict', rows }]
}

// woke: a checked unique's Foulborn kinds, Vestigial mod and, for an item
// with a Vestigial implicit, the uniques it comes from (unique-info.ts). The
// code and the tooltip's unique and Vestigial files load with the first
// unique checked, not at startup.
type UniqueInfoData = typeof import('@/web/woke/related-family/unique-info')
interface UniquePack { mod: UniqueInfoData, uniques: TipPack['uniques'] | null, vestigial: TipPack['vestigial'] | null, drops: TipPack['drops'] | null }
const uniquePack = shallowRef<UniquePack | null>(null)
let uniqueJob: Promise<void> | null = null
function needsUniqueInfo (item: ParsedItem) {
  // woke: PoE 1's unique data (Foulborn, Vestigial, chance); none for PoE 2.
  if (item.rarity !== ItemRarity.Unique || uniquePack.value || uniqueJob || isPoe2Data()) return
  uniqueJob = Promise.all([import('@/web/woke/related-family/unique-info'), loadTipUniques(), loadTipVestigial(), loadTipDrops().catch(() => null)])
    .then(([mod, uniques, vestigial, drops]) => {
      // Without the unique file there's nothing to show: the next check tries again.
      if (!uniques) { uniqueJob = null; return }
      uniquePack.value = { mod, uniques, vestigial, drops }
    })
    .catch(() => { uniqueJob = null })
}

function getUniqueInfo (item: ParsedItem, data: UniquePack): UniqueInfo | null {
  if (item.rarity !== ItemRarity.Unique || item.info.namespace !== 'UNIQUE') return null
  const name = item.info.refName
  // poe.ninja names each Foulborn row by its kind; a row with no kind is the only one.
  let foulPrices = findPricesByName('UNIQUE', `Foulborn ${name}`).map(r => ({ variant: r.variant || undefined, chaos: r.chaos }))
  if (!foulPrices.length) {
    const one = findPriceByQuery({ ns: 'UNIQUE', name: `Foulborn ${name}`, variant: undefined })
    if (one) foulPrices = [{ variant: undefined, chaos: one.chaos }]
  }
  return data.mod.uniqueInfo({
    name,
    foulborn: !!item.isFoulborn,
    // The tooltip data is English: a copy in another language matches none of it.
    rawText: AppConfig().language === 'en' ? item.rawText : '',
    uniques: data.uniques,
    vestigial: data.vestigial,
    foulPrices,
    plain: chaosOf(item.info),
    sameSlot: other => {
      const base = ITEM_BY_REF('UNIQUE', other)?.[0]?.unique?.base
      const cat = base != null ? ITEM_BY_REF('ITEM', base)?.[0]?.craftable?.category : undefined
      return cat == null || item.category == null || cat === item.category
    }
  })
}

// The unique's versions, priced by poe.ninja (Guy's pick 4): two or more.
function getVersions (item: ParsedItem, data: UniquePack): VersionRow[] {
  if (item.rarity !== ItemRarity.Unique || item.info.namespace !== 'UNIQUE') return []
  const name = item.info.refName
  const bases = ITEM_BY_REF('UNIQUE', name) ?? []
  // poe.ninja names a relic's or tincture's base by its kind (getDetailsId.ts).
  const oneBase = bases.length > 1 ? undefined
    : item.category === ItemCategory.SanctumRelic ? 'Relic'
      : item.category === ItemCategory.Tincture ? 'Tincture'
        : item.info.unique?.base
  return data.mod.uniqueVersions(name, findPricesByName('UNIQUE', name).map(r => ({ variant: r.variant, chaos: r.chaos })), getDetailsId(item)?.variant, data.uniques, oneBase)
}

// Whether an Orb of Chance can make it, on its base (Guy's pick 3).
function getChance (item: ParsedItem, data: UniquePack): ChanceInfo | null {
  if (item.rarity !== ItemRarity.Unique || item.info.namespace !== 'UNIQUE') return null
  // Without the drop file a boss-only unique would read as a random drop.
  if (!data.drops) return null
  return data.mod.chanceInfo(item.info.refName, item.info.unique?.base, dropOf(data.drops, item.info.refName))
}

// The open or folded state the player last gave a unique's own groups, kept
// across price checks (Guy, 2026-11-26).
const UNIQUE_FOLD_KEYS = new Set(['versions', 'foulborn', 'vestigial', 'vestigial-from', 'chance-it'])
const uniqueFolds = storedPref<Record<string, boolean>>('woke.uniqueSideFolds', raw => {
  try { const v = JSON.parse(raw ?? '{}'); return v && typeof v === 'object' ? v : {} } catch { return {} }
}, v => JSON.stringify(v))

function chanceSection (chance: ChanceInfo | null) {
  if (!chance) return []
  const baseInfo = ITEM_BY_REF('ITEM', chance.base)?.[0]
  if (chance.can) {
    // A base only uniques use (Kalandra's Touch's "Ring") has no white copy.
    if (!baseInfo || baseInfo.icon === '%NOT_FOUND%') return []
    const chaos = chaosOf(baseInfo)
    return [{
      key: 'chance-it',
      title: 'Chance it',
      rows: [{ ...sideRow(baseInfo, chaos != null ? autoCurrency(chaos) : undefined, false, `chance-base:${chance.base}`), ref: { name: baseInfo.refName, rarity: 'normal' as const } }]
    }]
  }
  return [{ key: 'chance-it', title: `Can't be chanced: ${chance.label}`, rows: [] as SideRow[] }]
}

// The Foulborn and Vestigial sections, then the uniques a Vestigial implicit comes from.
function uniqueSections (item: ParsedItem, info: UniqueInfo | null, versions: VersionRow[], chance: ChanceInfo | null) {
  const out: Array<{ key: string, title: string, rows: SideRow[], foul?: FoulKindRow[], vest?: string[][], versions?: VersionRow[], note?: string }> = []
  if (versions.length) out.push({ key: 'versions', title: 'Versions', rows: [], versions })
  if (!info) return [...out, ...chanceSection(chance)]
  if (info.foulborn.length) out.push({ key: 'foulborn', title: 'Foulborn', rows: [], foul: info.foulborn })
  if (info.vestigial.length) {
    out.push({
      key: 'vestigial',
      title: 'Vestigial',
      rows: [],
      vest: info.vestigial
    })
  }
  const from: SideRow[] = []
  for (const name of info.vestigialFrom) {
    const src = ITEM_BY_REF('UNIQUE', name)?.[0]
    if (!src) continue
    const chaos = chaosOf(src)
    from.push(sideRow(src, chaos != null ? autoCurrency(chaos) : undefined, false, `vestigial-from:${name}`))
  }
  if (from.length) {
    out.push({
      key: 'vestigial-from',
      title: from.length > 1 ? 'Vestigial mod from one of' : 'Vestigial mod from',
      rows: from
    })
  }
  return [...out, ...chanceSection(chance)]
}

function priceText (price: CurrencyValue) {
  return (price.min === price.max)
    ? displayRounding(price.min, true)
    : `${displayRounding(price.min, true)}–${displayRounding(price.max, true)}`
}
const currencyText = (price: CurrencyValue) => `${priceText(price)} ${unitText(price.currency)}`

function getItemPrices (queryId: string) {
  const dropEntry = ITEM_DROP.find(entry => entry.query.includes(queryId) && isRelatedGroup(entry))
  if (!dropEntry) return null

  const out = {
    label: undefined as string | undefined,
    related: [] as SideRow[],
    items: [] as SideRow[],
    group: dropEntry
  }
  for (const itemId of dropEntry.query) {
    const dbItem = findItemByQueryId(itemId)
    if (!dbItem) return { error: `Can't find "${itemId}".` }

    out.related.push(sideRow(dbItem, findPriceByQueryId(itemId), itemId === queryId, itemId))
  }
  const chaosOf = (price?: CurrencyValue) => !price ? -1 : chaosOfValue(price, usePoeninja().xchgRate.value)
  // A recipe group's items are what it makes, which the recipe list shows.
  for (const itemId of book().used.has(dropEntry) ? [] : realDrops(dropEntry)) {
    const dbItem = findItemByQueryId(itemId)
    if (!dbItem) return { error: `Can't find "${itemId}".` }

    out.items.push(sideRow(dbItem, findPriceByQueryId(itemId), false, itemId))
  }
  out.items.sort((a, b) => chaosOf(b.price) - chaosOf(a.price))

  return out
}

export default defineComponent({
  components: {
    RelatedError,
    WItemRow,
    PriceArt,
    // The tier line loads with the first unique checked, not at startup.
    UniqueTierLine: lazyPart(() => import('@/web/woke/loot-filter/UniqueTierLine.vue'))
  },
  directives: { ItemTip: vItemTip },
  props: {
    item: {
      type: Object as PropType<ParsedItem | null>,
      default: null
    },
    clickPosition: {
      type: String,
      required: true
    },
    // Beside the instant card, whose Full set line says what the stack gives
    // and checks the reward on a click: no Full stack group (Guy's pick B, 2026-11-29).
    noFullStack: {
      type: Boolean,
      default: false
    }
  },
  emits: ['check'],
  setup (props, { emit }) {
    const { updatedAt, queuePricesFetch } = usePoeninja()
    // "Try again" on the error banner: read the item data and prices again.
    const tries = shallowRef(0)
    function retry () { tries.value++; queuePricesFetch() }
    const result = computed(() => {
      // Prices arrive after the panel first shows. Reading tries makes Try again recompute.
      if (!props.item || updatedAt.value === undefined || tries.value < 0) return

      const queryId = getDetailsId(props.item)
      const drops = queryId
        ? getItemPrices(`${queryId.ns}::${queryId.name}${queryId.variant ? ` // ${queryId.variant}` : ''}`)
        : null
      const family = getFamily(props.item)
      if (!family) return drops ?? undefined
      if (!drops || 'error' in drops) return { ...family, items: [], dropRelated: [] as SideRow[] }
      // The drop group stays when it adds items (an essence's other tiers), and
      // what the item drops leaves out what the family already lists.
      const listed = new Set([family, ...otherFamilies(props.item)].flatMap(f => f.related.map(r => r.name)))
      return {
        ...family,
        dropRelated: drops.related.some(r => !listed.has(r.name)) ? drops.related : [],
        items: drops.items.filter(r => !listed.has(r.name))
      }
    })

    interface Section {
      key: string
      title: string
      family?: boolean
      rows: SideRow[]
      sum?: SumLine
      note?: string
      foul?: FoulKindRow[]
      vest?: string[][]
      versions?: VersionRow[]
      // Rows shown until "N more" (base-uniques.ts foldRows).
      cap?: number
    }
    // The card rewards load with the first unique, currency or card checked, and
    // again on the next check if that load failed.
    watch(() => props.item, item => { if (item) { needsConquest(item); needsUniqueInfo(item) } }, { immediate: true })
    const tipItems = shallowRef<Record<string, { d?: string, n?: number }> | null>(null)
    watch(() => props.item, item => {
      const ns = item?.info.namespace
      if (tipItems.value || (ns !== 'UNIQUE' && ns !== 'ITEM' && ns !== 'DIVINATION_CARD')) return
      loadTipItems().then(items => { tipItems.value = items as Record<string, { d?: string, n?: number }> | null }).catch(() => {})
    }, { immediate: true })
    // Which uniques drop at random, for a normal or magic base's chance list.
    const tipDrops = shallowRef<TipPack['drops'] | null>(null)
    const dropTiers = shallowRef<Record<string, number> | null>(null)
    // Only a normal base reads the drop data and tiers (the Orb of Chance
    // list): a magic or rare one skips them (the price check's memory budget).
    watch(() => props.item, item => {
      if (!item || isPoe2Data()) return
      if (!dropTiers.value && item.rarity === ItemRarity.Normal) loadTipDropTiers().then(t => { dropTiers.value = t ?? null }).catch(() => {})
      if (!tipDrops.value && item.rarity === ItemRarity.Normal) loadTipDrops().then(drops => { tipDrops.value = drops }).catch(() => {})
    }, { immediate: true })
    // Templar Vault rewards, read on the first check. The vault code loads
    // then too, not at startup.
    const vaultTable = shallowRef<{ table: VaultTable, giving: (t: VaultTable, name: string) => Vault[] } | null>(null)
    watch(() => props.item, item => {
      if (vaultTable.value || !item || isPoe2Data()) return
      import('@/web/woke/vaults/vaults')
        .then(async m => { const table = await m.loadVaults(); if (table) vaultTable.value = { table, giving: m.vaultsGiving } })
        .catch(() => {})
    }, { immediate: true })
    const extra = computed<Section[]>(() => {
      if (!props.item || !updatedAt.value) return []
      const queryId = getDetailsId(props.item)
      const id = queryId ? `${queryId.ns}::${queryId.name}${queryId.variant ? ` // ${queryId.variant}` : ''}` : null
      const cards = tipItems.value ? getCards(props.item, tipItems.value) : []
      const reward = tipItems.value && props.item.info.namespace === 'DIVINATION_CARD' ? getReward(props.item, tipItems.value) : []
      const recipes = getRecipes(props.item)
      // What a recipe lists already isn't repeated under Also drops.
      const shown = new Set(recipes.flatMap(sec => sec.rows.map(r => r.name)))
      // Where it drops: the drop groups, else the boss table.
      const sources = id ? getSources(props.item, id, cards.length > 0, shown) : []
      return [
        ...(uniquePack.value ? uniqueSections(props.item, getUniqueInfo(props.item, uniquePack.value), getVersions(props.item, uniquePack.value), getChance(props.item, uniquePack.value)) : []),
        ...reward,
        ...getGemKinds(props.item, queryId?.variant),
        // PoE 2 has no drop data (its tooltips aren't PoE 1's). A PoE 1 normal
        // base waits for it: its list is only what drops at random.
        ...(isPoe2Data() ? getChanceTargets(props.item, null, null)
          : props.item.rarity !== ItemRarity.Normal ? getChanceTargets(props.item, null, null)
            : tipDrops.value ? getChanceTargets(props.item, tipDrops.value, dropTiers.value) : []),
        ...getEmblems(props.item, conquest.value),
        ...recipes,
        ...cards,
        ...(sources.length ? sources : getBossDrops(props.item)),
        ...(vaultTable.value ? getVaults(props.item, vaultTable.value.giving(vaultTable.value.table, props.item.info.refName)) : [])
      ]
    })
    const sections = computed<Section[]>(() => {
      const recipeSecs: Section[] = extra.value.filter(sec => sec.key.startsWith('recipe:'))
      // A drop group that only repeats a recipe (Kingmaker's two parts, and
      // Kingmaker) goes: the recipe says it better.
      const inRecipe = new Set(recipeSecs.flatMap(sec => sec.rows.map(r => r.name)))
      // What a card drops is its reward, which the Full stack section shows priced.
      const reward = new Set(extra.value.filter(sec => sec.key === 'reward').flatMap(sec => sec.rows.map(r => r.name)))
      const otherSecs = otherSections()
      // A vault lists what the item's own group lists already (the Uber Elder
      // fragments) only once: in that group.
      const grouped = new Set(otherSecs.filter(sec => sec.key === 'related').flatMap(sec => sec.rows.filter(r => !r.highlight).map(r => r.name)))
      const extras = extra.value
        .filter(sec => !sec.key.startsWith('recipe:'))
        .map(sec => sec.key.startsWith('vault:') ? { ...sec, rows: sec.rows.filter(r => r.highlight || !grouped.has(r.name)) } : sec)
        .filter(sec => !sec.key.startsWith('vault:') || sec.rows.some(r => !r.highlight))
      const others = otherSecs
        .filter(sec => !recipeSecs.length || !sec.rows.every(r => inRecipe.has(r.name)))
        .map(sec => sec.key === 'drops' ? { ...sec, rows: sec.rows.filter(r => !reward.has(r.name)) } : sec)
        .filter(sec => sec.rows.length)
      // Where it comes from is said by its drop, boss or recipe section already:
      // no "Can't be chanced" heading then.
      const sourced = [...recipeSecs, ...extras, ...others].some(sec => /^(from:|boss$|recipe:|vault:)/.test(sec.key))
      const all = [...recipeSecs, ...extras, ...others]
        .filter(sec => !(sec.key === 'chance-it' && !sec.rows.length && sourced))
        .filter(sec => !(props.noFullStack && sec.key === 'reward'))
      const data = conquest.value
      if (!data) return all
      return all.map(sec => sec.rows.some(r => data.ABYSS.some(a => a.jewel === r.info.refName)) ? { ...sec, rows: sec.rows.map(r => withKeystone(r, data)) } : sec)
    })
    function otherSections (): Section[] {
      const res = result.value
      if (!res || !('related' in res)) return []
      const out: Section[] = []
      const group = 'group' in res ? res.group : undefined
      // A "Related to" list leaves out the checked item: it isn't related to
      // itself. A family keeps it (where it ranks), and so does a fragment set
      // (the set reads whole, with its total).
      const sum = res.label == null && group ? setSum(group) : undefined
      const related = res.label != null || sum ? res.related : res.related.filter(r => !r.highlight)
      if (related.some(r => !r.highlight)) out.push({ key: 'related', title: res.label ?? `Related to ${props.item!.info.name}`, family: res.label != null, rows: related, sum })
      for (const fam of otherFamilies(props.item!)) out.push({ key: `family:${fam.label}`, title: fam.label, family: true, rows: fam.related })
      const dropRelated = 'dropRelated' in res ? res.dropRelated.filter(r => !r.highlight) : []
      if (dropRelated.length) out.push({ key: 'drop-related', title: `Related to ${props.item!.info.name}`, rows: dropRelated })
      // A card doesn't drop its reward, it's turned in for it (Guy: "what does this drops in even mean").
      const card = props.item!.category === ItemCategory.DivinationCard
      if (res.items.length) out.push({ key: 'drops', title: card ? `${props.item!.info.name} gives` : `Drops in ${props.item!.info.name}`, rows: res.items })
      return out
    }

    // woke: a unique's drop rarity and loot filter tier. The line says when it
    // has something to show, so a unique with nothing else shows no empty box.
    // PoE 1's loot filter tiers: none in PoE 2.
    const showTier = computed(() => props.item?.rarity === ItemRarity.Unique && !isPoe2Data())
    const tierShown = shallowRef(false)
    watch(showTier, on => { if (!on) tierShown.value = false })

    // woke: a Timeless jewel's conquerors and their keystones.
    const keystones = computed(() => {
      const item = props.item
      const data = conquest.value
      const list = item && data ? data.TIMELESS[item.info.refName] : undefined
      if (!item || !list || !data) return null
      const own = data.ownConquerorId(item.statsByType)
      return list.filter(c => c.keystone).map(c => ({ id: c.id, name: c.keystone!.name, by: c.name, own: c.id === own, tip: keystoneTip(c) }))
    })
    function pickKeystone (id: string) {
      if (props.item) conquestPick.value = { item: props.item, id }
    }

    const canOpen = (row: SideRow) => row.clickable && !row.highlight
    const countOf = (sec: Section) => sec.foul?.length ?? sec.versions?.length ?? (sec.vest ? 0 : sec.rows.length)
    // A Foulborn kind's tooltip: the Foulborn copy's, which says what it replaces.
    const foulTip = (k: FoulKindRow): ItemTipRef => ({ name: `Foulborn ${props.item!.info.refName}`, variant: k.name, noMenu: true })
    // A version's tooltip and click: that variant's mods, as a price check of it.
    const versionTip = (v: VersionRow): ItemTipRef => ({ name: props.item!.info.refName, variant: v.tipVariant, noMenu: true })
    async function openVersion (v: VersionRow) {
      const item = props.item
      if (!item || v.own) return
      const seq = ++clickSeq
      const bases = ITEM_BY_REF('UNIQUE', item.info.refName) ?? []
      const info = bases.find(b => b.unique && v.variant.split(', ').includes(b.unique.base)) ?? item.info
      let text: string | undefined
      // A rolled unique (Impresence, Atziri's Splendour...) is checked by name
      // as an unidentified copy: a version is checked as that version's mods.
      if (v.tipVariant && VARIABLE_ITEMS.has(info.refName) && info.unique) {
        const mods = await loadUniqueMods(info.refName, v.tipVariant).catch(() => null)
        const base = ITEM_BY_REF('ITEM', info.unique.base)?.[0]
        if (mods && base) text = uniqueItemText(info.refName, base.refName, base.craftable?.category, mods)
      }
      const input = await priceCheckRequest({ name: info.refName, rarity: 'unique', variant: v.tipVariant, text }, info)
      if (input && seq === clickSeq && props.item === item) emit('check', input)
    }
    const leagues = useLeagues()
    const showBrowser = inject<((url: string) => void) | undefined>('builtin-browser', undefined)
    function openFoul (k: FoulKindRow) {
      const item = props.item
      const league = leagues.selectedId.value
      if (!item || !league) return
      const base = item.info.unique?.base
      const query = { name: item.info.name, type: base ? (ITEM_BY_REF('ITEM', base)?.[0]?.name ?? base) : undefined }
      import('@/web/woke/related-family/unique-info-trade')
        .then(m => {
          const url = m.foulKindUrl(league, poeWebApi(), query, k.adds)
          // As the price check's own Trade button: the built-in browser when it's on.
          if (Host.isElectron && (AppConfig('price-check') as PriceCheckWidget | undefined)?.builtinBrowser && showBrowser) showBrowser(url)
          else window.open(url)
        })
        .catch(() => {})
    }
    // A unique's mods load before it opens: a later click, or a new check,
    // wins over a click still waiting.
    let clickSeq = 0
    async function open (row: SideRow) {
      if (!canOpen(row)) return
      const seq = ++clickSeq
      const item = props.item
      const input = await priceCheckRequest(row.ref, row.info)
      if (input && seq === clickSeq && props.item === item) emit('check', input)
    }

    // The row's own item (English name, kind, base) for the tooltip and menu,
    // as its click uses.
    const tipOf = (row: SideRow): ItemTipRef => ({ name: row.ref.name, type: row.ref.type, menu: row.ref })

    // woke: folding (Guy's pick S1). A family shows its first FAMILY_ROWS (and the
    // checked item); what a boss "also drops" waits behind "N more".
    const FAMILY_ROWS = 6
    const expanded = shallowRef(new Set<string>())
    const opened = shallowRef(new Set<string>())
    // A click on a heading: the player's own choice stands until the next item.
    let touched = false
    function shownRows (sec: Section): SideRow[] {
      if (expanded.value.has(sec.key)) return sec.rows
      const cut = sec.rows.findIndex(r => r.lead === 'Also drops')
      let rows = cut >= 0 ? sec.rows.slice(0, cut) : sec.rows
      if (sec.family && rows.length > FAMILY_ROWS + 2) {
        const own = rows.findIndex(r => r.highlight)
        rows = own >= FAMILY_ROWS ? [...rows.slice(0, FAMILY_ROWS - 1), rows[own]] : rows.slice(0, FAMILY_ROWS)
      }
      if (sec.cap != null) rows = foldRows(rows, sec.cap).shown as SideRow[]
      return rows
    }
    // Foulborn kinds: the first FOUL_ROWS (and the checked item's own) until "N more".
    const FOUL_ROWS = 3
    function shownFoul (sec: Section): FoulKindRow[] {
      const all = sec.foul ?? []
      if (expanded.value.has(sec.key) || all.length <= FOUL_ROWS + 1) return all
      const own = all.findIndex(k => k.own)
      return own >= FOUL_ROWS ? [...all.slice(0, FOUL_ROWS - 1), all[own]] : all.slice(0, FOUL_ROWS)
    }
    const isOpen = (sec: Section) => opened.value.has(sec.key)
    function toggle (sec: Section) {
      touched = true
      const next = new Set(opened.value)
      if (next.has(sec.key)) next.delete(sec.key); else next.add(sec.key)
      opened.value = next
      if (UNIQUE_FOLD_KEYS.has(sec.key)) uniqueFolds.value = { ...uniqueFolds.value, [sec.key]: next.has(sec.key) }
    }
    function summary (sec: Section): { text: string, coin?: string } | null {
      if (sec.sum) return { text: `${sec.sum.label.toLowerCase()} ${sec.sum.value}` }
      if (sec.foul || sec.versions) {
        const top = Math.max(-1, ...(sec.foul ?? sec.versions ?? []).map(k => k.chaos ?? -1))
        if (top < 0) return null
        const p = autoCurrency(top)
        return { text: `top ${priceText(p)}`, coin: priceCoin(p.currency) }
      }
      let top: SideRow | undefined
      for (const r of sec.rows) if (r.price && (!top || chaosOfPrice(r.price) > chaosOfPrice(top.price!))) top = r
      return top?.price ? { text: `top ${priceText(top.price)}`, coin: priceCoin(top.price.currency) } : null
    }
    // Open every group, then fold from the last until the list fits above the
    // screen's bottom; the first group always stays open.
    const root = shallowRef<HTMLElement | null>(null)
    const FIT_MARGIN = 8
    async function fit () {
      const keys = sections.value.map(sec => sec.key)
      // A unique's own groups open or fold as the player last left them.
      const kept = uniqueFolds.value
      opened.value = new Set(keys.filter(k => kept[k] !== false))
      await nextTick()
      for (let i = keys.length - 1; i > 0; i--) {
        if (kept[keys[i]] != null) continue
        const node = root.value
        if (!node || touched) return
        const box = node.getBoundingClientRect()
        if (box.bottom <= window.innerHeight - FIT_MARGIN) return
        const next = new Set(opened.value)
        next.delete(keys[i])
        opened.value = next
        await nextTick()
      }
    }
    watch(() => props.item, () => { touched = false; expanded.value = new Set() })
    watch(() => sections.value.map(sec => sec.key).join('\u0000'), () => { if (!touched) fit() }, { immediate: true })
    // The Tier line loads after the groups were fitted: fit again once it shows.
    watch(tierShown, on => { if (on && !touched) fit() })

    return {
      root,
      showTier,
      tierShown,
      expanded,
      shownRows,
      shownFoul,
      isOpen,
      toggle,
      summary,
      result,
      retry,
      sections,
      keystones,
      pickKeystone,
      canOpen,
      open,
      tipOf,
      priceText,
      countOf,
      foulTip,
      openFoul,
      versionTip,
      openVersion,
      autoPrice: (chaos: number) => autoCurrency(chaos),
      ratioText: (r: number) => r >= 10 ? String(Math.round(r)) : String(Math.round(r * 10) / 10),
      coin: (price: CurrencyValue) => priceCoin(price.currency),
      // PoE 2 marks a Greater/Perfect orb's tier on the row's art (P12).
      poe2: isPoe2Data()
    }
  }
})
</script>

<style lang="postcss" module>
.wrapper {
  width: 17.5rem;
  max-width: 100%;
  margin-top: 1.5rem;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-md);
  overflow: hidden;
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  box-shadow: var(--w-shadow);
}
.hd {
  display: flex;
  width: 100%;
  text-align: left;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
  padding: 6px 12px;
  background: var(--w-panel-solid);
  border-bottom: 1px solid var(--w-line);
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
  color: var(--w-accent);
}
.row {
  display: grid;
  grid-template-columns: 28px minmax(0, 1fr) auto;
  gap: 8px;
  align-items: center;
  min-height: 36px;
  padding: 2px 12px;
  border-bottom: 1px solid var(--w-line-soft);
}
.row:last-child { border-bottom: 0; }
.fold { justify-content: flex-start; align-items: center; cursor: pointer; border-top: 1px solid var(--w-line); }
.fold:first-child { border-top: 0; }
.fold:hover { filter: brightness(1.15); }
.chev { flex: none; width: 10px; font-size: var(--w-fs-xs); color: var(--w-faint); transition: transform .12s; }
.fold[aria-expanded="true"] .chev { transform: rotate(90deg); }
/* "Uniques on Runemastered Knight Armour" wraps rather than losing the base. */
.title { min-width: 0; overflow-wrap: anywhere; }
.top { margin-left: auto; display: inline-flex; align-items: center; gap: 3px; font-family: var(--w-body); font-size: var(--w-fs-sm); color: var(--w-dim); white-space: nowrap; }
.more { display: block; width: 100%; padding: 3px 12px 4px 48px; text-align: left; font-size: var(--w-fs-sm); color: var(--w-faint); cursor: pointer; }
.more:hover { color: var(--w-fg); }
.count { font-family: var(--w-body); font-size: var(--w-fs-sm); color: var(--w-faint); white-space: nowrap; }
/* woke: a long family scrolls inside the panel; the panel never outgrows the window. */
/* Beside the instant card, which zooms it 1.4x (--w-instant-scale): the same height on screen as before. */
.list { max-height: calc(min(26rem, 60vh) / var(--w-instant-scale, 1)); overflow-y: auto; overscroll-behavior: contain; }
.tight .row { min-height: 30px; }
.click { cursor: pointer; }
.click:hover { background: var(--w-panel-3); }
/* Beside the instant card the list can grow to its graph box: the footer stays at the foot. */
.ft { margin-top: auto; padding: 4px 12px; border-top: 1px solid var(--w-line); font-size: var(--w-fs-sm); color: var(--w-faint); }
.me { background: var(--w-accent-soft); }
.art { width: 28px; height: 28px; object-fit: contain; }
.name { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: #d98a4a; }
.price { display: inline-flex; align-items: center; gap: 3px; font-weight: 600; white-space: nowrap; font-variant-numeric: tabular-nums; }
.coin { width: 16px; height: 16px; object-fit: contain; }
.none { color: var(--w-faint); font-weight: 400; }
.qty { color: var(--w-faint); margin-right: 4px; }
.gives { color: var(--w-faint); margin-left: 6px; }
.tag { color: #d20000; margin-left: 6px; font-size: var(--w-fs-sm); }
/* woke: a keystone: the tree's round frame, in CSS (no keystone art is bundled). */
.ks { width: 20px; height: 20px; margin: 0 4px; border-radius: 50%; border: 2px solid #9a8355; background: radial-gradient(#3b2f6b, #14102a); box-sizing: border-box; }
.kname { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: #b8a3ff; }
.ksub { display: block; font-size: var(--w-fs-sm); color: #b8a3ff; line-height: 1.2; overflow: hidden; text-overflow: ellipsis; }
.kby { margin-left: 6px; font-size: var(--w-fs-sm); color: var(--w-faint); }
button.row { width: 100%; text-align: left; }
.lead { padding: 3px 12px 2px; font-size: var(--w-fs-sm); color: var(--w-faint); background: var(--w-panel-solid); border-bottom: 1px solid var(--w-line-soft); }
.sum { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 8px; padding: 5px 12px; border-top: 1px solid var(--w-line); font-size: var(--w-fs-sm); color: var(--w-dim); }
.sum b { color: var(--w-fg); font-variant-numeric: tabular-nums; }
.foulRow { grid-template-columns: minmax(0, 1fr) auto; align-items: start; padding-block: 5px; }
.foulLines { display: grid; min-width: 0; gap: 1px; font-size: var(--w-fs-sm); line-height: 1.3; }
.kindName { color: var(--w-faint); }
.foul { color: var(--w-mod-foulborn); }
.gone { color: var(--w-faint); text-decoration: line-through; }
/* Folded: each mod on one line; the full text is in the row's tooltip and under "N more". */
.short .foulLines > span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.foulPrice { display: grid; justify-items: end; }
.foulPrice > span:first-child { display: inline-flex; align-items: center; gap: 3px; }
.ratio { font-size: var(--w-fs-xs); font-weight: 400; color: var(--w-faint); }
.verName { color: var(--w-fg); }
.verLine { color: var(--w-r-magic); }
.vestRow { display: grid; gap: 1px; padding: 5px 12px; font-size: var(--w-fs-sm); line-height: 1.3; }
.vest { color: var(--w-mod-vestigial); }
.note { padding: 0 12px 5px; font-size: var(--w-fs-sm); color: var(--w-faint); }
</style>
