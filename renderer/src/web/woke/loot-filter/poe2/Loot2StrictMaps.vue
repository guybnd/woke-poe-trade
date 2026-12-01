<template>
  <!-- Strictness by waystone tier (Guy's lf-autostrict pick A, 2026-12-01):
       the Tiers chip beside the editor's Strictness folds out the ladder, as
       PoE 1's Maps chip does. -->
  <button type="button" :class="[$style.chip, { [$style.on]: auto.on }]" :aria-expanded="open" data-loot2-strict-tiers data-goto-spot="poe2-tiers"
    :title="auto.on ? 'Strictness follows your waystone tier: click for the ladder' : 'Strictness stays put: click to follow your waystone tier'" @click="open = !open">
    <i class="fas fa-sync-alt" /> Tiers<span v-if="auto.on && auto.paused" :class="$style.paused">paused</span>
  </button>
  <div v-if="open" :class="$style.fold" data-loot2-strict-ladder>
    <div class="flex items-center gap-2">
      <WToggle v-model="auto.on" data-loot2-strict-auto>Follow my waystone tier</WToggle>
      <WInfo :text="`Strictness changes by the tier of your last ${RECENT_MAPS} waystone maps (the highest of them).\n- It switches only in town or your hideout, never mid-map, and saves the filter.\n- Press Reload now to use it.\n- Changing strictness yourself pauses it until you resume.\n- The campaign keeps the level you set.`" />
      <span class="grow" />
      <template v-if="auto.on && auto.paused">
        <span class="text-xs" style="color: var(--w-warn);">Paused after a manual change</span>
        <WButton size="sm" data-loot2-strict-resume @click="store.resumeLadder()">Resume</WButton>
      </template>
    </div>
    <div :class="$style.ladder">
      <div v-for="(step, i) in sorted" :key="i" :class="$style.step" :data-loot2-ladder-step="i">
        <span class="w-dim text-xs">{{ tierBand(auto.ladder, i) }}</span>
        <WSelect :model-value="String(step.level)" :options="levelOptions" :aria-label="`Strictness for ${tierBand(auto.ladder, i)} waystones`" @update:model-value="v => step.level = Number(v)" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { WButton, WInfo, WSelect, WToggle } from '../../ui'
import { LEVEL_NAMES, RECENT_MAPS } from '../strictness'
import { tierBand } from './ladder2'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()

const open = ref(false)
const auto = computed(() => props.state.auto)
const sorted = computed(() => [...auto.value.ladder].sort((a, b) => a.from - b.from))
const levelOptions = LEVEL_NAMES.map((name, i) => ({ value: String(i), label: name }))
</script>

<style module>
.chip {
  display: inline-flex; align-items: center; gap: 4px;
  padding: 1px 7px;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-2);
  color: var(--w-dim);
  font-size: var(--w-fs-xs);
  cursor: pointer;
}
.chip:hover { color: var(--w-fg); border-color: var(--w-line-strong); }
.on { color: var(--w-fg); border-color: var(--w-accent); }
.paused { color: var(--w-warn); }
.fold {
  order: 10;
  flex-basis: 100%;
  display: flex; flex-direction: column; gap: 6px;
  padding: 6px 8px;
  background: var(--w-panel-2);
  border-radius: var(--w-r-sm);
}
.ladder { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
.step { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
</style>
