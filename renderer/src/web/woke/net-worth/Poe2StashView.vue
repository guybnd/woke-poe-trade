<template>
  <div :class="$style.body" data-poe2-stash>
    <section :class="$style.head">
      <span :class="$style.total" class="w-num" data-poe2-stash-total>{{ amount(grouped.total) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></span>
      <span class="w-dim text-xs">{{ items.length.toLocaleString('en') }} {{ items.length === 1 ? 'item' : 'items' }} in {{ grouped.tabs.length }} public {{ grouped.tabs.length === 1 ? 'tab' : 'tabs' }}<template v-if="grouped.unpriced"> · {{ grouped.unpriced }} without a poe.ninja price</template></span>
      <span class="grow" />
      <slot name="head" />
    </section>

    <div v-if="progress" class="text-xs" :class="$style.progress" data-poe2-stash-progress>
      <i class="fas fa-spinner fa-spin" /> {{ progress }}
    </div>

    <WEmpty v-if="!items.length" icon="fas fa-box-open">
      {{ running ? 'Reading your public tabs…' : 'Nothing read yet. Press Sync now.' }}
    </WEmpty>
    <div v-else :class="$style.scroll">
      <template v-for="t in grouped.tabs" :key="t.name">
        <button type="button" :class="$style.tab" :aria-expanded="open.has(t.name)" data-poe2-stash-tab @click="toggle(t.name)">
          <i :class="['fas', open.has(t.name) ? 'fa-chevron-down' : 'fa-chevron-right', $style.chev]" />
          <span class="w-trunc" :class="$style.tabName">{{ t.name }}</span>
          <span class="w-dim text-xs w-num">{{ t.count }}<template v-if="t.unpriced"> · {{ t.unpriced }} unpriced</template></span>
          <span :class="$style.pub" class="text-xs">public</span>
          <b class="w-num" :class="$style.tabValue">{{ amount(t.value) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></b>
        </button>
        <template v-if="open.has(t.name)">
          <div v-for="l in t.lines.slice(0, limitOf(t.name))" :key="l.item.id" class="w-line" :class="$style.line" data-poe2-stash-row>
            <span :class="$style.name"><img v-if="l.item.icon" :src="l.item.icon" alt="" :class="$style.icon"><span v-item-tip="tipOf(l.item)" class="w-trunc w-line-name" :style="{ color: colourOf(l.item.frameType) }">{{ nameOf(l.item) }}</span></span>
            <span class="w-num w-dim text-xs" :title="l.item.ask ? 'The price note in your tab' : 'No price note'">{{ l.item.ask ? `${fmt(l.item.ask.amount)} ${saleUnit(l.item.ask.currency)}` : 'no note' }}</span>
            <span class="w-num" :class="$style.value">{{ l.value == null ? '—' : amount(l.value) }}</span>
          </div>
          <button v-if="t.lines.length > limitOf(t.name)" type="button" class="w-dim text-xs" :class="$style.more" @click="more(t.name)">{{ t.lines.length - limitOf(t.name) }} more</button>
        </template>
      </template>
    </div>

    <div class="w-dim text-xs" :class="$style.note" data-poe2-stash-note>
      Only public tabs are read: the trade site never shows private ones. To count a tab, make it public in its tab settings.
      <template v-if="excludedNote"><br><span data-poe2-stash-excluded>{{ excludedNote }}</span></template>
      <template v-if="rest"><br>{{ rest }}</template>
    </div>
  </div>
</template>

<script setup lang="ts">
// PoE 2 Net worth's stash (stash sync, experimental): your public tabs as the
// trade site lists them, each with its value at poe.ninja's PoE 2 prices, and
// its items (with their tooltips) when unfolded.
import { computed, onMounted, shallowRef } from 'vue'
import { WEmpty, vItemTip } from '../ui'
import { formatAmount } from '../ui/format'
import { exaltChaos, toSmall } from '../ui/small-unit'
import Coin from './Coin.vue'
import { saleName } from './sales'
import { saleTip } from './sale-tip'
import { ninjaEach, saleUnit } from './sales-store'
import { asSale, excludedLine, groupTabs, restLine, syncLine } from './poe2-stash'
import type { Poe2StashItem } from './poe2-stash'
import { loadPoe2Exclusions, poe2ExclusionLabels, poe2Stash } from './poe2-stash-store'

const props = defineProps<{ divine: number | null }>()

const items = computed(() => poe2Stash.value?.items ?? [])
const running = computed(() => poe2Stash.value?.running === true)
const progress = computed(() => poe2Stash.value ? syncLine(poe2Stash.value) : '')
const rest = computed(() => poe2Stash.value && !running.value ? restLine(poe2Stash.value) : '')
const excludedNote = computed(() => excludedLine(poe2Stash.value?.excluded, poe2ExclusionLabels.value))
onMounted(() => { loadPoe2Exclusions().catch(() => {}) })

// Sale-shaped copies for the tooltip and poe.ninja lookups, made once per item.
const sales = new WeakMap<Poe2StashItem, ReturnType<typeof asSale>>()
const saleOf = (i: Poe2StashItem) => { let s = sales.get(i); if (!s) { s = asSale(i); sales.set(i, s) } return s }

const grouped = computed(() => groupTabs(items.value, i => ninjaEach(saleOf(i))))

const amount = (chaos: number) => {
  const d = props.divine ? chaos / props.divine : toSmall(chaos)
  return d >= 100 ? formatAmount(d) : d >= 1 ? d.toFixed(1) : d.toFixed(2)
}
const fmt = (n: number) => Number.isInteger(n) ? String(n) : n.toFixed(2).replace(/0+$/, '').replace(/\.$/, '')
const nameOf = (i: Poe2StashItem) => saleName(saleOf(i))
const tipOf = (i: Poe2StashItem) => saleTip(saleOf(i))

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

const open = shallowRef(new Set<string>())
function toggle (name: string) {
  const next = new Set(open.value)
  if (next.has(name)) next.delete(name)
  else next.add(name)
  open.value = next
}
const limits = shallowRef(new Map<string, number>())
const limitOf = (name: string) => limits.value.get(name) ?? 50
function more (name: string) {
  limits.value = new Map(limits.value).set(name, limitOf(name) + 100)
}
</script>

<style module>
.body { display: flex; flex-direction: column; min-height: 0; }
.head { display: flex; align-items: baseline; gap: var(--w-s2); padding: 8px var(--w-pad); flex-wrap: wrap; }
.total { font-size: var(--w-fs-xl); font-weight: 600; color: var(--w-fg); }
.progress { padding: 0 var(--w-pad) 6px; color: var(--w-accent); }
.scroll { overflow: auto; max-height: 60vh; padding: 0 var(--w-pad); }
.tab {
  display: grid; grid-template-columns: 14px minmax(0, 1fr) auto auto 7rem; gap: var(--w-s2); align-items: center;
  width: 100%; text-align: left; padding: 6px 8px; margin-top: 4px;
  background: var(--w-panel-2); border: 1px solid var(--w-line-soft); border-radius: var(--w-r-sm, 3px); color: var(--w-fg);
}
.tab:hover { border-color: var(--w-line); }
.chev { font-size: var(--w-fs-xs); color: var(--w-dim); }
.tabName { font-family: var(--w-head); }
.pub { color: var(--w-up, #7fc08a); }
.tabValue { text-align: right; }
.line { display: grid; grid-template-columns: minmax(0, 1fr) auto 7rem; gap: var(--w-s2); align-items: center; padding: 3px 8px 3px 30px; }
.name { display: flex; align-items: center; gap: 6px; min-width: 0; }
.icon { width: 20px; height: 20px; object-fit: contain; flex: none; }
.value { text-align: right; }
.more { padding: 4px 30px; text-align: left; }
.note { padding: 6px var(--w-pad); }
</style>
