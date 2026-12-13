<template>
  <!-- Where a PoE 2 gem comes from, under its name (Guy, 13 Dec: the grey
       foot line was easy to miss): the uncut gem's art, its name and the
       lowest level that cuts it. Lineage and granted gems: words only. -->
  <div :class="$style.row" data-tip="gem-source">
    <span v-item-tip="source.item ? { name: source.item } : null" :class="$style.chip" :title="source.title">
      <WIcon v-if="source.item" :item="source.item" size="lg" title="" fallback="fas fa-gem" />
      <span>{{ source.text }}</span>
      <span v-if="source.level != null" :class="$style.level" style="white-space: nowrap">level {{ source.level }}+</span>
    </span>
  </div>
</template>

<script setup lang="ts">
import WIcon from '../WIcon.vue'
import { vItemTip } from './item-tip'
import type { TipSource } from './tip-content'

defineProps<{ source: TipSource }>()
</script>

<style module>
.row { display: flex; justify-content: center; padding: 6px 14px 2px; }
.chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 100%;
  padding: 1px 9px 1px 3px;
  border: 1px solid rgba(var(--tip-rgb, 200, 200, 200), 0.55);
  border-radius: 3px;
  background: rgba(0, 0, 0, 0.55);
  color: var(--w-r-normal, #c8c8c8);
  text-align: left;
}
.level { color: #fff; }
</style>
