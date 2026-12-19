<template>
  <!-- woke: the related list's failure as the app's red banner, with a fix
       button (Guy's pick 6 A, 2026-12-20). -->
  <WBanner tone="error" :class="$style.banner" data-related-error>
    {{ error }}
    <template #actions>
      <WButton size="sm" data-related-retry @click="emit('retry')">Try again</WButton>
    </template>
  </WBanner>
</template>

<script setup lang="ts">
import WBanner from '@/web/woke/ui/WBanner.vue'
import WButton from '@/web/woke/ui/WButton.vue'

defineProps<{ error: string }>()
const emit = defineEmits<{ retry: [] }>()
</script>

<style module>
.banner { border-radius: var(--w-r-sm); }
</style>
