<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <WPanel :title="config.wmTitle || 'Wickerman'" :icon="ninjaArt('Viscera', ICON_VISCERA)" :updated="pricesUpdated" :fresh-min="40" :stale-min="180" width="38rem" max-height="70vh" resizable>
      <div :class="$style.bar">
        <WDropChip v-model="config.slot" :options="SLOTS" title="Slot" />
        <WChip active>
          <span data-woke-wickerman-tier>{{ TIER_NAME[levelTierLabel(level)] }}<template v-if="level != null"> · AL {{ level }}</template></span>
          <WInfo :text="TIER_HELP" />
        </WChip>
        <span class="ml-auto w-dim w-num text-xs">{{ rows.length }}</span>
      </div>
      <div :class="$style.bar">
        <WSearchField v-model="query" things="Viscera" placeholder="Filter by Viscera, boss, map or effect" class="grow" />
      </div>
      <WEmpty v-if="!table" icon="fas fa-bone">Reading the Viscera list.</WEmpty>
      <WNoMatch v-else-if="!rows.length && query.trim()" :query="query" @clear="query = ''" />
      <WEmpty v-else-if="!rows.length" icon="fas fa-bone">No Viscera for this slot.</WEmpty>
      <div v-else :class="$style.list">
        <template v-for="v in (onScreen ? rows : [])" :key="v.name">
          <button type="button" :class="[$style.row, open === v.name && $style.on, hereNames.has(v.name) && $style.here]"
            :title="versionsTitle(v)" data-woke-wickerman-row
            @click="open = open === v.name ? null : v.name">
            <span v-item-tip="{ name: v.name, type: 'Viscera' }" class="min-w-0 w-trunc">{{ v.name }}</span>
            <span class="w-dim whitespace-nowrap">{{ v.slot }}</span>
            <span class="min-w-0 w-dim w-trunc text-xs">{{ sources(v) }}</span>
            <WPrice class="whitespace-nowrap" :chaos="price(v, levelTier(v, level))" :divine="divine" />
            <span :class="$style.mod">{{ v.tiers[levelTier(v, level)]?.text }}</span>
          </button>
          <div v-if="open === v.name" :class="$style.detail">
            <div v-for="(t, i) in v.tiers" :key="t.label" :class="$style.tier">
              <span :class="$style.label">{{ t.label }}</span>
              <span :class="$style.text">{{ t.text }}</span>
              <WPrice v-if="price(v, i) != null" class="ml-auto whitespace-nowrap" :chaos="price(v, i)" :divine="divine" />
            </div>
            <div v-if="v.act" :class="$style.tier">
              <span :class="$style.label">Act {{ v.act.n }}</span>
              <span :class="v.act.unsure && $style.unsure">{{ actLine(v) }}</span>
            </div>
            <div v-for="m in v.maps" :key="m.boss + m.map" :class="$style.tier">
              <span :class="$style.label">{{ m.kind === 'Map boss' ? 'Map' : m.kind }}</span>
              <span :class="m.unsure && $style.unsure">{{ m.boss }}, {{ m.map }}</span>
            </div>
          </div>
        </template>
      </div>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetWickermanSpec } from '../widget-specs'

export default { widget: widgetWickermanSpec }
</script>

<script setup lang="ts">
// 3.30 Wickerman module: every Viscera by slot, with search. Remove with the league.
import { vItemTip } from '@/web/woke/ui/tooltip/item-tip'
import { computed, inject, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WChip, WDropChip, WEmpty, WInfo, WPanel, WPrice } from '../ui'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import { popupAnchor } from '../ui/window-anchor'
import { ninjaArt } from '../market/ninja-icons'
import { actLine, levelTier, levelTierLabel, searchViscera } from './viscera'
import { useZone } from '../shared/zone'
import type { Viscera } from './viscera'
import { useVisceraHere, useVisceraPrices, useVisceraTable } from './here'
import type { WickermanWidget } from './widget'
import { formatPrice } from '../ui/format'

const props = defineProps<{ config: WickermanWidget }>()
const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Wickerman'
  props.config.anchor = popupAnchor()
  props.config.slot = 'all'
  wm.show(props.config.wmId)
}
props.config.slot ??= 'all'

const SLOTS = [
  { value: 'all', label: 'All slots', icon: 'fas fa-child' },
  { value: 'Head', label: 'Head' },
  { value: 'Torso', label: 'Torso' },
  { value: 'Upper Limb', label: 'Upper' },
  { value: 'Lower Limb', label: 'Lower' }
]

const table = useVisceraTable()
const { here } = useVisceraHere()
const { price, divine, updated: pricesUpdated } = useVisceraPrices()
// The panel's icon: a Viscera's own art (poe.ninja's, as in Market).
const ICON_VISCERA = "Al-Hezmin's Head"
const hereNames = computed(() => new Set(here.value.map(h => h.v.name)))
const query = shallowRef('')
const open = shallowRef<string | null>(null)
// The rows are built only while the window is on screen: hundreds of them
// would otherwise sit in the page while it is hidden.
const onScreen = computed(() => props.config.wmWants === 'show' && wm.active.value)

const rows = computed(() => {
  const t = table.value
  if (!t) return []
  const list = query.value.trim().length >= 3
    ? searchViscera(t, query.value, t.viscera.length).map(h => h.v)
    : t.viscera
  const slot = props.config.slot
  const shown = slot === 'all' ? list : list.filter(v => v.slot === slot)
  // What drops in this zone first.
  return [...shown].sort((a, b) => Number(hereNames.value.has(b.name)) - Number(hereNames.value.has(a.name)))
})

// The level of the last zone you fought in: towns and hideouts don't count.
const zone = useZone()
const lastLevel = shallowRef<number | null>(null)
watch(() => [zone.kind, zone.areaLevel] as const, ([kind, lvl]) => {
  if (lvl != null && kind !== 'town' && kind !== 'hideout') lastLevel.value = lvl
}, { immediate: true })
const level = computed(() => lastLevel.value)
const TIER_NAME = { Low: 'Lesser', Med: 'Plain', High: 'Greater' } as const
// The tier chip's (i): how the version shown (and priced) on each row is picked.
const TIER_HELP = `Rows show the version for the area level of your last zone; which version drops where isn't published.
- **Lesser** in the acts
- **Plain** in maps up to area level 77
- **Greater** from area level 78
- Hover a row for every version; left-click it for prices and sources`

// Every version on hover, with its price where poe.ninja has one.
function versionsTitle (v: Viscera): string {
  const lines = v.tiers.map((t, i) => {
    const p = price(v, i)
    return `${t.label}: ${t.text.replace(/\n/g, ' · ')}${p != null ? ` (${formatPrice(p)})` : ''}`
  })
  if (hereNames.value.has(v.name)) lines.unshift('Dropped in this zone')
  return lines.join('\n')
}

function sources (v: Viscera): string {
  return [v.act?.boss, ...v.maps.map(m => `${m.boss}, ${m.map}`)].filter(Boolean).join(' · ')
}
</script>

<style module>
.bar { display: flex; align-items: center; gap: 8px; padding: 6px var(--w-pad); }
.list { display: flex; flex-direction: column; overflow-y: auto; min-height: 0; }
.row {
  display: grid;
  grid-template-columns: minmax(0, 13rem) 6rem minmax(0, 1fr) auto;
  gap: 1px 10px;
  align-items: baseline;
  padding: 4px var(--w-pad);
  text-align: left;
  border-bottom: 1px solid var(--w-line-soft);
}
.row:hover, .on { background: var(--w-accent-soft); }
.mod { grid-column: 1 / -1; min-width: 0; white-space: pre-line; font-size: var(--w-fs-sm); color: var(--w-r-magic); line-height: 1.25; }
.here { box-shadow: inset 2px 0 0 var(--w-accent); }
.detail { display: flex; flex-direction: column; gap: 1px; padding: 4px var(--w-pad) 6px calc(var(--w-pad) + 10px); font-size: var(--w-fs-sm); border-bottom: 1px solid var(--w-line); }
.tier { display: flex; align-items: baseline; gap: 8px; }
.label { flex: none; min-width: 4.5em; color: var(--w-gold); font-family: var(--w-caps-face); }
.text { min-width: 0; white-space: pre-line; color: var(--w-r-magic); }
.unsure { text-decoration: underline dotted; text-underline-offset: 2px; }
</style>
