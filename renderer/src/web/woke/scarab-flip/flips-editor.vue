<template>
  <div v-if="poe2" class="max-w-xl p-2 w-dim" data-flips-poe2-note>
    Flips in PoE 2 has only its Sell for tab, which has nothing to set: the recipes and Harvest rerolls are PoE 1's.
  </div>
  <div v-else class="max-w-xl p-2 flex flex-col gap-3">
    <WSettingRow label="Lifeforce per item for Harvest rerolls"
      :hint="`Lifeforce one item costs at the Horticrafting bench, in the craft's colour.\n- Blank uses ${defaultCost}, from the wiki.\n- Flips times it by poe.ninja's lifeforce price.`">
      <!-- A plain input: WField's number mode turns a cleared field into 0. -->
      <input :value="cost" type="number" min="1" :placeholder="String(defaultCost)" class="rounded w-input px-1 block" style="width: 6rem;" @input="setCost">
    </WSettingRow>
    <WSettingRow label="Sell discount" hint="What you lose selling results below the listed price.">
      <WSelect :model-value="String(configWidget.sellDiscount)" :options="discounts" @update:model-value="setDiscount" />
    </WSettingRow>
    <WSettingRow label="Reroll cheap results" hint="Flip results again when that is worth more than selling them.">
      <WToggle v-model="reroll" />
    </WSettingRow>
    <WSettingRow label="Hide untraded" :hint="`Hide items with under ${untradedChaos}c traded a day. Their price means little.`">
      <WToggle v-model="hideUntraded" />
    </WSettingRow>
    <FlipsWeights :config-widget="configWidget" />
  </div>
</template>

<script lang="ts">
import { computed, defineComponent } from 'vue'
import { WSelect, WSettingRow, WToggle } from '../ui'
import FlipsWeights from './flips-weights.vue'
import { configModelValue, configProp } from '@/web/settings/utils'
import { UNTRADED_CHAOS } from './calc'
import { DEFAULT_LIFEFORCE_PER_ITEM, parseLifeforce } from './families'
import type { ScarabFlipWidget } from './widget'
import { activeGame } from '../game'

export default defineComponent({
  name: 'Flips',
  components: { WSelect, WSettingRow, WToggle, FlipsWeights },
  props: configProp<ScarabFlipWidget>(),
  setup (props) {
    const w = () => props.configWidget
    return {
      poe2: activeGame.value === 'poe2',
      discounts: [0, 5, 10, 20].map(n => ({ value: String(n), label: `${n}%` })),
      untradedChaos: UNTRADED_CHAOS,
      setDiscount: (v: string) => { w().sellDiscount = Number(v) },
      reroll: configModelValue(w, 'reroll'),
      hideUntraded: configModelValue(w, 'hideUntraded'),
      defaultCost: DEFAULT_LIFEFORCE_PER_ITEM,
      cost: computed(() => props.configWidget.lifeforcePerItem ?? ''),
      setCost: (e: Event) => { props.configWidget.lifeforcePerItem = parseLifeforce((e.target as HTMLInputElement).value) }
    }
  }
})
</script>
