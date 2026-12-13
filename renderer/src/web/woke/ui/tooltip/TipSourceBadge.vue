<template>
  <!-- Where a PoE 2 gem comes from, in the header's corner (Guy, 13 Dec: a
       chip under the name was too intrusive): the uncut gem's art with the
       lowest level that cuts it as a roman numeral in its corner, as the game
       draws uncut gems in the stash (Guy, 13 Dec screenshot), and as it numbers gem
       tiers. The whole sentence is its title and label. -->
  <span v-item-tip="{ name: source.item }" :class="$style.badge" data-tip="gem-source" :title="source.title" :aria-label="source.title" role="img">
    <WIcon :item="source.item" size="lg" title="" fallback="fas fa-gem" />
    <span :class="$style.tier">{{ roman(source.level) }}</span>
  </span>
</template>

<script setup lang="ts">
import WIcon from '../WIcon.vue'
import { vItemTip } from './item-tip'
import { roman } from './tip-content'
import type { TipSource } from './tip-content'

defineProps<{ source: TipSource & { item: string, level: number } }>()
</script>

<style module>
.badge {
  position: absolute;
  top: 50%;
  right: 5px;
  transform: translateY(-50%);
  display: inline-block;
  line-height: 0;
}
.tier {
  position: absolute;
  right: -2px;
  bottom: -3px;
  font-family: var(--w-head);
  font-size: var(--w-fs-md);
  line-height: 1;
  color: #fff;
  text-shadow: 0 0 2px #000, 0 0 2px #000, 0 0 3px #000;
}
</style>
