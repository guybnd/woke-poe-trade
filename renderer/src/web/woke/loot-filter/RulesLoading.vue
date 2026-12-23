<template>
  <!-- The Rules tab's three columns while the filter, or the tab, loads. -->
  <div :class="$style.layout" aria-busy="true">
    <WSkeleton :rows="10" :value="true" />
    <WSkeleton :rows="8" :value="false" />
    <WSkeleton :rows="5" :value="false" />
  </div>
</template>

<script setup lang="ts">
import { WSkeleton } from '../ui'

// Vue hands the tab's own props to what stands in for it.
defineOptions({ inheritAttrs: false })
</script>

<style module>
.layout {
  display: grid;
  grid-template-columns: 14rem minmax(0, 1fr) 19rem;
  flex: 1 1 min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  min-height: 0;
}
</style>
