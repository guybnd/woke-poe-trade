<template>
  <!-- What a waystone mod adds, as icons with the % (Guy's pick A). The same
       icons label the minimums, without a number. -->
  <span :class="$style.rewards">
    <span v-for="r in list" :key="r.key" :class="$style.reward" :title="r.title">
      <i :class="[ICON[r.key], $style[r.key]]" />
      <span v-if="r.value != null" class="w-num">{{ r.value }}%</span>
    </span>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { REWARD_WORD } from './waystone-rules'
import type { RewardKey } from './waystone-rules'

type Key = RewardKey | 'revives'
const props = defineProps<{ rewards: Partial<Record<Key, number | null>> }>()

const ORDER: Key[] = ['rarity', 'pack', 'magicRare', 'effect', 'waystones', 'revives']
const ICON: Record<Key, string> = {
  rarity: 'fas fa-gem',
  pack: 'fas fa-users',
  magicRare: 'fas fa-star',
  effect: 'fas fa-skull',
  waystones: 'fas fa-map',
  revives: 'fas fa-heart'
}
const list = computed(() => ORDER.filter(k => k in props.rewards).map(key => {
  const value = props.rewards[key] ?? null
  const word = key === 'revives' ? 'Revives' : REWARD_WORD[key]
  return { key, value, title: value == null ? word : `${value}% more ${word}` }
}))
</script>

<style module>
.rewards { display: inline-flex; gap: 6px; flex: none; font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; }
.rewards:empty { display: none; }
.reward { display: inline-flex; align-items: center; gap: 2px; }
.reward i { font-size: 0.9em; }
.rarity { color: #e3b95a; }
.pack { color: var(--w-up); }
.magicRare { color: #b48cff; }
.effect { color: var(--w-down); }
.waystones { color: #9cc2e6; }
.revives { color: #e06a6a; }
</style>
