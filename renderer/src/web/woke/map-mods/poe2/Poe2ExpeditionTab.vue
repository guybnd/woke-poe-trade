<template>
  <!-- PoE 2 Map mods, Expedition tab (0.5). Left: rate remnant mods, the way
       waystone mods are rated. Right: what a Logbook and the Sagas do, and the
       mods a Logbook's islands can have. A 0.5 Logbook has no mods of its own,
       so the price check of one lists the remnant mods you marked here. -->
  <div :class="$style.split" data-testid="poe2-expedition">
    <div :class="$style.left">
      <div :class="$style.tools">
        <WField v-model="search" type="search" icon="fas fa-search" placeholder="Find a remnant mod" class="flex-1" />
        <WSegmented v-model="filter" :options="filterOptions" title="Which remnant mods to list" />
      </div>
      <div :class="$style.list" class="w-scroll">
        <MapLoadState v-if="!data" :failed="failed" what="the remnant mods" @retry="retry" />
        <template v-for="row in rows" v-else :key="row.kind === 'head' ? `head:${row.rating}` : row.matcher">
          <div v-if="row.kind === 'head'" :class="[$style.groupHead, $style[row.rating]]">{{ RATE_HEAD[row.rating] }} · {{ row.count }}</div>
          <div v-else :class="$style.row" data-poe2-remnant>
            <WRateChip :rating="ratings[row.matcher] ?? 'ok'" @rate="setRating(row.matcher, $event)" />
            <span v-mod-tip="tipOf(row.matcher)" class="flex-1 min-w-0" :class="{ 'w-dim': !ratings[row.matcher] }">
              {{ modText(row.matcher) }}<span v-if="byKey.get(row.matcher)?.kind === 'S'" :class="$style.tag">Upside</span>
            </span>
          </div>
        </template>
        <WEmpty v-if="data && !rows.length" icon="fas fa-search">No mods here.</WEmpty>
      </div>
    </div>

    <div :class="$style.right" class="w-scroll">
      <section :class="$style.pane">
        <span class="w-group-label" style="padding: 0;">Logbooks</span>
        <div class="text-xs">
          <span v-item-tip="{ name: LOGBOOK }" class="w-rarity-currency">{{ LOGBOOK }}</span> reveals an Ocean Biome on the Atlas, with at least one Grand Expedition. It has no mods to check: the danger is the remnants you meet there.
        </div>
        <div class="w-dim text-xs">Bad and Care remnant mods show on its price check<template v-if="config.hotkey"> and the <WKbd :keys="config.hotkey" /> card</template>.</div>
      </section>
      <section :class="$style.pane" data-testid="poe2-sagas">
        <span class="w-group-label" style="padding: 0;">Sagas</span>
        <div class="w-dim text-xs">Active in your inventory, a Saga changes your next Logbook reveal.</div>
        <div v-for="s in SAGAS" :key="s" :class="$style.saga">
          <span v-item-tip="{ name: s }" class="w-rarity-currency">{{ s }}</span>
          <span class="w-dim">{{ sagaLine(s) }}</span>
        </div>
      </section>
      <section v-if="data" :class="$style.pane" data-testid="poe2-island-mods">
        <span class="w-group-label" style="padding: 0;">Island mods · {{ islandMods.length }}</span>
        <div class="w-dim text-xs">What a revealed island can have, shown when you hover it on the Atlas.</div>
        <div v-for="m in islandMods" :key="m.lines[0]" v-mod-tip="{ head: 'Logbook island mod', text: m.lines }" :class="$style.island">{{ m.lines.join(', ') }}</div>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef } from 'vue'
import { WEmpty, WField, WKbd, WSegmented } from '../../ui'
import WRateChip from '../../ui/WRateChip.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModLine } from '../../ui/tooltip/mod-line-tip'
import { vItemTip } from '../../ui/tooltip/item-tip'
import { RATE_HEAD, RATE_TITLE, modListRows } from '../rules'
import type { ModRating } from '../rules'
import type { MapModsWidget } from '../widget'
import { ALDURS_SAGA, LOGBOOK, SAGA_BOSS, expeditionData, expeditionFailed, loadExpeditionData, remnantKey, sagaLine } from './expedition'
import MapLoadState from '../MapLoadState.vue'
import type { RemnantMod } from './expedition'
import { poe2State } from './state'
import { withRating } from './waystone-rules'

const props = defineProps<{ config: MapModsWidget }>()

loadExpeditionData()
const data = expeditionData
const failed = expeditionFailed
function retry () {
  expeditionFailed.value = false
  loadExpeditionData()
}
const state = computed(() => poe2State(props.config))
const ratings = computed(() => state.value.expedition.ratings)

const SAGAS = [...Object.keys(SAGA_BOSS), ALDURS_SAGA]

const byKey = computed(() => new Map((data.value?.remnant ?? []).map(m => [remnantKey(m), m])))
// Boss lines don't roll: the Sagas list covers them.
const islandMods = computed(() => (data.value?.island ?? []).filter(m => !m.boss))

const search = shallowRef('')
const filter = shallowRef('all')
const filterOptions = computed(() => [
  { value: 'all', label: 'All' },
  { value: 'P', label: 'Downsides' },
  { value: 'S', label: 'Upsides' },
  { value: 'picked', label: `Rated ${(data.value?.remnant ?? []).filter(m => ratings.value[remnantKey(m)]).length}` }
])

const shown = computed(() => {
  const q = search.value.trim().toLowerCase()
  return (data.value?.remnant ?? [])
    .filter(m => filter.value === 'all' || (filter.value === 'picked' ? ratings.value[remnantKey(m)] : m.kind === filter.value))
    .filter(m => !q || m.lines.join(' ').toLowerCase().includes(q))
    .map(remnantKey)
})
const rows = computed(() => modListRows(shown.value, ratings.value))

function modText (key: string): string {
  return byKey.value.get(key)?.lines.join(', ') ?? key
}
function tipOf (key: string): ModLine {
  const m: RemnantMod | undefined = byKey.value.get(key)
  if (!m) return { text: key }
  const r = ratings.value[key]
  return {
    head: m.kind === 'S' ? 'Remnant upside' : 'Remnant downside',
    text: m.lines,
    notes: [r ? RATE_TITLE[r] : 'Not rated']
  }
}
function setRating (key: string, rating: ModRating) {
  state.value.expedition.ratings = withRating(state.value.expedition.ratings, key, rating)
}
</script>

<style module>
.split { display: grid; grid-template-columns: minmax(0, 1fr) 21rem; flex: 1; min-height: 0; }
.left { display: flex; flex-direction: column; min-height: 0; min-width: 0; border-right: 1px solid var(--w-line); }
.tools { display: flex; align-items: center; gap: 8px; padding: 8px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.list { flex: 1; min-height: 0; }
.right { display: flex; flex-direction: column; min-height: 0; min-width: 0; background: var(--w-panel-2); }
.pane { display: flex; flex-direction: column; gap: 6px; padding: 10px var(--w-pad); }
.pane + .pane { border-top: 1px solid var(--w-line); }
.groupHead { padding: 6px var(--w-pad) 3px; font-size: var(--w-fs-xs); font-weight: 600; color: var(--w-dim); }
.groupHead.deadly { color: var(--w-down); }
.groupHead.warn { color: var(--w-warn); }
.groupHead.good { color: var(--w-up); }
.row {
  display: flex; align-items: center; gap: 8px; padding: 3px var(--w-pad); font-size: var(--w-fs-md);
  border-bottom: 1px solid var(--w-line-soft); content-visibility: auto; contain-intrinsic-size: auto 30px;
}
.tag { margin-left: 6px; font-size: var(--w-fs-xs); color: var(--w-up); }
.saga { display: flex; flex-direction: column; font-size: var(--w-fs-sm); }
.saga > span:last-child { font-size: var(--w-fs-xs); }
.island { font-size: var(--w-fs-xs); padding: 1px 0; border-top: 1px solid var(--w-line-soft); }
</style>
