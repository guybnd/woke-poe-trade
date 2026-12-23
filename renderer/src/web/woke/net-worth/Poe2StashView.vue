<template>
  <div :class="$style.body" data-poe2-stash>
    <!-- Summary line, as PoE 1's: total, today, per hour, sold today, priced in tabs. -->
    <section :class="$style.summary">
      <span :class="$style.total" class="w-num" data-poe2-stash-total>{{ amount(nw.ledger.value.chaos) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></span>
      <span v-if="today != null" class="w-num" :class="tone(today)" title="Items gained and lost since the last sync before today" data-poe2-today>{{ signed(today) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /> today</span>
      <span v-if="rateNow != null" class="w-num" :class="tone(rateNow)" data-poe2-rate>{{ signed(rateNow) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" />/h <span class="w-dim">{{ rateWindow }}</span></span>
      <button v-if="soldToday.count" type="button" class="w-num" :class="$style.gold" :title="`${soldToday.count} ${soldToday.count === 1 ? 'sale' : 'sales'} today. Click for the Sales view`" @click="emit('view', 'sales')">Sold {{ amount(soldToday.chaos) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /> today</button>
      <button v-if="priced.count" type="button" class="w-num" :class="$style.gold" :title="`${priced.count} ${priced.count === 1 ? 'item' : 'items'} with a price note in your public tabs. Click for the Listed view`" data-poe2-priced @click="emit('view', 'listed')"><i class="fas fa-globe" :class="$style.pub" /><template v-if="priced.chaos > 0">Priced {{ amount(priced.chaos) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></template><template v-else>{{ priced.count }} priced</template></button>
      <span class="grow" />
      <slot name="head" />
    </section>

    <!-- A sync under way (polish pick A): a thin bar under the numbers, or the
         full one while nothing is read yet. -->
    <ReadProgress v-if="running" :thin="items.length > 0" :label="progress || 'Reading your public tabs'" :done="poe2Stash?.progress?.done" :total="poe2Stash?.progress?.total" :note="resume" data-poe2-stash-progress />

    <WEmpty v-if="!items.length && !running" icon="fas fa-box-open">
      Nothing read yet
      <template #actions><WButton size="sm" icon="fas fa-sync-alt" :disabled="!canSync" data-poe2-empty-sync @click="emit('sync')">Sync tabs</WButton></template>
    </WEmpty>
    <template v-if="items.length">
      <!-- Chart | Per hour (PoE 1's halves). -->
      <section :class="$style.halves">
        <div :class="$style.box" data-poe2-chart>
          <div :class="$style.boxHead"><span :class="$style.caps">Stash</span><span class="w-dim text-xs w-num">{{ nw.series.value.length }} {{ nw.series.value.length === 1 ? 'sync' : 'syncs' }}</span></div>
          <LedgerChart v-if="nw.series.value.length > 1" :series="nw.series.value" axes mode="total" :goal-div="null" :height="96" :sales="chartSales" />
          <div v-else class="w-dim text-xs" :class="$style.wait" data-poe2-chart-wait>The line starts here: one point per sync, from this one on.</div>
        </div>
        <div :class="$style.box" data-goto-spot="per-hour" data-poe2-per-hour>
          <div :class="$style.boxHead">
            <span :class="$style.caps">Per hour</span>
            <WSegmented :model-value="rateWindow" :options="WINDOW_OPTIONS" title="The time Per hour counts" @update:model-value="setWindow($event as RateWindow)" />
          </div>
          <div :class="$style.tiles">
            <div :title="rateTipText"><span :class="$style.caps">Per hour</span><b :class="[$style.bigRate, tone(rateNow)]" class="w-num" data-rate-big><template v-if="rateNow != null">{{ signed(rateNow) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" />/h</template><template v-else-if="rate.hubOnly">No maps</template><template v-else>—</template></b></div>
            <div><span :class="$style.caps">Maps</span><b class="w-num">{{ rate.maps }}</b></div>
            <div title="Items gained and lost in this window, from sync to sync"><span :class="$style.caps">Stash</span><b class="w-num" :class="tone(rate.chaos)">{{ signed(toUnit(rate.chaos)) }}</b></div>
            <div><span :class="$style.caps">Played</span><b class="w-num">{{ span(rate.playMs) }}</b></div>
          </div>
          <!-- Price changes on what you had, apart from Per hour (pick A, 2026-12-23). -->
          <div v-if="movedNow != null" :class="$style.moved" :title="movedTip" data-poe2-rate-moves><span>Price moves</span><span class="w-num" :class="tone(movedNow)">{{ signed(movedNow) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></span></div>
          <template v-if="splitTotal > 0">
            <!-- The labels sit inside the colours when they fit (split-fit.ts), as in PoE 1. -->
            <div ref="splitEl" :class="$style.split" data-time-split><span v-for="x in splitParts" :key="x.id" :class="$style[x.id]" :style="{ flexGrow: x.ms }" :title="`${x.label}: ${span(x.ms)}`" :data-split-part="x.id"><span v-if="splitText[x.id]" :class="$style.segText" class="w-num">{{ splitText[x.id] }}</span></span></div>
          </template>
          <div v-else class="w-dim text-xs">Per hour needs two syncs with play between them.</div>
        </div>
      </section>

      <!-- Since last sync | Sold + Where it is | Price moves (PoE 1's columns). -->
      <section :class="$style.cols">
        <div data-poe2-since>
          <div :class="$style.sideHead"><span :class="$style.caps">Since last sync</span><b v-if="nw.since.value?.chaos != null" class="w-num" data-poe2-since-total :class="tone(nw.since.value.chaos)">{{ signed(toUnit(nw.since.value.chaos)) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></b></div>
          <template v-if="nw.since.value?.changes.length">
            <div v-for="c in nw.since.value.changes.slice(0, 8)" :key="c.key" :class="$style.line" data-poe2-change>
              <img v-if="c.icon" :src="c.icon" alt="" :class="$style.icon"><span v-else :class="$style.icon" />
              <span v-item-tip="tipOfKey(c.key, Math.abs(c.delta))" class="w-trunc" :style="{ color: colourOf(c.frame) }">{{ c.delta > 0 ? '+' : '−' }}{{ formatAmount(Math.abs(c.delta)) }} {{ c.name }}</span>
              <span class="w-num" :class="tone(c.chaos)">{{ c.chaos ? signed(toUnit(c.chaos)) : '—' }}</span>
            </div>
          </template>
          <div v-else class="w-dim text-xs">{{ nw.since.value ? 'Nothing changed.' : nw.points.value.length > 1 ? 'Shows once two syncs in a row cover the same items.' : 'Shows from the second sync on.' }}</div>
        </div>
        <div>
          <div v-if="recentSales.length" data-poe2-sold>
            <div :class="$style.sideHead"><span :class="$style.caps">Sold</span><span class="w-num text-xs w-dim">{{ sales.length }}</span></div>
            <div v-for="s in recentSales" :key="s.id" :class="$style.line" data-side-sale>
              <img v-if="s.icon" :src="s.icon" alt="" :class="$style.icon"><span v-else :class="$style.icon" />
              <span v-item-tip="saleTip(s)" class="w-trunc" :style="{ color: colourOf(s.frameType) }">{{ saleName(s) }}</span>
              <span class="w-num" :class="$style.gold">{{ fmt(s.price.amount) }} {{ saleUnit(s.price.currency) }}</span>
            </div>
            <button type="button" :class="$style.allSales" @click="emit('view', 'sales')">All sales ›</button>
          </div>
          <div :class="$style.where" data-poe2-where>
            <div :class="$style.sideHead"><span :class="$style.caps">Where it is</span></div>
            <button v-for="k in nw.ledger.value.kinds" :key="k.kind" type="button" :class="[$style.catRow, { [$style.catOn]: kind === k.kind }]"
              :aria-pressed="kind === k.kind" data-poe2-kind @click="kind = kind === k.kind ? null : k.kind">
              <span :class="$style.catName"><img v-if="k.icon" :src="k.icon" alt="" :class="$style.icon"><span v-else :class="$style.icon" />{{ k.kind }}</span><i :style="{ width: Math.max(2, k.chaos / (topKind || 1) * 100) + '%' }" /><b class="w-num">{{ amount(k.chaos) }}</b>
            </button>
            <div v-if="!nw.ledger.value.kinds.length" class="w-dim text-xs" data-poe2-where-none>Nothing with a poe.ninja price yet.</div>
          </div>
        </div>
        <div data-poe2-moves>
          <div :class="$style.sideHead"><span :class="$style.caps">Price moves today</span></div>
          <div v-for="m in moves" :key="m.key" :class="$style.line" data-poe2-move>
            <img v-if="m.icon" :src="m.icon" alt="" :class="$style.icon"><span v-else :class="$style.icon" />
            <span v-item-tip="tipOfKey(m.key)" class="w-trunc">{{ m.name }}</span>
            <span class="w-num" :class="tone(m.change)">{{ signedPct(m.change) }} ({{ signed(toUnit(m.valueChaos)) }})</span>
          </div>
          <div v-if="!moves.length" class="w-dim text-xs">No big moves today.</div>
        </div>
      </section>

      <!-- Tab labels: your public tabs, as filters. -->
      <section :class="$style.tabLine" data-poe2-tabs>
        <span :class="$style.caps">Tabs</span>
        <button type="button" :class="[$style.tabLabel, { [$style.tabOn]: !tabs.length }]" :aria-pressed="!tabs.length" @click="tabs = []">All tabs</button>
        <button v-for="t in nw.ledger.value.tabs" :key="t.name" type="button" :class="[$style.tabLabel, { [$style.tabOn]: tabs.includes(t.name) }]"
          :aria-pressed="tabs.includes(t.name)" :title="`${t.name}: public · ${amount(t.chaos)} ${unitWord}`" data-poe2-stash-tab @click="tabs = toggleTab(tabs, t.name)">
          <i class="fas fa-globe" :class="$style.pub" />{{ t.name }}<span :class="$style.tabCount">{{ t.count }}</span>
        </button>
      </section>
      <section :class="$style.chips">
        <WSearchField v-model="query" things="items" :class="$style.search" />
        <WChip v-if="changedCount" clickable :active="onlyChanged" title="Only the items you priced yourself or left out" @click="onlyChanged = !onlyChanged; onlyFalling = false">Changed {{ changedCount }}</WChip>
        <WChip v-if="selling.length" clickable :active="onlyFalling" :title="`Worth selling: ${SELL_RULE}`" data-poe2-falling @click="onlyFalling = !onlyFalling; onlyChanged = false">Falling {{ selling.length }}</WChip>
        <WChip v-if="kind" clickable active :title="`Only ${kind}. Click to show every kind`" @click="kind = null">{{ kind }} ×</WChip>
        <HideChip v-if="divine" :value="hideBelowOf(config)" :on="config.hideDivOn === true" :idle="floor.limiting === 'chaos'" title="Hide rows worth less in total. Scroll the number or click it to type"
          @on="config.hideDivOn = $event" @value="config.hideBelowDiv = $event" />
        <HideChip chaos :value="hideBelowChaosOf(config)" :on="config.hideChaosOn === true" :idle="floor.limiting === 'div'" title="Hide rows worth less in total. Scroll the number or click it to type"
          @on="config.hideChaosOn = $event" @value="config.hideBelowChaos = $event" />
      </section>
      <div :class="$style.scroll">
        <ItemTable :lines="tableLines" :total="nw.ledger.value.chaos" :units="config.tableUnits" :week="onlyFalling ? fallingWeek : null" :divine="divine" :changes="changes" :tab-names="tabNames"
          :filtered="onlyFalling || onlyChanged || !!kind || tabs.length > 0 || !!query.trim() || floor.minChaos > 0" :tip-of-line="ownTip"
          @units="config.tableUnits = $event" @clear="clearFilters" @price="nw.setPrice" @ignore="onIgnore" />
      </div>
    </template>

    <!-- What wasn't counted, as cues (pick A); the same cues as PoE 1's footer. -->
    <div :class="$style.cues" data-poe2-stash-note>
      <FootCue icon="fas fa-globe" :text="`${nw.ledger.value.tabs.length} public ${nw.ledger.value.tabs.length === 1 ? 'tab' : 'tabs'}`" tip="Only public tabs are read: the trade site never shows private ones. To count a tab, make it public in its tab settings." />
      <FootCue v-if="nw.ledger.value.unpriced" icon="fas fa-question-circle" :text="`${nw.ledger.value.unpriced} no price`" :tip="`No poe.ninja price. Click to ${showUnpriced ? 'hide them' : 'list them, to set your own'}`" clickable :on="showUnpriced" data-poe2-unpriced @click="showUnpriced = !showUnpriced" />
      <FootCue v-if="nw.ledger.value.ignored" icon="fas fa-ban" :text="`${nw.ledger.value.ignored} left out`" :tip="`Left out of the total by you. Click to ${showIgnored ? 'hide them' : 'list them'}`" clickable :on="showIgnored" @click="showIgnored = !showIgnored" />
      <FootCue v-if="unseen" icon="fas fa-eye-slash" :text="`${unseen} not seen`" :tip="rest" data-poe2-unseen />
      <FootCue v-else-if="rest" icon="fas fa-hourglass-half" :text="rest" :tip="rest" />
      <FootCue v-if="excludedNote" icon="fas fa-filter" :text="excludedNote" :tip="excludedNote" style="white-space: normal;" data-poe2-stash-excluded />
    </div>
  </div>
</template>

<script setup lang="ts">
// PoE 2 Net worth's stash (stash sync, experimental) as PoE 1's window (pick
// A, 2026-12-17): summary, chart | per hour, Since last sync, Sold, Where it
// is, Price moves, tab labels and PoE 1's item table, from your public tabs
// as the trade site lists them and the per-sync history (poe2-ledger.ts).
import { computed, onMounted, shallowRef, watch } from 'vue'
import { WButton, WChip, WEmpty, vItemTip } from '../ui'
import ReadProgress from './ReadProgress.vue'
import FootCue from './FootCue.vue'
import WSegmented from '../ui/WSegmented.vue'
import WSearchField from '../ui/WSearchField.vue'
import { formatAmount, formatSigned, nowMinute } from '../ui/format'
import { exaltChaos, toSmall } from '../ui/small-unit'
import type { ItemTipRef } from '../ui/tooltip/item-tip'
import Coin from './Coin.vue'
import HideChip from './HideChip.vue'
import ItemTable from './ItemTable.vue'
import LedgerChart from './LedgerChart.vue'
import { inRange, saleName, totals } from './sales'
import { useSaleLines } from './sale-lines'
import { saleTip } from './sale-tip'
import { rates as saleRates, sales, saleUnit } from './sales-store'
import { change24h, filterLines, priceMoves, sellMinChaos, toggleTab, worthSelling } from './ledger'
import { RATE_WINDOWS, rateTip, span } from './play-time'
import { splitLabels, useWidth } from './split-fit'
import type { RateWindow } from './play-time'
import { excludedLine, restLine, resumeLine, syncLine } from './poe2-stash'
import type { Poe2StashItem } from './poe2-stash'
import { loadPoe2Exclusions, poe2ExclusionLabels, poe2Stash } from './poe2-stash-store'
import { kindOf, lineKey } from './poe2-ledger'
import { saleOfItem } from './poe2-ledger-store'
import type { usePoe2Ledger } from './poe2-ledger-store'
import type { ValuedLine } from './valuation'
import { hideBelowChaosOf, hideBelowOf, valueFloor } from './widget'
import type { NetWorthWidget } from './widget'

const props = defineProps<{ divine: number | null, config: NetWorthWidget, nw: ReturnType<typeof usePoe2Ledger>, canSync?: boolean }>()
const emit = defineEmits<{ (e: 'view', v: 'sales' | 'listed'): void, (e: 'sync'): void }>()
const SELL_RULE = 'held 1 div or more, down today and over the week on poe.ninja'

const items = computed(() => poe2Stash.value?.items ?? [])
const running = computed(() => poe2Stash.value?.running === true)
const progress = computed(() => poe2Stash.value ? syncLine(poe2Stash.value) : '')
// Paused for its share of the allowance: a countdown, ticking only then.
const second = shallowRef(Date.now())
watch(() => running.value ? poe2Stash.value?.resumeAt ?? null : null, (at, _, onCleanup) => {
  if (at == null) return
  second.value = Date.now()
  const timer = setInterval(() => { second.value = Date.now() }, 1000)
  onCleanup(() => clearInterval(timer))
}, { immediate: true })
const resume = computed(() => poe2Stash.value ? resumeLine(poe2Stash.value, second.value) : '')
const rest = computed(() => poe2Stash.value && !running.value ? restLine(poe2Stash.value) : '')
const unseen = computed(() => running.value ? 0 : poe2Stash.value?.unseen ?? 0)
const excludedNote = computed(() => excludedLine(poe2Stash.value?.excluded, poe2ExclusionLabels.value))
onMounted(() => { loadPoe2Exclusions().catch(() => {}) })

// ---------- units ----------
const unitWord = computed(() => props.divine ? 'div' : exaltChaos.value ? 'ex' : 'chaos')
const toUnit = (chaos: number) => props.divine ? chaos / props.divine : toSmall(chaos)
const short = (d: number) => Math.abs(d) >= 100 ? formatAmount(d) : Math.abs(d) >= 1 ? d.toFixed(1) : d.toFixed(2)
const amount = (chaos: number) => short(toUnit(chaos))
const signed = (d: number) => formatSigned(d, x => x >= 100 ? formatAmount(x) : x >= 1 ? x.toFixed(1) : x.toFixed(2))
const signedPct = (c: number) => formatSigned(c, x => `${(x * 100).toFixed(1)}%`)
const tone = (n: number | null | undefined) => n == null || Math.abs(n) < 1e-9 ? '' : n > 0 ? 'w-up' : 'w-down'
const fmt = (n: number) => Number.isInteger(n) ? String(n) : n.toFixed(2).replace(/0+$/, '').replace(/\.$/, '')

function colourOf (frame: number) {
  switch (frame) {
    case 1: return 'var(--w-r-magic)'
    case 2: return 'var(--w-r-rare)'
    case 3: return 'var(--w-r-unique)'
    case 4: return 'var(--w-r-gem)'
    case 5: return 'var(--w-r-currency)'
    case 6: return 'var(--w-r-divination)'
    default: return 'var(--w-fg)'
  }
}

// ---------- tooltips: each line's own synced item ----------
const firstOf = (key: string): Poe2StashItem | undefined => props.nw.ledger.value.first.get(key)
function tipOfKey (key: string, count?: number): ItemTipRef {
  const i = firstOf(key)
  if (!i) return { name: key }
  const t = saleTip(saleOfItem(i))
  return count ? { ...t, count } : t
}
const ownTip = (l: ValuedLine): ItemTipRef | null => { const i = firstOf(l.key); return i ? saleTip(saleOfItem(i)) : null }

// ---------- summary ----------
const startToday = computed(() => { const d = new Date(Math.max(nowMinute.value, Date.now())); d.setHours(0, 0, 0, 0); return d.getTime() })
// Since the last sync before today (or today's first, on a first day).
const today = computed(() => {
  const gain = props.nw.gainSince(startToday.value)
  return gain == null ? null : toUnit(gain)
})
// Sales you left out stay out, as on the dock card and in the Sales view.
const { isOut } = useSaleLines()
const soldToday = computed(() => totals(inRange(sales.value, 'today', Math.max(nowMinute.value, Date.now())).filter(s => !isOut(s)), saleRates.value))
// Items with a price note (the Listed view), at poe.ninja's price.
const priced = computed(() => {
  const lines = new Map(props.nw.ledger.value.lines.map(l => [l.key, l]))
  let chaos = 0
  let count = 0
  for (const i of items.value) {
    if (!i.ask) continue
    count++
    const l = lines.get(lineKey(i))
    if (l && !l.state) chaos += l.unitChaos * Math.max(1, i.stack)
  }
  return { count, chaos }
})

// ---------- per hour (PoE 1's box, pick A) ----------
const WINDOW_OPTIONS = [...RATE_WINDOWS.map(w => ({ value: w.id, label: w.label })), { value: 'today', label: 'today' }]
// A saved window this build doesn't know reads as 1h (as PoE 1's does).
const rateWindow = computed<RateWindow>(() => { const w = props.config.rateWindow; return w && w in props.nw.rates.value ? w : '1h' })
const setWindow = (w: RateWindow) => { props.config.rateWindow = w }
const rate = computed(() => props.nw.rates.value[rateWindow.value])
const rateNow = computed(() => rate.value.perHour == null ? null : toUnit(rate.value.perHour))
const rateTipText = computed(() => rateTip(rateWindow.value, rate.value, props.nw.rates.value.fromLog, c => `${amount(c)} ${unitWord.value}`, props.nw.rates.value.withHub, props.nw.rates.value.withOff) +
  '\nPoE 2 reads your stash at each sync (at most hourly), so the rate moves when a sync lands.')
// Price moves in the same window; none worth showing: no row.
const movedNow = computed(() => {
  const chaos = props.nw.movesIn(props.divine ? 'div' : exaltChaos.value ? 'ex' : 'chaos')[rateWindow.value].chaos
  const d = toUnit(chaos)
  return Math.abs(d) >= 0.01 ? d : null
})
const movedTip = computed(() => `Price changes on items you already had${props.divine ? ', against divines' : ''}. Not part of Per hour, Today or Since last sync`)
const splitParts = computed(() => {
  const r = rate.value
  return [
    { id: 'map', label: 'Maps', short: 'Maps', ms: r.mapMs },
    { id: 'other', label: 'Other areas (campaign, bosses)', short: 'Other', ms: r.otherMs },
    { id: 'hub', label: 'Hideout and town', short: 'Hideout', ms: r.hubMs },
    { id: 'off', label: 'Closed or AFK', short: 'Off', ms: r.offMs }
  ].filter(x => x.ms >= 60_000)
})
const splitTotal = computed(() => splitParts.value.reduce((s, x) => s + x.ms, 0))
const splitEl = shallowRef<HTMLElement | null>(null)
const splitWidth = useWidth(splitEl)
const splitText = computed(() => splitLabels(splitParts.value, splitWidth.value, span))

// ---------- sold, moves, where ----------
const recentSales = computed(() => [...sales.value].sort((a, b) => b.at - a.at).slice(0, 4))
const chartSales = computed(() => sales.value.map(s => ({ at: s.at, text: saleName(s), tip: saleTip(s), icon: s.icon, price: `${fmt(s.price.amount)} ${saleUnit(s.price.currency)}` })))
const changes = computed(() => new Map(props.nw.ledger.value.lines.map(l => [l.key, l.mine ? null : change24h(l.graph)])))
// The divine is the unit: its own move isn't one.
const moves = computed(() => priceMoves(props.nw.ledger.value.lines.filter(l => !l.state && !(props.divine && l.name === 'Divine Orb')), k => changes.value.get(k) ?? null, 5)
  .filter(m => Math.abs(toUnit(m.valueChaos)) >= 0.01))
const topKind = computed(() => props.nw.ledger.value.kinds[0]?.chaos ?? 0)
const kind = shallowRef<string | null>(null)

// ---------- table ----------
const tabs = shallowRef<string[]>([])
const query = shallowRef('')
const onlyChanged = shallowRef(false)
const onlyFalling = shallowRef(false)
const showUnpriced = shallowRef(false)
const showIgnored = shallowRef(false)
const tabNames = computed(() => new Map(props.nw.ledger.value.tabs.map(t => [t.name, t.name])))
const floor = computed(() => valueFloor(props.config, props.divine))
const selling = computed(() => worthSelling(props.nw.ledger.value.lines, sellMinChaos(props.divine)))
const fallingWeek = computed(() => new Map(selling.value.map(x => [x.key, x.d7])))
watch(() => selling.value.length, (n) => { if (!n) onlyFalling.value = false })
const changedCount = computed(() => props.nw.ledger.value.lines.filter(l => l.mine || l.state === 'ignored').length)
const tableLines = computed(() => {
  const all = props.nw.ledger.value.lines
  if (onlyChanged.value) return all.filter(l => l.mine || l.state === 'ignored')
  if (onlyFalling.value) { const keys = new Set(selling.value.map(x => x.key)); return all.filter(l => keys.has(l.key)) }
  const ofKind = (l: ValuedLine) => { if (!kind.value) return true; const i = firstOf(l.key); return !!i && kindOf(i) === kind.value }
  const f = { cat: 'all' as const, tabs: tabs.value, query: query.value, minChaos: floor.value.minChaos }
  const shown = filterLines(all.filter(l => !l.state && ofKind(l)), f)
  const extra = all.filter(l => (showUnpriced.value && l.state === 'unpriced') || (showIgnored.value && l.state === 'ignored'))
  return [...shown, ...filterLines(extra, { ...f, minChaos: 0 })]
})
function onIgnore (key: string, _name: string, on: boolean) { props.nw.setIgnored(key, on) }
function clearFilters () {
  tabs.value = []
  query.value = ''
  kind.value = null
  onlyChanged.value = false
  onlyFalling.value = false
  props.config.hideDivOn = false
  props.config.hideChaosOn = false
}
</script>

<style module>
.body { display: flex; flex-direction: column; min-height: 0; }
.caps { font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); color: var(--w-dim); }
.summary { display: flex; align-items: center; gap: var(--w-s3); padding: 6px var(--w-pad); border-bottom: 1px solid var(--w-line); flex-wrap: wrap; font-size: var(--w-fs-sm); }
.total { font-size: calc(20px * var(--w-text-scale, 1)); color: var(--w-fg); line-height: 1.1; }
.gold { color: var(--w-gold); cursor: pointer; white-space: nowrap; }
.pub { color: var(--w-up); margin-right: 4px; font-size: 0.85em; }
.halves { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr); gap: var(--w-s2); padding: var(--w-s2) var(--w-pad); border-bottom: 1px solid var(--w-line); align-items: stretch; }
.box { display: flex; flex-direction: column; gap: 6px; min-width: 0; padding: var(--w-s2); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.boxHead { display: flex; justify-content: space-between; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.wait { flex: 1; display: grid; place-items: center; text-align: center; min-height: 60px; }
.tiles { display: grid; grid-template-columns: 1.3fr repeat(3, minmax(0, 1fr)); gap: var(--w-s3); }
.tiles > div { display: flex; flex-direction: column; justify-content: space-between; gap: 1px; min-width: 0; }
.tiles > div > :first-child { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.tiles b { font-weight: 500; }
.moved { display: flex; justify-content: space-between; gap: var(--w-s2); font-size: var(--w-fs-sm); color: var(--w-dim); }
.bigRate { display: block; white-space: nowrap; font-size: calc(18px * var(--w-text-scale, 1)); font-weight: 500; line-height: 1.15; }
.split { display: flex; height: 17px; border: 1px solid var(--w-line); border-radius: 2px; overflow: hidden; }
.split > span { flex-basis: 0; min-width: 0; display: flex; align-items: center; justify-content: center; overflow: hidden; }
.segText { padding: 0 4px; font-size: var(--w-fs-xs); line-height: 1; font-weight: 600; color: rgba(0, 0, 0, .82); white-space: nowrap; pointer-events: none; }
.map { background: var(--w-up); }
.other { background: var(--w-info); }
.hub { background: var(--w-gold); }
.off { background: color-mix(in srgb, var(--w-fg) 22%, transparent); }
.off .segText { color: var(--w-fg); }
.cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.25fr); border-bottom: 1px solid var(--w-line); }
.cols > div { padding: var(--w-s2) var(--w-pad); min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.cols > div + div { border-left: 1px solid var(--w-line); }
.sideHead { display: flex; justify-content: space-between; align-items: baseline; gap: var(--w-s2); margin-bottom: 4px; }
.where:not(:first-child) { margin-top: var(--w-s2); }
.line { display: grid; grid-template-columns: 16px minmax(0, 1fr) auto; gap: 6px; align-items: center; font-size: var(--w-fs-sm); min-height: 20px; }
.line > :last-child { white-space: nowrap; }
.icon { width: 16px; height: 16px; object-fit: contain; flex: none; }
.allSales { margin-top: 2px; padding: 0 0 0 22px; color: var(--w-dim); font-size: var(--w-fs-xs); text-align: left; cursor: pointer; }
.catRow { display: grid; grid-template-columns: 8em minmax(0, 1fr) 3.6em; gap: 6px; align-items: center; width: 100%; padding: 2px 4px; font-size: var(--w-fs-sm); color: var(--w-fg); text-align: left; border-radius: var(--w-r-sm); cursor: pointer; }
.catRow i { display: block; height: 8px; min-width: 2px; background: linear-gradient(90deg, color-mix(in srgb, var(--w-gold) 50%, transparent), var(--w-gold)); }
.catRow b { text-align: right; font-weight: 500; }
.catOn { background: var(--w-panel-3); box-shadow: inset 2px 0 var(--w-gold); }
.catName { display: inline-flex; align-items: center; gap: 6px; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.tabLine { display: flex; align-items: center; gap: var(--w-s2); padding: 4px var(--w-pad); border-bottom: 1px solid var(--w-line); font-size: var(--w-fs-sm); flex-wrap: wrap; }
.tabLabel { display: inline-flex; align-items: baseline; gap: 5px; padding: 2px 8px; font-size: var(--w-fs-xs); color: var(--w-dim); background: var(--w-panel-2); border: 1px solid var(--w-line); border-top: 3px solid var(--w-line); border-radius: var(--w-r-sm) var(--w-r-sm) 0 0; cursor: pointer; white-space: nowrap; }
.tabOn { color: var(--w-fg); background: var(--w-panel-3); box-shadow: 0 0 0 1px var(--w-gold); }
.tabCount { font-family: var(--w-num); color: var(--w-faint); }
.chips { display: flex; gap: var(--w-s1); padding: 6px var(--w-pad); flex-wrap: wrap; align-items: center; border-bottom: 1px solid var(--w-line); }
.search { flex: 1 1 10rem; min-width: 8rem; }
.scroll { max-height: 320px; overflow-y: auto; overscroll-behavior: contain; }
.cues { display: flex; flex-wrap: wrap; align-items: center; gap: 4px var(--w-s3); padding: 6px var(--w-pad); border-top: 1px solid var(--w-line); }
</style>
