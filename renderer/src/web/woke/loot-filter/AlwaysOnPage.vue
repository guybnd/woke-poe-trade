<template>
  <!-- Always on (Guy's pick A1, 2026-11-29): what Strictness and prices don't
       decide, from every page, with Reset on what you set. -->
  <div :class="$style.wrap" class="w-scroll" data-always-on>
    <div class="flex items-center gap-2" :class="$style.head">
      <span :class="$style.title">Always on</span>
      <span class="w-faint text-xs">shows (or hides) whatever Strictness and prices say</span>
    </div>
    <div class="flex gap-1" role="tablist" aria-label="Always on">
      <button type="button" role="tab" :aria-selected="tab === 'shown'" :class="$style.tab" data-always-tab="shown" @click="tab = 'shown'">Always shown ({{ alwaysCount(lists.shown) }})</button>
      <button type="button" role="tab" :aria-selected="tab === 'hidden'" :class="$style.tab" data-always-tab="hidden" @click="tab = 'hidden'">Hidden by hand ({{ alwaysCount(lists.hidden) }})</button>
    </div>
    <WEmpty v-if="!groups.length" icon="fas fa-thumbtack">{{ tab === 'shown' ? 'Nothing always shows.' : 'Nothing is hidden by hand.' }}</WEmpty>
    <section v-for="g in groups" :key="g.id" :class="$style.group" :data-always-group="g.id">
      <div :class="$style.gh"><span>{{ g.name }}</span><span class="w-faint">{{ g.rows.length }}</span></div>
      <div v-for="r in g.rows" :key="r.key" :class="$style.row" :data-always-row="r.key">
        <button v-if="r.item && r.open" v-item-tip="{ name: r.item }" type="button" :class="$style.name" :title="`Open ${r.item} on its page`" @click="emit('open', { kind: r.kind, item: r.item })">{{ r.item }}</button>
        <span v-else-if="r.item" v-item-tip="{ name: r.item }" :class="$style.name">{{ r.item }}</span>
        <button v-else-if="r.open" type="button" :class="$style.name" data-no-item-tip="a section's name, not an item" :title="`Open ${r.name}`" @click="emit('open', { kind: r.kind, item: null })">{{ r.name }}</button>
        <span v-else :class="$style.name" data-no-item-tip="a section's name, not an item">{{ r.name }}</span>
        <span class="w-faint text-xs" :class="$style.why">{{ PAGE[r.kind] ?? r.kind }} · {{ r.why }}</span>
        <span v-if="r.step" :class="$style.step" :style="{ background: STEP_CSS[r.step], color: r.step >= 3 ? '#140f08' : '#efe4cc' }">{{ CSTEP_NAMES[r.step] }}</span>
        <span v-else :class="$style.step">{{ tab === 'shown' ? 'Always' : 'Hidden' }}</span>
        <WButton v-if="r.mine && r.reset" size="sm" variant="ghost" :title="`Back to what Strictness and prices say for ${r.item ?? r.name}`" @click="resetAlways(c, r)">Reset</WButton>
        <span v-else class="w-faint text-xs" :class="$style.dflt">default</span>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WButton, WEmpty, vItemTip } from '../ui'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { LootKind } from './currency-weights'
import { CSTEP_NAMES } from './currency-settings'
import { alwaysCount, alwaysLists, resetAlways } from './always-on'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
}>()
const emit = defineEmits<{
  (e: 'open', at: { kind: LootKind, item: string | null }): void
}>()

const STEP_CSS = ['#3b372f', '#6d6250', '#a08d5e', '#cdb27a', '#ffe196', '#ff4040']
const PAGE: Partial<Record<LootKind, string>> = { currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', league: 'League items', uniques: 'Uniques', gems: 'Gems', maps: 'Maps', jewels: 'Jewels', flasks: 'Flasks' }
const c = computed(() => props.config.presets.currency)
const lists = computed(() => alwaysLists(c.value, props.store.currencyItems.value))
const tab = ref<'shown' | 'hidden'>('shown')
const groups = computed(() => lists.value[tab.value])
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 8px; padding: 8px 10px; min-width: 0; }
.head { padding-bottom: 2px; }
.title { font-family: var(--w-head); font-size: var(--w-fs-lg); }
.tab { font-size: var(--w-fs-xs); padding: 2px 9px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); color: var(--w-dim); cursor: pointer; }
.tab[aria-selected='true'] { color: var(--w-text); border-color: var(--w-accent); }
.tab:focus-visible, .name:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.group { border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.gh { display: flex; justify-content: space-between; padding: 4px 9px; font-size: var(--w-fs-xs); color: var(--w-accent); text-transform: uppercase; letter-spacing: .06em; border-bottom: 1px solid var(--w-line); }
.row { display: grid; grid-template-columns: minmax(8rem, 1fr) minmax(0, 1.2fr) auto 4.5rem; gap: 10px; align-items: center; padding: 3px 9px; border-bottom: 1px solid var(--w-line); }
.row:last-child { border-bottom: 0; }
.name { background: none; border: 0; padding: 0; text-align: left; color: #e2d3ad; font-size: var(--w-fs-sm); cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.name:hover { text-decoration: underline; }
.why { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.step { font-size: var(--w-fs-xs); padding: 0 6px; border-radius: 2px; background: var(--w-panel-2); white-space: nowrap; text-shadow: none; }
.dflt { text-align: center; }
</style>
