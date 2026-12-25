<template>
  <div class="w-pc-wait mb-2" role="status" data-no-answer
    title="The search went out, but the trade site sent nothing back. It can be down or very busy. Woke doesn't try again by itself.">
    <div class="w-pc-wait-line">
      <i class="fas fa-hourglass-end w-pc-wait-icon" />
      <span class="w-pc-wait-label">{{ NO_ANSWER }}</span>
      <span v-if="old" class="w-pc-wait-old" title="These listings are from your last search of this item.">last search</span>
      <span class="grow" />
      <button type="button" class="w-pc-bulk" data-try-again @click="emit('again')">Try again</button>
      <slot />
    </div>
  </div>
</template>

<script setup lang="ts">
import { NO_ANSWER } from './ask-site'

defineProps<{
  /** The listings under it are from an earlier search. */
  old?: boolean
}>()
const emit = defineEmits<{ again: [] }>()
</script>
