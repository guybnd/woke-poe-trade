<template>
      <div :class="$style.wrap" data-qa="forbidden">
        <!-- Where the class comes from: the window's one build strip, plus Pick a class -->
        <Teleport defer to="#jewel-strip-host">
          <BuildStrip :options="SOURCES" :model-value="config.source" :name="stripName" :sub="stripSub" :problem="stripProblem"
            :fix="stripProblem && config.source !== 'class' ? 'Pick a class' : undefined" @update:model-value="setSource($event as ForbiddenSource)" @fix="setSource('class')">
            <WBackLink v-if="shownClass" :to="config.source === 'class' ? config.pickClass : 'Yours'" @back="shownClass = null" />
            <WSelect v-if="config.source === 'class' && !shownClass" :model-value="config.pickClass" @update:model-value="config.pickClass = $event as ClassName" :options="CLASS_OPTIONS" data-qa="forbidden-class" />
            <span v-else-if="shownClass" :class="$style.cls" data-qa="forbidden-class">{{ shownClass }}</span>
            <span :class="$style.sr" data-qa="forbidden-source">{{ who.label }}</span>
            <WButton v-if="otherPath" size="sm" variant="ghost" title="Use the PoB build other windows use" @click="useActive ? useActive() : (config.pobPath = null)">Use the build in use</WButton>
            <WInfo text="Both jewels must name the same notable, from your class: any of its three ascendancies, or the one notable only these jewels give.
- Each is **Limited to 1**, so a build has one pair.
- The **estimate** (~, dim) is poe.ninja's price of both jewels.
- The magnifier runs two trade searches for the real cheapest pair: Flame, Flesh and the total in gold.
- The **Flame** and **Flesh** buttons open the price check on that jewel." />
          </BuildStrip>
        </Teleport>

        <JewelLoad v-if="!all.length" qa="forbidden-list" :failed="loadFailed" :rows="8" @retry="retry">
          <WButton size="sm" variant="ghost" data-qa="forbidden-open-pob" @click="openPob">Open PoB builds</WButton>
        </JewelLoad>

        <section v-for="g in groups" :key="g.group" :class="$style.sec" data-qa="forbidden-group">
          <div :class="$style.head"><span>{{ g.group }}</span><span v-if="g.mine" :class="$style.mine" title="Your class">•</span></div>
          <div v-for="n in g.rows" :key="n.node" :ref="el => rowRef(n.name, el)" :class="[$style.nrow, { [$style.have]: has(n), [$style.focus]: marked === n.name }]"
            data-qa="forbidden-row" data-no-item-tip="an ascendancy notable, not an item: its own tooltip says what it does">
            <span v-mod-tip="notableTip(n)" :class="$style.name"><i v-if="has(n)" class="fas fa-check" :class="$style.ok" title="Your tree already has it" data-qa="forbidden-have" />{{ n.name }}</span>
            <!-- One price cell, the same width whatever it shows (pick 5) -->
            <span :class="$style.price" data-qa="forbidden-price-cell">
              <span v-if="answer(n)?.state === 'done'" :class="$style.pair" data-qa="forbidden-pair">
                <img v-item-tip="{ name: FLAME }" data-item-tip :src="flameArt" alt="Flame" :class="$style.art"><span :class="$style.dim" :title="partTip(answer(n)!.flame)"><WPriceText :text="partText(answer(n)!.flame)" /></span>
                <img v-item-tip="{ name: FLESH }" data-item-tip :src="fleshArt" alt="Flesh" :class="$style.art"><span :class="$style.dim" :title="partTip(answer(n)!.flesh)"><WPriceText :text="partText(answer(n)!.flesh)" /></span>
                <b v-if="answer(n)!.total != null"><WPriceText :text="fmt(answer(n)!.total!)" /></b>
              </span>
              <WSkeleton v-else-if="answer(n)?.state === 'busy'" :rows="1" :value="false" :class="$style.sk" data-qa="forbidden-busy" />
              <span v-else-if="answer(n)?.state === 'error'" :class="$style.err" :title="answer(n)!.error" data-qa="forbidden-failed">
                <i class="fas fa-exclamation-circle" aria-hidden="true" /> failed
                <WButton size="sm" variant="ghost" icon="fas fa-rotate-right" title="Try again" aria-label="Try again" data-qa="forbidden-retry" @click="price(n)" />
              </span>
              <span v-else-if="estimate(n) != null" :class="$style.est" data-qa="forbidden-estimate" title="poe.ninja's price of both jewels">~<WPriceText :text="fmt(estimate(n)!)" /></span>
            </span>
            <span :class="$style.btns">
              <WButton size="sm" variant="ghost" icon="fas fa-magnifying-glass-dollar" aria-label="Price" data-qa="forbidden-price" :disabled="answer(n)?.state === 'busy'" title="Price: two trade searches for the cheapest Forbidden Flame and Forbidden Flesh with this notable" @click="price(n)" />
              <button v-item-tip="{ name: FLAME }" data-item-tip type="button" class="w-btn-soft" :class="$style.jbtn" aria-label="Flame" data-qa="forbidden-check-flame" @click="check(n, 'flame', $event)"><img :src="flameArt" alt=""></button>
              <button v-item-tip="{ name: FLESH }" data-item-tip type="button" class="w-btn-soft" :class="$style.jbtn" aria-label="Flesh" data-qa="forbidden-check-flesh" @click="check(n, 'flesh', $event)"><img :src="fleshArt" alt=""></button>
            </span>
          </div>
        </section>
      </div>
</template>

<script setup lang="ts">
// The Jewel searcher's Forbidden Flame and Flesh tab (it was the Forbidden
// pair finder window): the notables a Forbidden Flame and Flesh pair
// can give your class, poe.ninja's price of each pair, and on a click the
// real cheapest pair from trade.
import { computed, inject, nextTick, onBeforeUnmount, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { ITEM_BY_REF, STATS_ITERATOR } from '@/assets/data'
import { AppConfig, poeWebApi } from '@/web/Config'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { elementPoint, openPriceCheck } from '../ui/tooltip/item-price-check'
import type { TradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { WButton, WInfo, WPriceText, WSelect, WSkeleton, formatChaos, itemArt, vItemTip } from '../ui'
import { showWithOverlay } from '../dock/dock'
import BuildStrip from '../megalo/BuildStrip.vue'
import type { SourceOption } from '../megalo/BuildStrip.vue'
import JewelLoad from '../megalo/JewelLoad.vue'
import { vModTip } from '../ui/tooltip/mod-line-tip'
import WBackLink from '../ui/WBackLink.vue'
import type { ModLine } from '../ui/tooltip/mod-line-tip'
import { useWindowKeys } from '../ui/window-keys'
import { priceCheckTradeStatus } from '../shared/trade-status'
import { askOnce, keptAnswer } from '../shared/on-demand'
import { usePriceIndex } from '../market/price-index'
import { useActiveBuild } from '../pob-builds/active'
import { character } from '../pob-builds/character'
import { loadPassiveTree } from '../pob-builds/passive-tree'
import { loadoutOf } from '../pob-builds/build-model'
import { onSharedDataChange } from '../app/live-data'
import { POB_BUILDS_TYPE, pobApi } from '../pob-builds/widget'
import type { PobBuildsWidget, PobDetails } from '../pob-builds/widget'
import { CLASSES, FLAME, FLESH, FLAME_BASE, FLESH_BASE, ascendancyShown, cheapest, classOf, forbiddenNotables, groupsFor, jewelQuery, jewelText, pairEstimate, ONLY_HERE } from './notables'
import type { CheapestOf, ClassName, ForbiddenNotable } from './notables'
import type { ForbiddenSource, ForbiddenWidget } from './widget'

// shown: the Jewel searcher is open on this tab. anchor: its window, for the back button.
// setSharedSource: PoB build and Character are the whole window's (the Jewel searcher's one build strip).
const props = defineProps<{ config: ForbiddenWidget, shown: boolean, anchor: () => Element | undefined, setSharedSource?: (v: ForbiddenSource) => void, useActive?: () => void }>()
const config = props.config

const SOURCES: SourceOption[] = [{ value: 'pob', label: 'PoB build', icon: 'fa-file-lines' }, { value: 'character', label: 'Character', icon: 'fa-user' }, { value: 'class', label: 'Pick a class', icon: 'fa-users' }]
function setSource (v: ForbiddenSource) {
  if (props.setSharedSource) props.setSharedSource(v)
  else config.source = v
}
const flameArt = computed(() => itemArt({ name: FLAME }) ?? '')
const fleshArt = computed(() => itemArt({ name: FLESH }) ?? '')
const wm = inject<WidgetManager | undefined>('wm', undefined)
function openPob () {
  const pob = AppConfig().widgets.find(w => w.wmType === POB_BUILDS_TYPE)
  if (!wm || !pob) return
  showWithOverlay(wm, pob.wmId)
  wm.bringToTop(pob.wmId)
}
const CLASS_OPTIONS = CLASSES.map(c => ({ value: c, label: c }))

// The mouse's back button: back from a class you looked at to yours, as "Back to yours".
useWindowKeys(() => props.anchor(), { back: () => { shownClass.value = null } })
const leagues = useLeagues()
const active = useActiveBuild()
const ninja = usePoeninja()
const index = usePriceIndex()

// ---- the notable list ----
const all = shallowRef<ForbiddenNotable[]>([])
// Why the list didn't read (shown with Try again), or null while reading.
const loadFailed = shallowRef<string | null>(null)
function retry () { loaded = false; loadFailed.value = null; load().catch(() => {}) }
let loaded = false
let loads = 0
async function load () {
  if (loaded) return
  loaded = true
  // A read started before a data update is dropped.
  const mine = ++loads
  try {
    const tree = await loadPassiveTree()
    if (mine !== loads) return
    all.value = forbiddenNotables(STATS_ITERATOR('matching modifier on Forbidden'), id => tree.get(id))
  } catch { /* No tree data: said below. */ }
  if (mine === loads && !all.value.length) {
    loaded = false
    loadFailed.value = "Couldn't read the notable list: the passive tree isn't downloaded yet. Open PoB builds once to get it."
  }
}
watch(() => props.shown, (open) => { if (open) load().catch(() => {}) }, { immediate: true })
onBeforeUnmount(onSharedDataChange(() => {
  loaded = false
  loads++
  if (props.shown) setTimeout(() => { load().catch(() => {}) }, 0)
}))

// ---- whose class ----
const otherPath = computed(() => config.source === 'pob' && config.pobPath && config.pobPath !== active.relPath.value ? config.pobPath : null)
const other = shallowRef<PobDetails | null>(null)
const otherFailed = shallowRef(false)
let otherRead = 0
watch([otherPath, () => props.shown], async ([path, open], old) => {
  if (!path || (!open && path === old?.[0])) return
  const read = ++otherRead
  if (path !== old?.[0]) { other.value = null; otherFailed.value = false }
  const pob = AppConfig().widgets.find(w => w.wmType === POB_BUILDS_TYPE) as PobBuildsWidget | undefined
  try {
    if (!pob) throw new Error('no PoB builds window')
    const d = await pobApi.read(pob, path)
    if (read === otherRead) { other.value = d; otherFailed.value = false }
  } catch {
    if (read === otherRead) { other.value = null; otherFailed.value = true }
  }
}, { immediate: true })

// The tree in use: for the build in use, the loadout every window shows
// (your level and act, or the set you picked); for another build, PoB's own.
function activeNodes (d: PobDetails, inUse: boolean): Set<number> {
  const t = inUse
    ? loadoutOf(d, active.level.value, active.act.value, active.loadout.value).tree
    : d.trees.find(t => t.isActive && !t.divider) ?? d.trees.find(t => !t.divider)
  return new Set(t?.nodes ?? [])
}

// A notable of another class asked for from the search palette: that class
// shows until you pick a source or class yourself. Your saved choice stays.
const shownClass = shallowRef<ClassName | null>(null)
watch(() => [config.source, config.pickClass], () => { shownClass.value = null })

const who = computed<{ label: string, cls: ClassName | null, asc: string | null, nodes: Set<number> }>(() => {
  const none = (label: string) => ({ label, cls: null, asc: null, nodes: new Set<number>() })
  if (shownClass.value) return { label: shownClass.value, cls: shownClass.value, asc: null, nodes: new Set() }
  if (config.source === 'class') return { label: config.pickClass, cls: config.pickClass, asc: null, nodes: new Set() }
  if (config.source === 'character') {
    const c = character.value
    if (!c) return none('No character read yet. Read it in PoB builds › Character, or pick a class.')
    const cls = classOf(c.character.class)
    if (!cls) return none(`Can't tell the class of ${c.character.name}. Pick a class instead.`)
    return { label: `${c.character.name} · ${c.character.class}`, cls, asc: ascendancyShown(c.character.class), nodes: new Set(c.tree.nodes) }
  }
  const path = otherPath.value ?? active.relPath.value
  const d = otherPath.value ? other.value : active.details.value
  const name = path?.replace(/\.xml$/i, '')
  if (!path) return none('No PoB build in use. Pick one in PoB builds, or pick a class.')
  if (!d) return none(otherPath.value && otherFailed.value ? `Couldn't read ${name}. It may have moved.` : `Reading ${name}…`)
  const asc = d.ascendClassName && d.ascendClassName !== 'None' ? d.ascendClassName : ''
  const cls = classOf(asc) ?? classOf(d.className)
  if (!cls) return none(`Can't tell the class of ${name}. Pick a class instead.`)
  return { label: `${name} · ${asc || d.className}`, cls, asc: ascendancyShown(asc), nodes: activeNodes(d, !otherPath.value) }
})
const cls = computed(() => who.value.cls)
// The strip: the build or character's name in gold, its class dim; or what's wrong.
const stripName = computed(() => config.source === 'class' || shownClass.value || !cls.value ? undefined : who.value.label.split(' · ')[0])
const stripSub = computed(() => config.source === 'class' || shownClass.value ? undefined : !cls.value ? (who.value.label.startsWith('Reading') ? who.value.label : undefined) : who.value.label.split(' · ').slice(1).join(' · '))
const stripProblem = computed(() => !cls.value && !shownClass.value && config.source !== 'class' && !who.value.label.startsWith('Reading') ? who.value.label : null)
const groups = computed(() => cls.value ? groupsFor(all.value, cls.value, who.value.asc) : [])
function has (n: ForbiddenNotable): boolean { return who.value.nodes.has(n.node) }

// ---- the row the search palette asked for ----
const rows = new Map<string, HTMLElement>()
function rowRef (name: string, el: unknown) { if (el instanceof HTMLElement) rows.set(name, el); else rows.delete(name) }
// Taken once: the request is cleared, so later opens and your own picks
// aren't pulled back to it. Waits for the list and for your class to be known.
const marked = shallowRef<string | null>(null)
watch([() => config.focus, all, () => who.value.label], async ([focus]) => {
  if (!focus || !all.value.length) return
  const n = all.value.find(n => n.name === focus)
  if (!n) { config.focus = null; return }
  if (!cls.value && config.source !== 'class' && who.value.label.startsWith('Reading')) return
  if (n.cls !== cls.value) shownClass.value = n.cls
  config.focus = null
  marked.value = focus
  await nextTick()
  rows.get(focus)?.scrollIntoView({ block: 'center' })
}, { immediate: true })

// ---- prices ----
const divine = computed(() => ninja.xchgRate.value ?? null)
function fmt (chaos: number): string { return formatChaos(chaos, divine.value) }
// One jewel's price; "?" when listed with no price, "-" when none listed (the hover says which).
function partText (c: CheapestOf): string { return c.chaos == null ? (c.listings ? '?' : '-') : fmt(c.chaos) }
function partTip (c: CheapestOf): string { return c.chaos == null ? (c.listings ? `${c.listings} listed, no price` : 'none listed') : fmt(c.chaos) }

// poe.ninja's two Forbidden jewel rows for this notable, from the Market's saved prices.
const ninjaRows = computed(() => {
  const by = new Map<string, Array<{ chaos: number }>>()
  for (const i of index.snapshot.value?.items ?? []) if (i.type === 'ForbiddenJewel') by.set(i.name, [...(by.get(i.name) ?? []), i])
  return by
})
function estimate (n: ForbiddenNotable): number | null { return pairEstimate(ninjaRows.value.get(n.name) ?? []) }

interface Answer { state: 'busy' | 'done' | 'error', flame: CheapestOf, flesh: CheapestOf, total: number | null, error?: string }
const busy = shallowRef<Record<string, Answer>>({})
const NONE: CheapestOf = { chaos: null, listings: 0 }
function key (n: ForbiddenNotable): string { return `forbidden:${leagues.selectedId.value}:${priceCheckTradeStatus().option}:${n.node}` }
function answer (n: ForbiddenNotable): Answer | undefined {
  const kept = keptAnswer<{ flame: CheapestOf, flesh: CheapestOf }>(key(n))
  if (kept) return { state: 'done', ...kept, total: kept.flame.chaos != null && kept.flesh.chaos != null ? kept.flame.chaos + kept.flesh.chaos : null }
  return busy.value[key(n)]
}

function body (n: ForbiddenNotable, jewel: 'flame' | 'flesh') {
  const q = jewelQuery(n, jewel, priceCheckTradeStatus().option)
  // The international site takes English names, a regional one its own.
  if (poeWebApi() !== 'www.pathofexile.com') {
    const name = jewel === 'flame' ? FLAME : FLESH
    const base = jewel === 'flame' ? FLAME_BASE : FLESH_BASE
    q.query.name = ITEM_BY_REF('UNIQUE', name)?.[0]?.name ?? name
    q.query.type = ITEM_BY_REF('ITEM', base)?.[0]?.name ?? base
  }
  return q
}

async function cheapestOf (n: ForbiddenNotable, jewel: 'flame' | 'flesh', league: string): Promise<CheapestOf> {
  const { requestResults, requestTradeResultList } = await import('@/web/price-check/trade/pathofexile-trade')
  const search = await requestTradeResultList(body(n, jewel) as unknown as TradeRequest, league)
  if (!search.result.length) return NONE
  const listings = await requestResults(search.id, search.result.slice(0, 5), { accountName: '' })
  if (!divine.value) throw new Error('Waiting for the divine rate from poe.ninja. Try again in a moment.')
  return cheapest(listings, search.total, divine.value)
}

function price (n: ForbiddenNotable) {
  const league = leagues.selectedId.value
  if (!league) return
  const k = key(n)
  busy.value = { ...busy.value, [k]: { state: 'busy', flame: NONE, flesh: NONE, total: null } }
  askOnce(k, async () => ({ flame: await cheapestOf(n, 'flame', league), flesh: await cheapestOf(n, 'flesh', league) }))
    .then(() => { const rest = { ...busy.value }; delete rest[k]; busy.value = rest }) // eslint-disable-line @typescript-eslint/no-dynamic-delete
    .catch((e: unknown) => {
      busy.value = { ...busy.value, [k]: { state: 'error', flame: NONE, flesh: NONE, total: null, error: e instanceof Error ? e.message : String(e) } }
    })
}

// Opens the price check on one jewel with this notable, as if copied in game.
function check (n: ForbiddenNotable, jewel: 'flame' | 'flesh', e: MouseEvent) {
  openPriceCheck({ name: jewel === 'flame' ? FLAME : FLESH, text: jewelText(n, jewel) }, elementPoint(e)).catch(() => {})
}

// ---- tooltip: the game-style mod card, as every mod row (v-mod-tip) ----
function notableTip (n: ForbiddenNotable): ModLine {
  return {
    head: n.name,
    text: n.stats.length ? n.stats : n.group === 'Ascendant' ? `The Ascendant's ${n.name} node.` : 'No stats in the tree data.',
    notes: [
      `${n.group === ONLY_HERE ? 'Only Forbidden jewels give it' : `${n.group} notable`}. ${n.cls} jewels only.`,
      has(n) && 'Your tree already has it.'
    ]
  }
}
</script>

<style module>
.wrap { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; font-size: var(--w-fs-sm); }
.sec { display: grid; gap: 2px; }
.head { display: flex; align-items: center; gap: 6px; color: var(--w-label); border-bottom: 1px solid var(--w-line); padding-bottom: 2px; }
.mine { color: var(--w-gold-hi); }
.dim { color: var(--w-dim); }
.cls { color: var(--w-gold-hi); }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
.err { display: inline-flex; align-items: center; gap: 4px; color: var(--w-err, var(--w-r-unique)); }
/* One line per notable: name, a fixed price cell, three icon buttons (pick 5). */
.nrow { display: grid; grid-template-columns: minmax(0, 1fr) 13.5rem auto; align-items: center; gap: 8px; min-height: 26px; padding: 0 4px; border-bottom: 1px solid var(--w-line-soft); }
.nrow:hover { background: var(--w-well); }
.nrow.have .name { opacity: 0.6; }
.nrow.focus { box-shadow: inset 2px 0 0 var(--w-gold-hi); }
.name { min-width: 0; color: var(--w-fg); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ok { color: var(--w-up, #6cc77a); margin-right: 5px; font-size: 0.85em; }
.price { display: flex; align-items: center; justify-content: flex-end; gap: 4px; min-width: 0; overflow: hidden; white-space: nowrap; font-variant-numeric: tabular-nums; }
.est { color: var(--w-dim); }
.pair { display: inline-flex; align-items: center; gap: 3px; }
.pair b { color: var(--w-gold-hi); font-weight: normal; margin-left: 4px; }
.art { width: calc(16px * var(--w-text-scale, 1)); height: calc(16px * var(--w-text-scale, 1)); object-fit: contain; }
.sk { width: 60%; }
.btns { display: inline-flex; gap: 2px; }
.jbtn { display: inline-grid; place-items: center; width: var(--w-ctl-h); height: var(--w-ctl-h); padding: 0; border-radius: 2px; }
.jbtn img { width: calc(18px * var(--w-text-scale, 1)); height: calc(18px * var(--w-text-scale, 1)); object-fit: contain; }
</style>
