<template>
  <SoulCoresPanel :config="config" />
</template>

<script lang="ts">
import { widgetSoulCoresSpec } from '../widget-specs'

export default { widget: widgetSoulCoresSpec }
</script>

<script setup lang="ts">
// The panel loads on first open, so it adds nothing to startup.
import { defineAsyncComponent } from 'vue'
import type { SoulCoresWidget } from './widget'

const SoulCoresPanel = defineAsyncComponent(() => import('./SoulCoresPanel.vue'))

defineProps<{
  config: SoulCoresWidget
}>()
</script>
