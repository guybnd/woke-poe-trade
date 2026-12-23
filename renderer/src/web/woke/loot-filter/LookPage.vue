<template>
  <!-- Look & sound (Guy 2026-11-28): settings for the whole filter, not one
       class. A row of the Loot rail, not a tab of its own. -->
  <div :class="$style.wrap" class="w-scroll" data-loot-look>
    <!-- Sliders over the whole filter were set here. They keep their values,
         so nobody's labels change by themselves, until you put them back. -->
    <div v-if="lookChanges(look)" :class="$style.old" data-loot-old-look>
      <span>Every label still follows sliders you set earlier: {{ oldLook }}.</span>
      <WButton size="sm" icon="fas fa-undo" title="Drop these: every label as its own step, section and rule say" @click="config.presets.look = defaultLook()">Back to 100%</WButton>
    </div>
    <PresetsTab :config="config" :only="LOOK_PRESETS" />
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WButton } from '../ui'
import { defaultLook, lookChanges } from './look'
import PresetsTab from './PresetsTab.vue'
import type { LootFilterWidget } from './widget'
import type { Presets } from './presets'

const props = defineProps<{ config: LootFilterWidget }>()
const LOOK_PRESETS: ReadonlyArray<keyof Presets> = ['bigger', 'colourBlind', 'volume']
const look = computed(() => props.config.presets.look)
const oldLook = computed(() => [['text size', look.value.size], ['background', look.value.background], ['colour', look.value.colour]]
  .filter(([, v]) => v !== 100).map(([k, v]) => `${k} ${v}%`).join(', '))
</script>

<style module>
.wrap { flex: 1 1 auto; min-height: 0; padding: 8px var(--w-pad) 12px; display: flex; flex-direction: column; gap: 8px; }
.old { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; padding: 8px 10px; background: var(--w-panel-2); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); }
</style>
