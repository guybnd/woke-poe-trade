<template>
  <!-- A Map mods list waiting on its data file (Guy's pick A, map mods polish
       2026-12-19): dim rows at the real row height while it loads, so nothing
       jumps when the list arrives; after a failed read, the warning and a Try
       again button, the same on every tab in PoE 1 and PoE 2. -->
  <WEmpty v-if="failed" icon="fas fa-exclamation-triangle" data-testid="map-mods-load-failed">
    Couldn't load {{ what }}.
    <template #actions><WButton size="sm" icon="fas fa-redo" @click="emit('retry')">Try again</WButton></template>
  </WEmpty>
  <div v-else :aria-label="`Loading ${what}`" role="status" data-testid="map-mods-loading">
    <div v-for="n in rows" :key="n" :class="$style.row">
      <span :class="$style.chip" />
      <span :class="$style.bar" :style="{ width: `${WIDTHS[n % WIDTHS.length]}%` }" />
      <span :class="[$style.bar, $style.end]" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { WButton, WEmpty } from '../ui'

withDefaults(defineProps<{ failed: boolean, what: string, rows?: number }>(), { rows: 8 })
const emit = defineEmits<{ (e: 'retry'): void }>()
const WIDTHS = [62, 48, 70, 55, 40, 66, 58, 44]
</script>

<style module>
.row {
  display: flex; align-items: center; gap: 8px; height: 30px; padding: 0 var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.chip { width: 3.4em; height: 1.4em; flex: none; border-radius: var(--w-r-sm); border: 1px solid var(--w-line-soft); }
.bar { height: 9px; border-radius: 2px; background: var(--w-panel-3); opacity: 0.6; }
.end { width: 4rem; flex: none; margin-left: auto; }
</style>
