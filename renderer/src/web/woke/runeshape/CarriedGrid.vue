<template>
  <!-- Carried runes as a grid of rune icons (Guy's pick A): name and effect in
       the hover. In the window a click takes one off ("Not carried after all"). -->
  <div :class="$style.grid" data-testid="runeshape-carried">
    <component :is="removable ? 'button' : 'span'" v-for="r in slots" :key="r.id" :type="removable ? 'button' : undefined"
      :class="[$style.slot, { [$style.click]: removable }]" :data-rune-name="r.name"
      :title="removable ? `${r.title}\nClick: not carried after all` : r.title"
      data-no-item-tip="A Runeshape glyph, not an item: its effect shows on hover" @click="removable && emit('remove', r.id)">
      <img v-if="r.icon" :src="r.icon" alt="">
      <span v-else :class="$style.glyph">{{ r.glyph }}</span>
    </component>
    <!-- The carry key's slot: where the next rune goes. -->
    <span v-if="addSlot" :class="[$style.slot, $style.add]" data-testid="runeshape-carry-slot"
      :title="carryKey ? `Taking a rune? Hover it and press ${carryKey}, or right-click it while marked` : 'Taking a rune? Right-click it while marked'">
      <WKbd v-if="carryKey" :keys="carryKey" />
      <button v-else type="button" :class="$style.addKey" title="Set the carry key" @click="emit('set-key')">+ key</button>
    </span>
  </div>
</template>

<script setup lang="ts">
import { WKbd } from '../ui'
import type { CarriedSlot } from './solver-view'

defineProps<{ slots: CarriedSlot[], removable?: boolean, addSlot?: boolean, carryKey?: string | null }>()
const emit = defineEmits<{ (e: 'remove', id: string): void, (e: 'set-key'): void }>()
</script>

<style module>
.grid { display: flex; flex-wrap: wrap; gap: 4px; padding: 2px var(--w-pad) 8px; }
.slot {
  width: calc(34px * var(--w-text-scale, 1)); height: calc(34px * var(--w-text-scale, 1));
  display: grid; place-items: center; flex: none;
  border: 1px solid var(--w-frame, var(--w-line)); border-radius: var(--w-r-sm);
  background: var(--w-well, var(--w-panel-2)); box-shadow: inset 0 0 6px rgba(0, 0, 0, 0.6);
}
.slot img { width: 80%; height: 80%; object-fit: contain; }
.click { cursor: pointer; }
/* Same box on hover: only the edge lights, nothing moves. */
.click:hover { border-color: var(--w-frame-hi, var(--w-accent)); }
.glyph { font-family: FontinSmallCaps, Georgia, serif; font-size: var(--w-fs-lg); color: var(--w-gold-hi, var(--w-fg)); }
.add { width: auto; min-width: calc(34px * var(--w-text-scale, 1)); padding: 0 4px; border-style: dashed; background: transparent; box-shadow: none; }
.addKey { font-family: var(--w-num); font-size: var(--w-fs-xs); color: var(--w-dim); padding: 0 4px; border: 1px dashed var(--w-line-strong); border-radius: var(--w-r-sm); }
.addKey:hover { color: var(--w-gold-hi, var(--w-fg)); }
</style>
