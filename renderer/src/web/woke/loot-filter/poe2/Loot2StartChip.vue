<template>
  <!-- League start mode (PoE 1's chip, Guy's pick A 2026-12-01): days left;
       hover says what it does, a click turns it off for this league. -->
  <button v-if="start" type="button" :class="$style.start" data-loot2-league-start
    :aria-label="`League start mode, ${left} ${left === 1 ? 'day' : 'days'} left. Turn off for this league`" :title="tip" @click="$emit('off')">
    <i class="fas fa-flag" aria-hidden="true" /> League start · {{ left }}d</button>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { startDaysLeft } from '../league-start'
import type { LeagueStart } from '../league-start'
import { LEVEL_NAMES } from './levels'

const props = defineProps<{ start: LeagueStart | null }>()
defineEmits<{ off: [] }>()

const left = computed(() => props.start ? startDaysLeft(props.start) : 0)
const tip = computed(() => {
  const s = props.start
  if (!s) return ''
  return `League start: all currency, fragments and runes show; Strictness at most ${LEVEL_NAMES[s.cap]} until prices settle. Click to turn off for this league`
})
</script>

<style module>
.start { font-size: var(--w-fs-xs); padding: 1px 8px; border-radius: 10px; border: 1px solid #6fbf7a; color: #8fd49a; background: none; cursor: pointer; white-space: nowrap; }
.start:focus-visible { outline: 2px solid #6fbf7a; outline-offset: 1px; }
</style>
