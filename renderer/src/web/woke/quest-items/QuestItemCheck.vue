<template>
  <!-- The price check on a quest item: its card (quest-items.ts) in place of
       "Unknown item". Quest items can't be traded, so there's no price. -->
  <div :class="$style.wrap" data-quest-item-check>
    <LookupDetail v-if="card" :card="card" :divine="null" />
    <p v-else-if="missing" class="w-dim">{{ name }} is a quest item. There are no notes on it yet.</p>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import LookupDetail from '../search/LookupDetail.vue'
import { findQuestItem, loadQuestItems, questCard } from './quest-items'
import type { QuestTable } from './quest-items'

const props = defineProps<{ name: string, game: 'poe1' | 'poe2' }>()
const table = shallowRef<QuestTable | null>(null)
const failed = shallowRef(false)
watch(() => props.game, game => {
  failed.value = false
  loadQuestItems(game).then(t => { table.value = t }).catch(() => { failed.value = true })
}, { immediate: true })
const item = computed(() => findQuestItem(table.value, props.name))
// No Copy name button here: the price check has its own item buttons.
const card = computed(() => item.value ? { ...questCard(item.value), actions: [] } : null)
const missing = computed(() => failed.value || (table.value != null && !item.value))
</script>

<style module>
.wrap {
  padding: var(--w-s3) var(--w-s4);
}
</style>
