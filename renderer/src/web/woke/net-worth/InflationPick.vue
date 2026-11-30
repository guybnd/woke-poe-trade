<template>
  <!-- The Loot / + Inflation switch (inflation.ts): Net worth's per hour and today. -->
  <WSegmented :model-value="now ? 'with' : 'loot'" :options="OPTIONS" data-inflation-pick @update:model-value="pick($event === 'with')" />
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { AppConfig, saveConfig } from '@/web/Config'
import WSegmented from '../ui/WSegmented.vue'
import { ensureWokeConfig } from '../modules'
import { inflationNow } from './inflation-now'

const OPTIONS = [
  { value: 'loot', label: 'Loot', title: 'Per hour and today count items that came or went.\nPrice moves on what you held are left out' },
  { value: 'with', label: '+ Inflation', title: 'Per hour and today count price moves on what you held too' }
]
const now = computed(() => inflationNow())
function pick (on: boolean) {
  const woke = ensureWokeConfig(AppConfig()).woke
  if (on) woke.inflation = true
  else delete woke.inflation
  saveConfig()
}
</script>
