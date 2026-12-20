<template>
  <WBanner v-if="failed" :data-qa="`${qa}-failed`">
    {{ failed }}
    <template #actions>
      <slot />
      <WButton size="sm" variant="primary" icon="fas fa-rotate-right" :data-qa="`${qa}-retry`" @click="emit('retry')">Try again</WButton>
    </template>
  </WBanner>
  <WSkeleton v-else :rows="rows ?? 6" :value="value ?? true" :data-qa="`${qa}-loading`" />
</template>

<script setup lang="ts">
// A jewel tool's list before it's read (Guy's pick, jewel polish 2): grey rows
// in the list's shape while reading, and a strip with Try again when reading
// failed, in place of the list (no toast, no reopening the window).
import { WBanner, WButton, WSkeleton } from '../ui'

defineProps<{ qa: string, failed?: string | null, rows?: number, value?: boolean }>()
const emit = defineEmits<{ (e: 'retry'): void }>()
</script>
