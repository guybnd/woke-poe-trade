<template>
  <!-- A row's tiers, unfolded: click one to add it, or the item's own to take it off. -->
  <div :class="css.tiers" data-craft-tiers>
    <div
      v-for="t in row.tiers" :key="t.tier"
      :class="[css.tier, { [$style.tierOn]: t.onItem, [css.dimRow]: t.tooHigh || t.belowGrade, [$style.addTier]: addable(t) }]"
      :title="!runePool && addable(t) ? 'Click to add this tier to the item' : undefined"
      data-craft-tier
      :data-craft-tier-add="!runePool && addable(t) ? '' : undefined"
      @click="addable(t) && emit('add', t.mod)">
      <span class="w-num">T{{ t.tier }}</span>
      <span class="w-num w-dim">lvl {{ t.level }}</span>
      <span :class="css.wrap"><CraftText :text="t.text.replace(/\n/g, ' / ')" /></span>
      <span v-if="!runePool && t.chance" :class="$style.barCell"><span :class="$style.fill" :style="{ width: barWidth(t.chance, row.tiers.map(x => x.chance)) }" /></span>
      <span v-else />
      <span v-if="t.onItem" :class="[css.chip, css.badge, removable && css.canRemove]" :style="{ '--tone': runePool ? 'var(--w-gold, #d9b25a)' : 'var(--w-up)' }" :title="removable ? 'Click to remove it from the item' : undefined" :data-craft-remove="removable ? '' : undefined" @click="removable && emit('remove', $event)"><span :class="css.onWord">on item</span><span v-if="removable" :class="css.rmWord"><i class="fas fa-xmark" /> remove</span></span>
      <span v-else-if="t.tooHigh" :class="[css.chip, css.badge]">too high</span>
      <span v-else-if="t.belowGrade" :class="[css.chip, css.badge]">below</span>
      <span v-else class="w-num" :class="css.chance">{{ t.chance != null ? pct(t.chance) : '' }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import CraftText from './CraftText.vue'
import type { CraftMod } from './pool'
import { barWidth } from './row-marks'
import type { ModRow, TierRow } from './rows'
import { pct } from './sim'
import css from './craft-lists.module.css'

defineProps<{
  row: ModRow
  addable: (t: TierRow) => boolean
  removable: boolean
  /** A pool a rune unlocks: every tier as likely, so no bars. */
  runePool?: boolean
}>()
const emit = defineEmits<{ add: [CraftMod], remove: [MouseEvent] }>()
</script>

<style module>
.addTier { cursor: pointer; }
.addTier:hover { background: color-mix(in srgb, var(--w-up) 12%, transparent); }
.tierOn { background: var(--w-chip-on, rgba(217, 178, 90, 0.12)); }
.barCell { height: 6px; background: var(--w-well, rgba(255, 255, 255, 0.05)); border-radius: 3px; overflow: hidden; }
.fill { display: block; height: 100%; background: var(--w-accent); }
</style>
