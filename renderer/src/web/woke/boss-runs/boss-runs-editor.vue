<template>
  <div class="max-w-xl p-2 flex flex-col gap-3">
    <WSettingRow label="Planned runs" hint="Drops rarer than 1 in this many runs stay out of the loot.
- A short session isn't judged on a jackpot it will likely never see.
- **0** counts every drop.">
      <WField :model-value="prefs().plannedRuns" type="number" style="width: 6rem;" @update:model-value="setRuns" />
    </WSettingRow>
    <WSettingRow label="I own the entry items" hint="Count the entry cost as free.">
      <WToggle v-model="ownEntry" />
    </WSettingRow>
  </div>
</template>

<script lang="ts">
import { defineComponent } from 'vue'
import { WField, WSettingRow, WToggle } from '../ui'
import { configModelValue, configProp } from '@/web/settings/utils'
import type { BossRunsWidget } from './widget'
import { gamePrefs } from './game-prefs'

export default defineComponent({
  name: 'Boss runs',
  components: { WField, WSettingRow, WToggle },
  props: configProp<BossRunsWidget>(),
  setup (props) {
    // This game's settings: PoE 2 keeps its own (game-prefs.ts).
    const prefs = () => gamePrefs(props.configWidget)
    return {
      prefs,
      ownEntry: configModelValue(prefs, 'ownEntry'),
      setRuns: (v: string | number) => { prefs().plannedRuns = Math.max(0, Number(v) || 0) }
    }
  }
})
</script>
