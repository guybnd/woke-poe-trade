<template>
  <span><template v-for="(p, i) in parts" :key="i"><span v-item-tip="p.kind === 'item' ? itemRefFromName(p.text) : null" :class="$style[p.kind]"><i v-if="KIND_ICON[p.kind]" :class="[KIND_ICON[p.kind], $style.icon]" aria-hidden="true" />{{ p.text }}</span></template><template v-if="crafts?.length">
    <span :class="$style.chip" :title="craftTitle(crafts)"><i class="fas fa-hammer" :class="$style.icon" aria-hidden="true" />{{ craftNames(crafts) }}</span></template></span>
</template>

<script setup lang="ts">
import type { Part } from './route-parse'
import { craftNames, craftTitle } from './recipes'
import { KIND_ICON } from './route-icons'
import { vItemTip } from '../ui/tooltip/item-tip'
import { itemRefFromName } from '../ui/tooltip/item-text-ref'

// crafts: recipes picked up in the step's zone, shown as a chip at the end.
defineProps<{ parts: Part[], crafts?: readonly string[] }>()
</script>

<style module>
.text {}
.area { color: var(--w-accent); }
.town { color: var(--w-info); }
.kill { color: var(--w-down); }
.quest { color: var(--w-up); }
.item { color: var(--w-warn); }
.waypoint { color: var(--w-info); }
.portal { color: var(--w-info); }
.logout { color: var(--w-dim); font-style: italic; }
.trial { color: var(--w-r-gem); }
.craft { color: var(--w-r-currency); }
/* The kind's icon in the word's own colour, so the colour has a key (pick C3). */
.icon { font-size: 0.78em; margin-right: 3px; font-style: normal; }
.chip {
  margin-left: 4px;
  padding: 0 4px;
  border-radius: var(--w-r-sm);
  font-size: 0.9em;
  white-space: nowrap;
  cursor: help;
  color: var(--w-r-currency);
  border: 1px solid color-mix(in srgb, var(--w-r-currency) 45%, transparent);
  background: color-mix(in srgb, var(--w-r-currency) 12%, transparent);
}
.dir { font-family: var(--w-num); color: var(--w-fg); }
.generic { color: var(--w-fg); font-weight: 500; }
</style>
