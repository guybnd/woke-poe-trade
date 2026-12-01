<template>
  <!-- Shadow mode (WOKEPOET-853, Guy's picks A): our own PoE 2 filter judged
       beside NeverSink's. The Switch checklist on top, then every item the
       two disagree on, from your price checks and Alt+F (In game) or from a
       sweep of every PoE 2 item, each with Ours right / NeverSink right. -->
  <div :class="$style.wrap" data-loot2-shadow>
    <section :class="$style.ready" data-shadow-checklist>
      <div :class="$style.line">
        <i :class="tick(list.days.ok)" aria-hidden="true" />
        <span>{{ list.days.have }} of {{ list.days.need }} days of play logged</span>
      </div>
      <div :class="$style.line">
        <i :class="tick(list.valuableHidden.ok)" aria-hidden="true" />
        <span v-if="list.valuableHidden.ok">Nothing worth an exalt or more hidden by ours only</span>
        <span v-else>{{ list.valuableHidden.count }} item{{ list.valuableHidden.count === 1 ? '' : 's' }} worth an exalt or more hidden by ours only</span>
      </div>
      <div :class="$style.line">
        <i :class="tick(list.nsRightOpen.ok)" aria-hidden="true" />
        <span v-if="list.nsRightOpen.ok">No row marked NeverSink right still open</span>
        <span v-else>{{ list.nsRightOpen.count }} row{{ list.nsRightOpen.count === 1 ? '' : 's' }} marked NeverSink right still open</span>
      </div>
      <div :class="$style.line">
        <div :class="$style.bar" :title="list.agreePct == null ? 'Nothing checked in game yet' : `Both filters agreed on ${list.agreePct}% of the items you checked`">
          <i :style="{ width: `${list.agreePct ?? 0}%` }" />
        </div>
        <span class="text-xs w-dim w-num">{{ list.agreePct == null ? '—' : `${list.agreePct}% agree` }}</span>
        <WButton size="sm" :variant="list.ready ? 'primary' : 'ghost'" icon="fas fa-lock" disabled
          :title="list.ready ? 'Ready. Switching writes our filter for the game: ask for it, and it comes in its own update' : 'Unlocks when every line above is ticked'">Switch</WButton>
      </div>
    </section>
    <div :class="$style.bar2">
      <WSegmented v-model="source" :options="sourceOptions" data-shadow-source />
      <WChip v-for="k in KINDS" :key="k" clickable :active="kind === k" :data-shadow-kind="k" @click="kind = kind === k ? null : k">
        {{ DIFF_NAMES[k] }} <span class="w-num">{{ counts[k] }}</span>
      </WChip>
      <span class="grow" />
      <span v-if="source === 'sweep' && shadow.sweeping.value" class="text-xs w-dim w-num">Checking {{ shadow.sweepDone.value }} of {{ shadow.sweepTotal.value }}</span>
      <WButton v-else-if="source === 'sweep'" size="sm" variant="ghost" icon="fas fa-sync" title="Judge every PoE 2 item again" @click="shadow.runSweep()">Again</WButton>
    </div>
    <div :class="$style.list" class="w-scroll">
      <WSkeleton v-if="source === 'sweep' && !shadow.sweep.value" :rows="4" />
      <WEmpty v-else-if="!rows.length" :art="{ item: 'Orb of Chance' }">
        {{ source === 'live' ? (state.judged ? 'Both filters agree on every item you checked.' : 'Price check or Alt+F items in game: each is judged by both filters here.') : 'Both filters agree on every PoE 2 item at this strictness.' }}
      </WEmpty>
      <template v-for="g in groups" :key="g.name">
        <div class="w-group-label" :class="$style.group">{{ g.name }}</div>
        <div v-for="r in g.rows" :key="r.key" :class="$style.row" :data-shadow-row="r.key">
          <span v-item-tip="r.item" :class="$style.name">
            <WIcon :item="r.item.name" size="sm" />
            <span class="w-trunc">{{ r.label }}</span>
          </span>
          <span v-if="r.count > 1" class="text-xs w-faint w-num" :title="`${r.count} bases`">×{{ r.count }}</span>
          <span v-if="r.chaos != null" class="text-xs"><WPrice :chaos="r.chaos" /></span>
          <span v-if="r.seen" class="text-xs w-faint w-num" :title="`Seen ${r.seen} time${r.seen === 1 ? '' : 's'} in game`">{{ r.seen }}×</span>
          <span class="grow" />
          <span :class="$style.bands" :title="`NeverSink: ${r.nsStep ?? 'no rule'}. Ours: ${r.ownStep ?? 'no rule'}`">
            <span :class="[$style.band, $style[r.ns]]">{{ BAND_NAMES[r.ns] }}</span>
            <i class="fas fa-arrow-right w-faint" aria-hidden="true" />
            <span :class="[$style.band, $style[r.own]]">{{ BAND_NAMES[r.own] }}</span>
          </span>
          <WChip clickable :active="state.marks[r.key] === 'ours'" :class="state.marks[r.key] === 'ours' && $style.ok" data-shadow-mark="ours" @click="setMark(state, r.key, 'ours')">Ours right</WChip>
          <WChip clickable :active="state.marks[r.key] === 'ns'" :class="state.marks[r.key] === 'ns' && $style.bad" data-shadow-mark="ns" @click="setMark(state, r.key, 'ns')">NeverSink right</WChip>
        </div>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, useCssModule } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { WButton, WChip, WEmpty, WIcon, WPrice, WSegmented, WSkeleton, vItemTip } from '../../../ui'
import { BAND_NAMES, DIFF_NAMES } from './judge'
import type { Band, DiffKind } from './judge'
import { checklist, setMark } from './log'
import type { ShadowState } from './log'
import type { Shadow2 } from './store'

const props = defineProps<{ shadow: Shadow2, state: ShadowState }>()
const ninja = usePoeninja()

const KINDS: DiffKind[] = ['oursHides', 'oursShows', 'louder', 'quieter']
const source = ref<'live' | 'sweep'>('live')
const sourceOptions = [{ value: 'live', label: 'In game' }, { value: 'sweep', label: 'Every item' }]
const kind = ref<DiffKind | null>(null)

interface Row { key: string, label: string, item: { name: string, type?: string }, group: string, diff: DiffKind, ns: Band, own: Band, nsStep: string | null, ownStep: string | null, chaos: number | null, seen: number, count: number }

const all = computed<Row[]>(() => {
  if (source.value === 'live') {
    return props.state.live.filter(r => r.diff).map(r => ({ ...r, diff: r.diff!, count: 1 }))
  }
  return (props.shadow.sweep.value ?? []).map(r => ({
    key: r.key,
    label: r.label,
    item: r.item,
    group: r.group,
    diff: r.diff,
    ns: r.verdict.ns,
    own: r.verdict.own,
    nsStep: r.verdict.nsStep,
    ownStep: r.verdict.ownStep,
    chaos: r.priceName ? props.shadow.priceOf(r.priceName) : null,
    seen: 0,
    count: r.count
  }))
})

const counts = computed(() => {
  const c: Record<DiffKind, number> = { oursHides: 0, oursShows: 0, louder: 0, quieter: 0 }
  for (const r of all.value) c[r.diff]++
  return c
})

// Ours hiding something first: that's what costs you loot.
const rows = computed(() => all.value.filter(r => !kind.value || r.diff === kind.value))
const groups = computed(() => {
  const by = new Map<string, Row[]>()
  for (const r of rows.value) {
    const list = by.get(r.group) ?? []
    list.push(r)
    by.set(r.group, list)
  }
  const rank = (r: Row) => KINDS.indexOf(r.diff)
  return [...by.entries()].map(([name, list]) => ({ name, rows: list.sort((a, b) => rank(a) - rank(b) || (b.chaos ?? 0) - (a.chaos ?? 0)) }))
})

const list = computed(() => checklist(props.state, ninja.exaltRateRaw.value ?? null, props.shadow.stillDiffers))
const css = useCssModule()
const tick = (ok: boolean) => ok ? ['fas fa-check', css.ok] : ['fas fa-times', css.bad]

onMounted(() => { if (!props.shadow.sweep.value && !props.shadow.sweeping.value) props.shadow.runSweep() })
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 8px; min-height: 0; flex: 1 1 auto; }
.ready { display: flex; flex-direction: column; gap: 4px; padding: 8px; border: 1px solid var(--w-line-strong); border-radius: var(--w-radius-sm); background: var(--w-panel-2); }
.line { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-sm); }
.ok { color: var(--w-up); }
.bad { color: var(--w-down); }
.bar { flex: 1; height: 6px; border-radius: 3px; background: var(--w-line-soft); position: relative; overflow: hidden; }
.bar i { position: absolute; inset: 0 auto 0 0; background: var(--w-up); }
.bar2 { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.list { flex: 1 1 auto; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; }
.group { margin-top: 6px; }
.row { display: flex; align-items: center; gap: 6px; padding: 2px 4px; border-radius: var(--w-r-sm); }
.row:hover { background: var(--w-panel-2); }
.name { display: inline-flex; align-items: center; gap: 6px; min-width: 0; flex: 0 1 auto; }
.bands { display: inline-flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); }
.band { padding: 0 5px; border: 1px solid var(--w-line-strong); border-radius: var(--w-r-sm); }
.hidden { color: var(--w-faint, var(--w-dim)); text-decoration: line-through; }
.small { color: var(--w-dim); }
.medium { color: var(--w-fg); }
.big { color: var(--w-accent); border-color: var(--w-accent); }
</style>
