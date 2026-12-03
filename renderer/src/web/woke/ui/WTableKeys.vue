<template>
  <!-- The table keys' hint line (table-keys.ts): only the keys that work here. -->
  <div class="w-faint" :class="$style.hint" data-table-keys-hint>
    <kbd class="w-kbd" :class="$style.kbd">/</kbd> search · <kbd class="w-kbd" :class="$style.kbd">↑</kbd><kbd class="w-kbd" :class="$style.kbd">↓</kbd> move<template v-if="time"> · <kbd class="w-kbd" :class="$style.kbd">Shift</kbd>+<kbd class="w-kbd" :class="$style.kbd">←</kbd><kbd class="w-kbd" :class="$style.kbd">→</kbd> time window</template>
  </div>
</template>

<script setup lang="ts">
// `time`: the table has a time window picker (data-time-window).
defineProps<{ time?: boolean }>()
</script>

<style module>
.hint { padding: 2px var(--w-pad); font-size: var(--w-fs-xs); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.kbd {
  display: inline-block;
  margin: 0 1px;
  padding: 0 4px;
  font-family: var(--w-num);
  font-size: var(--w-fs-xs);
  line-height: calc(13px * var(--w-text-scale, 1));
  border: 1px solid var(--w-line-strong);
  border-bottom-width: 2px;
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
}
</style>

<style>
/* The table keys' row selection (table-keys.ts): the keyboard focus look
   (theme.css .w-focus). Here, not in theme.css: it loads with the tables. */
[data-table-keys] [data-table-sel]:focus {
  outline: none;
  background: var(--w-accent-soft);
  box-shadow: inset 2px 0 0 var(--w-accent);
}
/* A table takes focus on a click so its keys work: no ring for that. */
[data-table-keys]:focus { outline: none; }
</style>
