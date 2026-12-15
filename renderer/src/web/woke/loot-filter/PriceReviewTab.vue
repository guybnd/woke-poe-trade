<template>
  <div :class="$style.wrap" class="w-scroll" tabindex="-1" data-price-review @keydown.ctrl.z.exact.prevent.stop="undo">
    <div :class="$style.head">
      <span class="text-sm">Price moves</span>
      <WSegmented :model-value="mode" :options="MODES" data-goto-spot="price-review" @update:model-value="setMode" />
      <span class="grow" />
      <span class="w-dim text-xs w-num">
        <template v-if="updatedAt">prices from {{ agoPhrase(updatedAt) }}</template>
        <template v-else>waiting for prices</template>
      </span>
    </div>

    <div v-if="mode === 'off'" :class="$style.note" class="text-sm w-dim">
      Automatic: when poe.ninja's price moves an item to another step on the Loot tab, it moves by itself once the price has held past the step's line for a day.
      Review shows each move here first, to Apply, Keep or ask about tomorrow. Review drops only lets rises move by themselves.
    </div>

    <template v-else>
      <div :class="$style.bar">
        <input type="checkbox" :class="$style.check" :checked="picks.all.value" :indeterminate="picks.some.value" :disabled="!shown.length" aria-label="Tick every move shown" title="Tick all or none" @change="picks.allOrNone">
        <span class="text-sm"><b>{{ waiting.length ? countOf(waiting.length, 'item') : 'Nothing' }}</b> {{ waiting.length ? 'would move' : 'waiting' }}<template v-if="picks.picked.value.length"> · <b>{{ picks.picked.value.length }}</b> ticked</template></span>
        <button v-if="shown.length" type="button" :class="$style.select" class="w-focusable text-xs" aria-haspopup="menu" title="Tick a whole list at once" data-price-review-select @click="selectMenu">Select <i class="fas fa-caret-down" /></button>
        <WInfo v-if="shown.length" text="[[Shift + Click]] a box to tick or untick every row between it and the last one you clicked. Rows with a doubtful price start unticked. Right-click a ticked row to keep the ticked ones or ask about them tomorrow." />
        <span class="grow" />
        <WButton v-if="canUndo" size="sm" variant="ghost" icon="fas fa-undo" title="Undo your last answer (Ctrl + Z)" data-price-review-undo @click="undo">Undo</WButton>
        <WButton v-if="shown.length" size="sm" variant="primary" :disabled="!picks.picked.value.length" title="Move the ticked items to today's price" data-price-review-apply-picked @click="answer(picks.picked.value, 'apply')">Apply {{ picks.picked.value.length || '' }}</WButton>
        <!-- More than CATCH_UP_AT waiting: the safe rises in one go, on the bar (the card under it slid beneath the sticky bar). -->
        <WButton v-if="mode === 'all' && waiting.length > CATCH_UP_AT && safeUp.length" size="sm" variant="primary" :title="catchTitle" data-price-review-catch-up data-price-review-catch-up-apply @click="answer(safeUp, 'apply')">Catch up: {{ safeUp.length }}</WButton>
      </div>

      <div v-if="cats.length > 1" :class="$style.chips">
        <WChip clickable :active="cat == null" @click="cat = null">All {{ waiting.length }}</WChip>
        <WChip v-for="c in cats" :key="c.id" clickable :active="cat === c.id" :data-price-review-cat="c.id" @click="cat = cat === c.id ? null : c.id">{{ c.name }} {{ c.n }}</WChip>
      </div>

      <div v-if="!waiting.length" :class="$style.note" class="text-sm w-dim">
        No price moves are waiting. A price that would change the step an item shows at shows up here, and the item stays where it is until you answer.
      </div>

      <template v-for="g in groups" :key="g.id">
        <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="isOpen(g.id)" :data-price-review-fold="g.id" @click="toggle(g.id)" @keydown.enter.prevent="toggle(g.id)" @keydown.space.prevent="toggle(g.id)">
          <i class="fas text-xs w-dim" :class="isOpen(g.id) ? 'fa-chevron-down' : 'fa-chevron-right'" />
          <span>{{ g.label }}</span>
          <span class="text-xs w-dim">{{ g.rows.length }} · {{ g.hint }}</span>
          <span class="grow" />
          <button v-if="g.id === 'up'" type="button" :class="$style.link" class="w-focusable text-xs" title="Move every item in this list to today's price" @click.stop="answer(g.rows, 'apply')">Apply these</button>
          <button v-else type="button" :class="$style.link" class="w-focusable text-xs" title="Keep every item in this list where it is" @click.stop="answer(g.rows, 'keep')">Keep these</button>
        </div>
        <template v-if="isOpen(g.id)">
          <div v-for="m in g.rows" :key="m.key" :class="[$style.move, { [$style.sel]: picks.isPicked(m) }]" data-price-review-row @contextmenu.prevent="menu($event, m)">
            <input type="checkbox" :class="$style.check" :checked="picks.isPicked(m)" :aria-label="`Tick ${m.name}`" @click="picks.click($event, shown.indexOf(m))">
            <WItemRow :item="tip(m)" :class="$style.moveItem">
              <span :class="$style.nameCol">
                <span class="text-sm w-trunc">{{ m.name }}</span>
                <span v-if="g.id === 'second'" class="text-xs w-trunc" :class="$style.why" data-price-review-why>{{ whyText(m) }}</span>
                <span v-else class="text-xs w-faint w-trunc">{{ catName(m.cat) }}</span>
              </span>
            </WItemRow>
            <span :class="$style.acts">
              <button type="button" class="w-icon-btn" :title="`Ask about ${m.name} again tomorrow, with the newer price`" :aria-label="`Ask about ${m.name} tomorrow`" data-price-review-later @click="answer([m], 'snooze')"><i class="fas fa-clock" /></button>
              <button type="button" class="w-icon-btn" :title="`Keep ${m.name} at ${stepName(m.from)}. It asks again if the price moves it to yet another step.`" :aria-label="`Keep ${m.name}`" data-price-review-keep @click="answer([m], 'keep')"><i class="fas fa-lock" /></button>
              <button type="button" class="w-icon-btn" :class="$style.apply" :title="`Move ${m.name} to ${stepName(m.to)}`" :aria-label="`Apply ${m.name}`" data-price-review-apply @click="answer([m], 'apply')"><i class="fas fa-check" /></button>
            </span>
            <!-- Line 2 on a fixed grid, so every row's labels, prices, change and week line up (Guy's picks row=B, label=A, change=A, trend=A). -->
            <span :class="$style.line2">
              <span :class="$style.steps" data-price-review-steps>
                <StepTag :step="m.from" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
                <span class="w-faint">→</span>
                <StepTag :step="m.to" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
                <!-- Hover: the full drop labels, as they drop in game. -->
                <span :class="$style.full" data-price-review-full>
                  <StepLabel :step="m.from" :name="m.name" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
                  <span class="w-faint">→</span>
                  <StepLabel :step="m.to" :name="m.name" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
                </span>
              </span>
              <span class="w-num text-sm" :class="$style.old" data-price-review-old>{{ priceText(m.ref) }}</span>
              <span class="w-faint text-xs" :class="$style.arrow">→</span>
              <span class="w-num text-sm" :class="[$style.new, m.live > m.ref ? $style.up : $style.down]" data-price-review-new>{{ priceText(m.live) }}</span>
              <span class="w-num text-xs" :class="[$style.pct, m.live > m.ref ? $style.pctUp : $style.pctDown]" :title="`${pctText(m)} on the price it counts at`" data-price-review-change>{{ changeText(m) }}</span>
              <svg v-if="trust(m).week.length" :class="$style.spark" viewBox="0 0 64 18" :aria-label="`${m.name}: poe.ninja's last 7 days`" data-price-review-week><title>{{ weekTitle(m) }}</title><polyline :points="sparkPoints(trust(m).week)" fill="none" :stroke="trendUp(m) ? 'var(--w-up)' : 'var(--w-down)'" stroke-width="1.5" /></svg>
              <span v-else class="text-xs" :class="$style.noWeek" title="poe.ninja has no 7-day line for it yet: a doubt sign of its own" data-price-review-no-week>no week</span>
              <span v-if="trust(m).doubt && g.id !== 'second'" :class="$style.doubt" class="text-xs" :title="doubtTitle(trust(m).doubt!)" data-price-review-doubt>{{ doubtLabel(trust(m).doubt!) }}</span>
            </span>
          </div>
        </template>
      </template>

      <template v-if="snoozed.length">
        <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="isOpen('later')" data-price-review-fold="later" @click="toggle('later')" @keydown.enter.prevent="toggle('later')" @keydown.space.prevent="toggle('later')">
          <i class="fas text-xs w-dim" :class="isOpen('later') ? 'fa-chevron-down' : 'fa-chevron-right'" />
          <span>Asking again later</span>
          <span class="text-xs w-dim">{{ snoozed.length }}</span>
        </div>
        <template v-if="isOpen('later')">
          <div v-for="m in snoozed" :key="m.key" :class="$style.row" data-price-review-snoozed>
            <span :class="$style.check" />
            <WItemRow :item="tip(m)" :class="$style.item"><span :class="$style.nameCol"><span class="text-sm w-trunc">{{ m.name }}</span><span class="text-xs w-faint w-trunc">{{ catName(m.cat) }}</span></span></WItemRow>
            <span class="w-num text-sm" :class="$style.price">{{ priceText(m.ref) }} <span class="w-faint">· now</span> {{ priceText(m.live) }}</span>
            <span class="text-xs w-dim">asks again {{ untilText(m.snoozed!) }}</span>
            <span class="grow" />
            <WButton size="sm" variant="ghost" :title="`Ask about ${m.name} now`" @click="answer([m], 'unkeep')">Ask now</WButton>
          </div>
        </template>
      </template>

      <template v-if="kept.length">
        <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="isOpen('kept')" data-price-review-fold="kept" @click="toggle('kept')" @keydown.enter.prevent="toggle('kept')" @keydown.space.prevent="toggle('kept')">
          <i class="fas text-xs w-dim" :class="isOpen('kept') ? 'fa-chevron-down' : 'fa-chevron-right'" />
          <span>Kept by you</span>
          <span class="text-xs w-dim">{{ kept.length }}<template v-if="driftCount"> · {{ driftCount }} far from the market</template></span>
        </div>
        <template v-if="isOpen('kept')">
          <div v-for="m in kept" :key="m.key" :class="$style.row" data-price-review-kept>
            <span :class="$style.check" />
            <WItemRow :item="tip(m)" :class="$style.item">
              <span :class="$style.nameCol">
                <span class="text-sm w-trunc">{{ m.name }}</span>
                <span class="text-xs w-faint w-trunc">kept<template v-if="m.keptAt != null"> {{ daysAgo(m.keptAt) }}</template> at {{ priceText(m.ref) }} · market now {{ priceText(m.live) }}</span>
              </span>
            </WItemRow>
            <span v-item-tip="tip(m)" :class="$style.looks"><StepLabel :step="m.from" :name="m.name" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" /></span>
            <span v-if="keptDrift(m) != null" :class="$style.doubt" class="text-xs" :title="`Still shows as ${stepName(m.from)}, priced at ${driftText(keptDrift(m)!)}. Let it move to follow the market.`" data-price-review-drift>{{ stepName(m.from) }} at {{ driftText(keptDrift(m)!) }}</span>
            <span class="grow" />
            <WButton size="sm" variant="ghost" icon="fas fa-unlock" :title="`Ask about ${m.name} again`" @click="answer([m], 'unkeep')">Let it move</WButton>
          </div>
        </template>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, h, reactive, ref, useCssModule } from 'vue'
import type { FunctionalComponent } from 'vue'
import { WButton, WChip, WInfo, WItemRow, WSegmented, agoPhrase, openMenu, vItemTip } from '../ui'
import { usePoeninja } from '@/web/background/Prices'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { PriceReview, ReviewAnswer } from './step-hold'
import { ALL_CATEGORIES, currencyFullLook } from './currency-weights'
import { CSTEP_NAMES } from './currency-settings'
import type { CStep, CurrencySettings } from './currency-settings'
import type { FilterCondition } from './parse'
import { lootDivine, lootPriceDiv } from './loot-game'
import { exaltRateRaw } from '../ui/small-unit'
import { lootTipRef } from './base-tip'
import { usePicks } from './picks'
import LabelPreview from './LabelPreview.vue'
import { DEFAULT_BG, DEFAULT_TEXT } from './edits'
import { cssColour } from './label-style'
import { CATCH_UP_AT, byJump, byWorth, changeText, daysAgo, doubtLabel, doubtTitle, driftText, isUp, keptDrift, moveTrust, movePct, ninjaRowOf, rowDoubt, sparkPoints } from './price-review'
import { bigJump } from './step-hold'
import type { MoveTrust, NinjaFind } from './price-review'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget }>()

const MODES = [
  { value: 'off', label: 'Automatic', title: 'Prices move items by themselves (sticky steps)', attrs: { 'data-price-review-mode': 'off' } },
  { value: 'drops', label: 'Review drops', title: 'Rises move by themselves; drops wait here for you', attrs: { 'data-price-review-mode': 'drops' } },
  { value: 'all', label: 'Review all', title: 'Every move waits here for Apply, Keep or Tomorrow', attrs: { 'data-price-review-mode': 'all' } }
]
const mode = computed(() => props.config.presets.currency.review === 'drops' ? 'drops' : props.config.presets.currency.review === true ? 'all' : 'off')
function setMode (v: string) {
  if (v === 'all') props.config.presets.currency.review = true
  else if (v === 'drops') props.config.presets.currency.review = 'drops'
  else delete props.config.presets.currency.review
}
const updatedAt = computed(() => props.store.prices.updatedAt?.value ?? null)

// What poe.ninja says about each move: its week, and whether to doubt it.
const ninja = usePoeninja()
const find: NinjaFind = (ns, name) => { try { return ninja.findPriceByName(ns, name) } catch { return null } }
// Read once per item and price; reading updatedAt starts a fresh cache
// whenever poe.ninja's prices change.
const trustCache = computed(() => ninja.updatedAt.value != null ? new Map<string, MoveTrust>() : new Map<string, MoveTrust>())
function trust (m: PriceReview): MoveTrust {
  const cache = trustCache.value
  const id = `${m.key}|${m.live}`
  let t = cache.get(id)
  if (!t) { t = moveTrust(m, find); cache.set(id, t) }
  return t
}

const waiting = computed(() => props.store.priceReview.value.filter(m => !m.kept && m.snoozed == null))
const kept = computed(() => props.store.priceReview.value.filter(m => m.kept).sort(byWorth))
const snoozed = computed(() => props.store.priceReview.value.filter(m => !m.kept && m.snoozed != null).sort(byWorth))
const allUp = computed(() => waiting.value.filter(isUp))
// Needs a second look (Guy's pick, 2026-12-15): a 10x jump, few listings or
// a fake-price sign. Never ticked by default, never in Catch up.
const isDoubt = (m: PriceReview) => m.doubt === true || trust(m).doubt != null
const safeUp = computed(() => allUp.value.filter(m => !isDoubt(m)))
const driftCount = computed(() => kept.value.filter(m => keptDrift(m) != null).length)

// Section chips: narrow the list to one section.
const cat = ref<string | null>(null)
const cats = computed(() => {
  const n = new Map<string, number>()
  for (const m of waiting.value) n.set(m.cat, (n.get(m.cat) ?? 0) + 1)
  return [...n].map(([id, count]) => ({ id, name: catName(id), n: count })).sort((a, b) => b.n - a.n)
})
const inCat = computed(() => cat.value == null || !cats.value.some(c => c.id === cat.value) ? waiting.value : waiting.value.filter(m => m.cat === cat.value))

// Needs a second look first, then Going up, then Going down (a drop can
// hide an item: the one to read), each by steps jumped, then price (Guy's
// pick group=A).
const groups = computed(() => {
  const second = inCat.value.filter(isDoubt).sort(byJump)
  const sure = inCat.value.filter(m => !isDoubt(m))
  const up = sure.filter(isUp).sort(byJump)
  const down = sure.filter(m => !isUp(m)).sort(byJump)
  return [
    ...(second.length ? [{ id: 'second', label: 'Needs a second look', hint: 'few listings or a big jump: never moves by itself', rows: second }] : []),
    ...(up.length ? [{ id: 'up', label: 'Going up', hint: 'biggest step change first', rows: up }] : []),
    ...(down.length ? [{ id: 'down', label: 'Going down', hint: 'read these: a drop can hide an item', rows: down }] : [])
  ]
})
const folds = reactive<Record<string, boolean>>({ second: true, up: true, down: true, later: false, kept: true })
const isOpen = (id: string) => folds[id] !== false
const toggle = (id: string) => { folds[id] = !isOpen(id) }
// The rows on screen, in order: what ticks and Shift + Click count over.
const shown = computed(() => groups.value.flatMap(g => isOpen(g.id) ? g.rows : []))
const picks = usePicks(() => shown.value, m => m.key, m => !isDoubt(m))

function answer (list: readonly PriceReview[], how: ReviewAnswer) {
  if (!list.length) return
  picks.forget([...list])
  props.store.answerPrices(list.map(m => ({ key: m.key, live: m.live })), how)
}
const canUndo = computed(() => props.store.priceUndo.value.length > 0)
function undo () { props.store.undoPrices() }

// A row's menu: its own answers, and with two or more ticked, the same for
// every ticked row (bulk Tomorrow and Keep left the bar, pick head=A).
function menu (e: MouseEvent, m: PriceReview) {
  const ticked = picks.picked.value
  openMenu(e, [
    { label: `Apply: ${stepName(m.to)} at ${priceText(m.live)}`, icon: 'fas fa-check', action: () => { answer([m], 'apply') } },
    { label: `Keep it at ${stepName(m.from)}`, icon: 'fas fa-lock', action: () => { answer([m], 'keep') } },
    { label: 'Ask me tomorrow', icon: 'fas fa-clock', action: () => { answer([m], 'snooze') } },
    ...(ticked.length > 1
      ? [
          { separator: true as const, heading: `${ticked.length} ticked` },
          { label: `Apply ${ticked.length}`, icon: 'fas fa-check', action: () => { answer(ticked, 'apply') } },
          { label: `Keep ${ticked.length} where they are`, icon: 'fas fa-lock', action: () => { answer(ticked, 'keep') } },
          { label: `Ask about ${ticked.length} tomorrow`, icon: 'fas fa-clock', action: () => { answer(ticked, 'snooze') } }
        ]
      : [])
  ])
}

// Select ▾: tick a whole list (pick head=A), counted over the rows on screen.
function selectMenu (e: MouseEvent) {
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  const n = (want: (m: PriceReview) => boolean) => shown.value.filter(want).length
  const lists: Array<[string, string, (m: PriceReview) => boolean]> = [
    ['Going up', 'fas fa-arrow-up', m => !isDoubt(m) && isUp(m)],
    ['Going down', 'fas fa-arrow-down', m => !isDoubt(m) && !isUp(m)],
    ['Needs a second look', 'fas fa-search', isDoubt]
  ]
  openMenu({ x: r.left, y: r.bottom, from: el }, [
    { label: `All · ${shown.value.length}`, icon: 'fas fa-check-double', action: () => { picks.where(() => true) } },
    { label: 'None', icon: 'far fa-square', action: () => { picks.where(() => false) } },
    ...lists.filter(([, , want]) => n(want)).map(([label, icon, want]) => ({ label: `${label} · ${n(want)}`, icon, action: () => { picks.where(want) } }))
  ])
}
const catchTitle = computed(() => `${waiting.value.length} prices moved since your filter last followed them. Rises only make items show bigger, so the ${countOf(safeUp.value.length, 'safe rise')} can go at once${allUp.value.length > safeUp.value.length ? `; the ${allUp.value.length - safeUp.value.length} with a doubtful price stay for you` : ''}. Drops wait for you to read.`)

// One tooltip per row, made once per build rather than on every tick.
const tips = computed(() => {
  const breakdown = props.store.prices.breakdown.value
  const min = props.config.safetyNet.minChaos
  return new Map(props.store.priceReview.value.map(m => [m.key, m.item ? lootTipRef(m.item, breakdown, min) : { name: m.name }]))
})
const tip = (m: PriceReview) => tips.value.get(m.key) ?? { name: m.name }
const catName = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.name ?? id
const stepName = (s: number) => CSTEP_NAMES[s] ?? 'Hidden'
// Each price in its own unit: divines once it's worth one, with the live rate
// (Guy's pick unit=A).
const divine = computed(() => lootDivine(props.store.prices.divine?.value, exaltRateRaw.value))
const priceText = (v: number) => lootPriceDiv(v, divine.value)
const countOf = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`
// Where a doubtful price came from: "1.2 ex → poe.ninja · 3 listings".
function whyText (m: PriceReview): string {
  let row = null
  try { row = ninjaRowOf(m, find) } catch {}
  const d = trust(m).doubt
  const why = rowDoubt(row) ?? (bigJump(m) ? `×${jumpTimes(m)} jump` : d ? doubtLabel(d) : 'price moved')
  return `${priceText(m.ref)} → poe.ninja · ${why}`
}
const jumpTimes = (m: PriceReview) => Math.round(m.live >= m.ref ? m.live / m.ref : m.ref / m.live).toLocaleString()
const pctText = (m: PriceReview) => { const p = movePct(m); return `${p > 0 ? '+' : ''}${p}%` }
function weekTitle (m: PriceReview) {
  const t = trust(m)
  const w = t.week
  return `poe.ninja, last 7 days${t.weekOf ? ` of ${t.weekOf}, its top unique` : ''}: ${priceText(w[0])} to ${priceText(w[w.length - 1])}`
}
// The line's colour is the week's own way (a top unique's week can differ).
const trendUp = (m: PriceReview) => { const w = trust(m).week; return w[w.length - 1] >= w[0] }
function untilText (at: number) {
  return new Date(at).toLocaleString('en-US', { weekday: 'short', hour: 'numeric', minute: '2-digit' })
}

// A step as a small label in its real drop look, named by the step (Small,
// Normal, Decent, Big, Tink), not the item: the same width on every row
// (Guy's pick label=A, 2026-12-15). Hidden: a plain word in the same box.
const style = useCssModule()
const StepTag: FunctionalComponent<{ step: number, cat: string, c: CurrencySettings, conds?: readonly FilterCondition[] }> = (p) => {
  if (!(p.step > 0)) return h('span', { 'class': [style.tag, style.tagHidden], 'data-price-review-step': 'Hidden' }, 'Hidden')
  const look = currencyFullLook(p.step as CStep, p.cat, p.c, { conds: p.conds })
  return h('span', {
    'class': style.tag,
    'data-price-review-step': stepName(p.step),
    'style': { color: cssColour(look.text ?? DEFAULT_TEXT), background: cssColour(look.background ?? DEFAULT_BG), borderColor: look.border ? cssColour(look.border) : 'transparent' }
  }, stepName(p.step))
}

// The drop label of a step, the way the filter draws it (Hidden: a plain
// word). Drawn at 70%, but never under the app's smallest text (11px, the
// game's 18 at full size: LabelPreview's sizing).
const StepLabel: FunctionalComponent<{ step: number, name: string, cat: string, c: CurrencySettings, conds?: readonly FilterCondition[] }> = (p) => {
  if (!(p.step > 0)) return h('span', { class: 'text-xs w-dim', title: 'Hidden at this step' }, 'Hidden')
  const look = currencyFullLook(p.step as CStep, p.cat, p.c, { conds: p.conds })
  const px = 11 + ((look.fontSize ?? 32) - 18) * 0.28
  return h(LabelPreview, { text: p.name, actions: [], styleOverride: look, visibility: 'Show', extras: false, scale: Math.max(0.7, 11.05 / px) })
}
</script>

<style module>
.wrap {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px 0 10px;
  display: flex;
  flex-direction: column;
  outline: none;
}
.head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 4px var(--w-pad) 8px;
  border-bottom: 1px solid var(--w-line-soft);
}
.bar {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 10px;
  padding: 6px var(--w-pad);
  background: var(--w-panel-3);
  border-bottom: 1px solid var(--w-line-strong);
}
.link {
  background: none;
  border: 0;
  padding: 0;
  color: var(--w-accent);
  cursor: pointer;
  text-align: left;
}
.link:hover { text-decoration: underline; }
.select {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 1px 8px;
  border: 1px solid var(--w-line-strong);
  border-radius: 2px;
  background: none;
  color: var(--w-accent);
  cursor: pointer;
  white-space: nowrap;
}
.select:hover { border-color: var(--w-accent); }
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.note { padding: 8px var(--w-pad); }
.fold {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 5px var(--w-pad);
  background: var(--w-panel-2);
  border-bottom: 1px solid var(--w-line-soft);
  cursor: pointer;
  user-select: none;
}
.row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 3px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
/* A waiting move: two lines (Guy's pick row=B). Line 1: tick, 30px art,
   name and section, the row's buttons. Line 2 under the name on fixed
   columns, so labels, prices, change and week line up row to row. */
.move {
  position: relative;
  display: grid;
  grid-template-columns: 14px 30px minmax(0, 1fr) auto;
  align-items: center;
  column-gap: 10px;
  row-gap: 3px;
  padding: 4px var(--w-pad) 5px;
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
.moveItem {
  grid-column: 2 / 4;
  display: grid;
  grid-template-columns: subgrid;
  align-items: center;
  min-width: 0;
  /* Art at 30px, full colour (pick trend=A). */
  --w-icon-sm: 30px;
}
.moveItem :global(.w-game-icon) { opacity: 1; filter: none; }
.line2 {
  grid-column: 3 / 5;
  display: grid;
  grid-template-columns: calc(146px * var(--w-text-scale, 1)) calc(72px * var(--w-text-scale, 1)) 14px calc(72px * var(--w-text-scale, 1)) calc(64px * var(--w-text-scale, 1)) 64px minmax(0, auto);
  align-items: center;
  column-gap: 6px;
  min-width: 0;
}
.steps {
  position: relative;
  display: flex;
  align-items: center;
  gap: 5px;
}
/* The step's look, named by the step: the same width on every row. */
.tag {
  display: inline-block;
  width: calc(64px * var(--w-text-scale, 1));
  padding: 0 5px;
  border: 1px solid transparent;
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(12px * var(--w-text-scale, 1));
  line-height: 1.35;
  text-align: center;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  text-shadow: none;
}
.tagHidden { color: var(--w-dim); border-style: dashed; border-color: var(--w-line-soft); }
/* Hovering the step labels shows the full drop labels with the name. */
.full {
  display: none;
  position: absolute;
  left: 0;
  bottom: calc(100% + 4px);
  z-index: 3;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  white-space: nowrap;
  background: var(--w-panel-3);
  border: 1px solid var(--w-line-strong);
  box-shadow: 0 4px 14px #000;
  pointer-events: none;
}
.steps:hover .full { display: flex; }
.old { text-align: right; white-space: nowrap; }
.arrow { text-align: center; }
.new { white-space: nowrap; }
.noWeek { width: 64px; text-align: center; color: var(--w-faint); }
.sel { background: color-mix(in srgb, var(--w-accent) 8%, transparent); }
.check {
  width: 14px;
  flex: none;
}
.item {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1 1 12rem;
  min-width: 0;
}
.nameCol {
  display: flex;
  flex-direction: column;
  min-width: 0;
  line-height: 1.2;
}
.price { flex: 0 0 auto; white-space: nowrap; }
.pct {
  justify-self: center;
  text-align: center;
  padding: 0 6px;
  border-radius: 2px;
  white-space: nowrap;
}
.pctUp { color: var(--w-up); background: color-mix(in srgb, var(--w-up) 12%, transparent); }
.pctDown { color: var(--w-down); background: color-mix(in srgb, var(--w-down) 12%, transparent); }
.spark { width: 64px; height: 18px; flex: none; }
.doubt {
  justify-self: start;
  white-space: nowrap;
  color: var(--w-warn, #e8b46e);
  border: 1px solid color-mix(in srgb, var(--w-warn, #e8b46e) 45%, transparent);
  padding: 0 5px;
  border-radius: 2px;
}
.looks {
  flex: 0 1 auto;
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  overflow: hidden;
}
.acts {
  flex: none;
  display: flex;
  gap: 2px;
}
.apply { color: var(--w-accent); }
.why { color: var(--w-warn, #e8b46e); }
.up { color: var(--w-up); }
.down { color: var(--w-down); }
</style>
