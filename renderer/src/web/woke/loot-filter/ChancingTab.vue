<template>
  <!-- Chancing bases, a page of their own on the Loot tab (Guy 2026-12-18:
       "should be its own separate category"), in PoE 1 and PoE 2. Each base
       has its own switch: the line picks them, you can drop one at the line
       or add one under it. -->
  <div :class="$style.wrap" class="w-scroll" data-loot-chancing data-presets-chancing data-goto-spot="loot-chancing">
    <div :class="$style.top">
      <WToggle v-model="c.on">Show bases worth chancing: uniques on them average</WToggle>
      <WField v-model.number="line" type="number" suffix="div" style="width: 5.5rem;" label="Chancing line in divines" />
      <span>or one is worth</span>
      <WField v-model.number="chase" type="number" suffix="div" style="width: 6rem;" label="Single unique line in divines" />
      <WInfo text="White bases where a Chance Orb's unique is worth the line or more on average, each unique counted by how often it drops.
- A base also shows when any one of its uniques is worth the second number or more. Those get a crown here and a gold border on the ground.
- Chase uniques count: they're why you chance.
- Boss, league and recipe uniques are left out: a Chance Orb can't make them.
- Runemastered and Runeforged bases are left out: they only come as uniques.
- Untick a base to leave it out; tick one under both lines to add it.
- Replaces NeverSink's fixed chancing list. Without prices, NeverSink's list stays." />
    </div>
    <div v-if="c.on" class="w-faint text-xs" data-chancing-note>{{ note }}</div>
    <ul v-if="c.on && above.length" :class="$style.list" data-chancing-list>
      <li v-for="b in above" :key="b.base" :class="[$style.row, { [$style.off]: !shown(b) }]" data-chancing-base :data-chancing-on="shown(b) ? '' : undefined">
        <input type="checkbox" :checked="shown(b)" :aria-label="`Show ${b.base} for chancing`" @change="flip(b)">
        <span>
          <span v-item-tip="{ name: b.base }" :class="$style.base">{{ b.base }}</span>
          <span v-if="crowned(b)" :class="$style.crown" :title="`One unique on ${b.base} is worth ${c.chase} div or more`" data-chancing-crown><i class="fas fa-crown" /> {{ c.chase }} div+</span>
        </span>
        <span :class="$style.avg" :title="`Average unique from a Chance Orb on ${b.base}`">{{ priceDiv(b.avg) }}</span>
        <span :class="$style.uniques">
          <span v-for="u in b.uniques" :key="u.name" v-item-tip="{ name: u.name }" :class="$style.unique" :title="`${pct(u.share)} of chanced ${b.base}s`">{{ u.name }} <span class="w-faint">{{ priceDiv(u.chaos) }} · {{ pct(u.share) }}</span></span>
        </span>
      </li>
    </ul>
    <template v-if="c.on && below.length">
      <WFoldHead v-model="belowOpen" :class="$style.fold" data-chancing-below-head>
        <span>Under the line: {{ below.length }} base{{ below.length === 1 ? '' : 's' }}<template v-if="extraCount">, {{ extraCount }} ticked</template></span>
      </WFoldHead>
      <ul v-if="belowOpen" :class="$style.list" data-chancing-below>
        <li v-for="b in below" :key="b.base" :class="[$style.row, { [$style.off]: !shown(b) }]" data-chancing-base :data-chancing-on="shown(b) ? '' : undefined">
          <input type="checkbox" :checked="shown(b)" :aria-label="`Show ${b.base} for chancing`" @change="flip(b)">
          <span>
            <span v-item-tip="{ name: b.base }" :class="$style.base">{{ b.base }}</span>
            <span v-if="crowned(b)" :class="$style.crown" :title="`One unique on ${b.base} is worth ${c.chase} div or more`" data-chancing-crown><i class="fas fa-crown" /> {{ c.chase }} div+</span>
          </span>
          <span :class="$style.avg" :title="`Average unique from a Chance Orb on ${b.base}`">{{ priceDiv(b.avg) }}</span>
          <span :class="$style.uniques">
            <span v-for="u in b.uniques" :key="u.name" v-item-tip="{ name: u.name }" :class="$style.unique" :title="`${pct(u.share)} of chanced ${b.base}s`">{{ u.name }} <span class="w-faint">{{ priceDiv(u.chaos) }} · {{ pct(u.share) }}</span></span>
          </span>
        </li>
      </ul>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WField, WInfo, WToggle, vItemTip } from '../ui'
import WFoldHead from '../ui/WFoldHead.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { chancingQualifies, isChase } from './chancing'
import type { ChanceBase } from './chancing'
import { lootPriceDiv } from './loot-game'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget }>()

const c = computed(() => props.config.presets.chancing)
const line = computed({
  get: () => c.value.div,
  set: (v: number) => { if (Number.isFinite(v) && v >= 0.1 && v <= 1000) c.value.div = v }
})
const chase = computed({
  get: () => c.value.chase,
  set: (v: number) => { if (Number.isFinite(v) && v >= 1 && v <= 10000) c.value.chase = v }
})
const divine = computed(() => props.store.prices.chanceDivine?.value ?? null)
const all = computed(() => {
  const list = props.store.prices.chance?.value
  return list && divine.value ? list : null
})
const lineUnits = computed(() => c.value.div * (divine.value ?? 0))
const chaseUnits = computed(() => c.value.chase * (divine.value ?? 0))
const crowned = (b: ChanceBase) => isChase(b, chaseUnits.value)
const qualifies = (b: ChanceBase) => chancingQualifies(b, lineUnits.value, chaseUnits.value)
const above = computed(() => all.value?.filter(qualifies) ?? [])
const below = computed(() => all.value?.filter(b => !qualifies(b)) ?? [])
const belowOpen = ref(false)

const shown = (b: ChanceBase) => qualifies(b) ? !c.value.off.includes(b.base) : c.value.extra.includes(b.base)
// A base's tick: one a trigger picks goes in `off`, any other in `extra`.
function flip (b: ChanceBase) {
  const key = qualifies(b) ? 'off' : 'extra'
  const list = c.value[key]
  c.value[key] = list.includes(b.base) ? list.filter(x => x !== b.base) : [...list, b.base]
}
const extraCount = computed(() => below.value.filter(shown).length)

const note = computed(() => {
  if (!all.value) return 'Waiting for poe.ninja prices.'
  const n = above.value.length
  const off = above.value.filter(b => !shown(b)).length
  const head = n ? `${n} base${n === 1 ? '' : 's'} at the line today` : 'No base reaches the line today'
  const parts = [off ? `${off} switched off` : '', extraCount.value ? `${extraCount.value} added from under the line` : ''].filter(Boolean)
  return `${head}${parts.length ? `: ${parts.join(', ')}` : ''}.`
})
const priceDiv = (v: number) => lootPriceDiv(v, divine.value)
const pct = (share: number) => {
  const v = share * 100
  return v >= 10 ? `${Math.round(v)}%` : `${Number(v.toPrecision(1))}%`
}
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; padding: 10px var(--w-pad); display: flex; flex-direction: column; gap: 6px; }
.top { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; margin-bottom: 4px; }
.list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; font-size: var(--w-fs-sm); }
.row { display: grid; grid-template-columns: auto 13rem 4.5rem 1fr; gap: 8px; align-items: baseline; }
.row input { align-self: center; margin: 0; cursor: pointer; }
.off .base, .off .avg, .off .uniques { opacity: 0.45; }
.off .base { text-decoration: line-through; }
.base { color: var(--w-text); }
.crown { margin-left: 6px; padding: 0 5px; border: 1px solid #ffc828; border-radius: 3px; color: #ffc828; font-size: 0.85em; white-space: nowrap; }
.off .crown { opacity: 0.45; }
.avg { font-variant-numeric: tabular-nums; text-align: right; }
.uniques { display: flex; flex-wrap: wrap; gap: 2px 10px; }
.unique { color: var(--w-r-unique, #af6025); }
.fold { align-self: flex-start; margin-top: 6px; color: var(--w-dim); font-size: var(--w-fs-sm); }
</style>
