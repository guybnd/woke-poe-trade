<template>
  <!-- Changes to a whole rule, made in older versions. They still count, and no
       other screen shows them. -->
  <template v-if="older.length">
    <div class="w-group-label" :class="$style.label">Your older changes</div>
    <div v-for="e in older" :key="e.id" :class="$style.row" data-filter-older>
      <i class="fas fa-pen w-dim" />
      <span class="grow min-w-0 w-trunc" data-no-item-tip="a change to a whole rule in words, not an item">{{ describeEdit(e) }}</span>
      <WButton size="sm" variant="ghost" icon="fas fa-undo" title="Drop this change (you can bring it back from the note)" @click="emit('drop', e)">Drop</WButton>
    </div>
  </template>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WButton } from '../ui'
import { describeEdit } from './edits'
import type { FilterEdit } from './edits'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget }>()
const emit = defineEmits<{ (e: 'drop', edit: FilterEdit): void }>()

// An item's own rule is the Alt+F card's; one that no longer fits is under
// "Needs a new home".
const older = computed(() => {
  const failed = new Set(props.store.failed.value.map(s => s.edit.id))
  return props.config.edits.filter(e => e.kind !== 'item' && !failed.has(e.id))
})
</script>

<style module>
.label { padding: 12px var(--w-pad) 4px; }
.row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
</style>
