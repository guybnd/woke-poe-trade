<template>
  <!-- The types in their groups (Armour, One hand, ...), with a base's art and
       how many bases each has. Names of types, not of items: no item tooltip. -->
  <div :class="$style.groups" data-craft-type-pick data-no-item-tip="types of item (Gloves, Rings), not one item: their bases have tooltips">
    <div v-for="g in groups" :key="g.group" :class="$style.group">
      <div :class="$style.head">{{ g.group }}</div>
      <button
        v-for="t in g.types" :key="t.category"
        :class="[$style.type, { [$style.on]: t.category === modelValue }]"
        :data-craft-type-opt="t.category"
        @click="emit('pick', t.category)">
        <WIcon :item="t.icon" size="sm" fallback="fas fa-cube" title="" />
        <span class="w-trunc">{{ t.label }}</span>
        <span class="w-num w-faint" :class="$style.n">{{ t.count }}</span>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { WIcon } from '../ui'
import type { CraftType } from './setup'

defineProps<{ groups: Array<{ group: string, types: CraftType[] }>, modelValue?: string | null }>()
const emit = defineEmits<{ pick: [string] }>()
</script>

<style module>
.groups { display: grid; grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr)); gap: var(--w-s2) var(--w-s3); }
.head { font-family: var(--w-head); font-size: var(--w-fs-sm); color: var(--w-gold, #d9b25a); border-bottom: 1px solid var(--w-border); margin-bottom: 2px; padding-bottom: 1px; }
.type { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: var(--w-s1); align-items: center; width: 100%; text-align: left; padding: 1px var(--w-s1); font-size: var(--w-fs-md); border: 1px solid transparent; border-radius: var(--w-r-sm); }
.type:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.05)); }
.type.on { border-color: var(--w-accent); color: var(--w-gold, #d9b25a); background: var(--w-chip-on, rgba(217, 178, 90, 0.12)); }
.n { font-size: var(--w-fs-xs); }
</style>
