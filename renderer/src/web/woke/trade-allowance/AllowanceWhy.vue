<template>
  <p v-if="why" :class="$style.why" data-allowance-why>
    <span>{{ why.line }}</span>
    <button v-if="canPause" type="button" class="w-btn" :class="$style.btn" data-allowance-pause @click="pause">Pause sync 1 h</button>
    <span v-else-if="pausedFor" class="w-dim">Stash sync paused.</span>
  </p>
</template>

<script setup lang="ts">
// Under the price check's "Retry after" error (pick L2): which limit ran out
// and which tools filled it, with Pause sync when the stash sync helped.
import { computed } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { poe2StashOn } from '../net-worth/poe2-stash-store'
import { lockWhy } from './allowance'
import { pauseSync, syncPausedUntil, useAllowance } from './store'

const { allowance, now } = useAllowance()
const why = computed(() => lockWhy(allowance.value))
const pausedFor = computed(() => syncPausedUntil.value ? Math.max(0, syncPausedUntil.value - now.value) : 0)
const canPause = computed(() => isPoe2Data() && poe2StashOn.value === true && (why.value?.sync ?? 0) > 0 && !pausedFor.value)
function pause () { pauseSync(60).catch(() => {}) }
</script>

<style module>
.why { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
.btn { padding: 0 8px; font-size: var(--w-fs-xs); line-height: 1.8; }
</style>
