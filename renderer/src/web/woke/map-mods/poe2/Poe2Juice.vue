<template>
  <!-- Map mods' Juice tab in PoE 2 (Guy's pick B, 2026-12-01): pick what you
       want more of, see the tablet mods that give it and the waystone mods
       that add the same reward. The Ctrl+Space juice advisor's lists
       (search/poe2/juice-plan.ts), rated like the other tabs. -->
  <div :class="$style.juice" data-testid="poe2-juice">
    <div :class="$style.tools" data-testid="poe2-juice-goals">
      <WChip v-for="g in JUICE_GOALS" :key="g.id" clickable :active="goal.id === g.id"
        :title="`Mods that give ${g.label.toLowerCase()}`" @click="state.juice.goal = g.id">
        <WIcon v-if="g.type" :item="`${g.type} Tablet`" size="sm" />
        <i v-else :class="[GOAL_ICON[g.id] ?? 'fas fa-flask', $style.icon, $style[g.id]]" />{{ g.label }}
      </WChip>
    </div>
    <div :class="$style.list" class="w-scroll">
      <MapLoadState v-if="!data" :failed="failed" what="the tablet and waystone mods" @retry="retry" />
      <template v-else>
        <div :class="$style.groupHead">Tablet mods · {{ mods.tablet.length }}</div>
        <div v-for="m in mods.tablet" :key="familyKey(m)" :class="$style.row" data-poe2-juice-tablet>
          <WRateChip :rating="state.tablet.ratings[familyKey(m)] ?? 'ok'" @rate="rateTablet(familyKey(m), $event)" />
          <span v-mod-tip="tabletTip(m)" :class="$style.mod" class="flex-1 min-w-0">
            <span :class="$style.name">{{ modName(m) }}</span>
            <span class="w-trunc" :class="{ 'w-dim': !state.tablet.ratings[familyKey(m)] }">{{ tabletLine(m) }}</span>
          </span>
          <span :class="$style.tag">{{ m.kind === 'P' ? 'Prefix' : 'Suffix' }}</span>
          <span :class="$style.tablets">
            <template v-if="m.tablets?.length">
              <span v-for="t in m.tablets" :key="t" :class="$style.tablet"><WIcon :item="`${t} Tablet`" size="sm" />{{ t }}</span>
            </template>
            <span v-else :class="$style.tablet"><i class="fas fa-layer-group" />Any tablet</span>
          </span>
        </div>
        <WEmpty v-if="!mods.tablet.length" icon="fas fa-flask">No tablet mod gives this.</WEmpty>

        <template v-if="mods.waystone.length">
          <div :class="$style.groupHead">Waystone mods · {{ mods.waystone.length }}</div>
          <div v-for="f in mods.waystone" :key="familyKey(f)" :class="$style.row" data-poe2-juice-waystone>
            <WRateChip :rating="state.waystone.ratings[familyKey(f)] ?? 'ok'" @rate="rateWaystone(familyKey(f), $event)" />
            <span v-mod-tip="waystoneTip(f)" class="flex-1 min-w-0 w-trunc" :class="{ 'w-dim': !state.waystone.ratings[familyKey(f)] }">
              {{ waystoneLine(f) }}<span v-if="f.source === 'desecrated'" :class="$style.tag">Desecrated</span>
            </span>
            <RewardIcons v-if="goal.reward" :rewards="{ [goal.reward]: f.rewards[goal.reward] ?? null }" />
          </div>
        </template>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WChip, WEmpty, WIcon } from '../../ui'
import WRateChip from '../../ui/WRateChip.vue'
import { vModTip } from '../../ui/tooltip/mod-line-tip'
import type { ModRating } from '../rules'
import { JUICE_GOALS, juiceGoal, juiceMods, modName, tabletLine, waystoneLine } from '../../search/poe2/juice-plan'
import RewardIcons from './RewardIcons.vue'
import { tabletTip, waystoneTip } from './mod-tips'
import { loadWaystoneData, waystoneData, waystoneFailed } from './state'
import MapLoadState from '../MapLoadState.vue'
import type { Poe2MapModsState } from './state'
import { familyKey, withRating } from './waystone-rules'

const props = defineProps<{ state: Poe2MapModsState }>()

const data = waystoneData
const failed = waystoneFailed
function retry () {
  waystoneFailed.value = false
  loadWaystoneData()
}
const goal = computed(() => juiceGoal(props.state.juice.goal))
const mods = computed(() => data.value ? juiceMods(goal.value, data.value) : { tablet: [], waystone: [] })

// League mechanics and bosses show their tablet's art instead.
const GOAL_ICON: Record<string, string> = {
  rarity: 'fas fa-gem',
  pack: 'fas fa-users',
  waystones: 'fas fa-map',
  monsters: 'fas fa-star',
  encounters: 'fas fa-box-open',
  gold: 'fas fa-coins',
  xp: 'fas fa-arrow-up'
}

function rateTablet (key: string, rating: ModRating) {
  const s = props.state.tablet
  s.ratings = withRating(s.ratings, key, rating)
}
function rateWaystone (key: string, rating: ModRating) {
  const s = props.state.waystone
  s.ratings = withRating(s.ratings, key, rating)
}
</script>

<style module>
.juice { display: flex; flex-direction: column; flex: 1; min-height: 0; min-width: 0; }
.tools { display: flex; align-items: center; gap: 4px; flex-wrap: wrap; padding: 8px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.icon { font-size: 0.9em; margin-right: 4px; }
.rarity { color: #e3b95a; }
.pack { color: var(--w-up); }
.monsters { color: #b48cff; }
.waystones { color: #9cc2e6; }
.gold { color: #e3b95a; }
.list { flex: 1; min-height: 0; }
.groupHead { padding: 6px var(--w-pad) 3px; font-size: var(--w-fs-xs); font-weight: 600; color: var(--w-dim); }
.row {
  display: flex; align-items: center; gap: 8px; padding: 3px var(--w-pad); font-size: var(--w-fs-md);
  border-bottom: 1px solid var(--w-line-soft);
}
.mod { display: flex; align-items: baseline; gap: 8px; }
.name { flex: none; font-weight: 600; color: #b4b4ff; }
.tag { margin-left: 6px; font-size: var(--w-fs-xs); color: var(--w-faint); flex: none; }
.tablets { display: inline-flex; gap: 8px; flex: none; font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; }
.tablet { display: inline-flex; align-items: center; gap: 3px; }
</style>
