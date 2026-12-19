<template>
  <!-- woke: one line in the game look, like StackValue (Guy's pick 4 A, 2026-12-20). -->
  <div :class="$style.row" data-dust-value>
    <span :class="$style.label">{{ t('item.disenchanting') }}</span>
    <span :class="$style.arrow" aria-hidden="true">→</span>
    <span :class="$style.num">{{ item.dustEquivalent!.toLocaleString() }}</span>
    <img src="/images/dust.png" :class="$style.icon" alt="">
    <span>Thaumaturgic Dust</span>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { ParsedItem } from '@/parser'

defineProps<{
  item: ParsedItem
}>()

const { t } = useI18n()
</script>

<style module>
.row {
  display: flex; align-items: center; gap: 5px; white-space: nowrap;
  margin-top: var(--w-s2); padding: 6px 2px 0;
  border-top: 1px solid var(--w-chip-line);
  line-height: 1.3; color: var(--w-fg);
}
.label {
  font-family: var(--w-caps-face); font-variant: small-caps; letter-spacing: 0.03em;
  color: var(--w-dim);
}
.num { font-family: var(--w-num); font-variant-numeric: tabular-nums; }
.arrow { font-family: var(--w-num); color: var(--w-dim); opacity: 0.7; }
.icon { width: 1.25em; height: 1.25em; object-fit: contain; }
</style>
