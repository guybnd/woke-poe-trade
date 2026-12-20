<template>
  <div class="w-setting" :class="[$style.row, { [$style.stack]: stack, 'w-setting--stack': stack, [$style.off]: disabled }]" :data-setting="label">
    <!-- Changed from the default: a gold mark in the left margin; hover says the default, click puts it back. -->
    <button v-if="reset" type="button" :class="$style.mark" :title="`Changed. Default: ${reset.text}. Click to reset.`"
      :aria-label="`Reset ${label} to ${reset.text}`" data-setting-reset @click="reset.apply()" />
    <div :class="$style.text">
      <div class="w-setting-label" :class="$style.label">
        <slot name="label">{{ label }}</slot>
        <WInfo v-if="hint && !showHint" :text="hint" />
        <span v-if="restart" :class="$style.restart">Restart to apply</span>
      </div>
      <div v-if="hint && showHint" :class="$style.hint">{{ helpPlain(hint) }}</div>
    </div>
    <div v-if="$slots.default" class="w-setting-control" :class="$style.control"><slot /></div>
  </div>
</template>

<script setup lang="ts">
// One setting: label on the left, the control on the right. `hint` explains it
// behind a "?"; `showHint` keeps it on screen, for what goes wrong if it's missed.
// `stack` puts the control under the text, for wide fields and lists.
import WInfo from './WInfo.vue'
import { helpPlain } from './help-tip'
import type { RowReset } from './setting-reset'

withDefaults(defineProps<{
  label: string
  hint?: string
  showHint?: boolean
  stack?: boolean
  disabled?: boolean
  restart?: boolean
  // Set while the value differs from its default (setting-reset.ts).
  reset?: RowReset | null
}>(), { hint: undefined, showHint: false, stack: false, disabled: false, restart: false, reset: null })
</script>

<style module>
.row {
  position: relative; display: flex; align-items: center; gap: var(--w-s4);
  min-height: var(--w-row-h); padding: var(--w-s2) 0;
  border-bottom: 1px solid var(--w-line-soft);
}
.row:last-child { border-bottom: 0; }
.stack { flex-direction: column; align-items: stretch; gap: var(--w-s2); }
.text { flex: 1; min-width: 0; }
.label { color: var(--w-fg); font-size: var(--w-fs-md); display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.hint { color: var(--w-dim); font-size: var(--w-fs-sm); line-height: 1.4; margin-top: 2px; }
.control { flex: none; display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; justify-content: flex-end; max-width: 60%; }
.stack .control { max-width: none; justify-content: flex-start; }
.off { opacity: 0.55; }
/* In the page's left margin, so labels line up whether changed or not. */
.mark {
  position: absolute; left: calc(-1 * var(--w-s3)); top: calc(var(--w-s2) + 0.45em); width: 7px; height: 7px; padding: 0;
  transform: rotate(45deg); background: var(--w-accent); border: 0; cursor: pointer;
}
.mark::before { content: ""; position: absolute; inset: -6px; }
.mark:hover, .mark:focus-visible { background: var(--w-fg); outline: none; box-shadow: 0 0 0 2px var(--w-accent-soft); }
.stack .mark { top: calc(var(--w-s2) + 0.45em); }
:global([data-woke-look="game"]) .mark { background: var(--w-gold-hi); box-shadow: 0 0 4px var(--w-gold); }
.restart {
  font-size: var(--w-fs-xs); color: var(--w-warn); border: 1px solid currentColor;
  border-radius: var(--w-r-pill); padding: 0 6px; line-height: calc(16px * var(--w-text-scale, 1));
}
</style>
