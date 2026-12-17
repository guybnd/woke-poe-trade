<template>
  <!-- Never mounted (modules.ts DELETED_TYPES): the Forbidden pair finder is
       the Jewel searcher's Forbidden Flame and Flesh tab now, and this
       window's config only keeps that tab's saved state (forbidden/open.ts). -->
  <Widget :config="config" move-handles="corners" :inline-edit="false" readonly :removable="false">
    <span class="sr-only">Jewel searcher: Forbidden Flame and Flesh</span>
  </Widget>
</template>

<script lang="ts">
import { widgetForbiddenSpec } from '../widget-specs'

export default { widget: widgetForbiddenSpec }
</script>

<script setup lang="ts">
import Widget from '@/web/overlay/Widget.vue'
import type { ForbiddenWidget } from './widget'

defineProps<{
  config: ForbiddenWidget
}>()
</script>
