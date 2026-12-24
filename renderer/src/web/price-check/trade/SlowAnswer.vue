<template>
  <div v-if="waited" class="w-pc-wait mb-2" role="status" data-slow-answer
    title="The search went out and the trade site hasn't answered yet. It usually takes about a second.">
    <div class="w-pc-wait-line">
      <i class="fas fa-hourglass-half w-pc-wait-icon" />
      <span class="w-pc-wait-label">Trade site slow to answer</span>
      <b class="w-pc-wait-clock">{{ waitClock(waited) }}</b>
    </div>
  </div>
</template>

<script setup lang="ts">
import { waitClock } from './retry-countdown'
import { useSlowAnswer } from './slow-answer'

const props = defineProps<{ asked: object | null }>()
const waited = useSlowAnswer(() => props.asked)
</script>
