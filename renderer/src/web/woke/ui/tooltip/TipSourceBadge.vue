<template>
  <!-- Where a PoE 2 gem comes from, in the header's corner (Guy, 13 Dec: a
       chip under the name was too intrusive): the uncut gem's art with the
       lowest level that cuts it as a roman numeral in its corner, as the game
       draws uncut gems in the stash (Guy, 13 Dec screenshot), and as it numbers gem
       tiers. The whole sentence is its title and label. `inline`: in a
       line of text, as Ctrl+Space's result rows show it (Guy, 13 Dec). -->
  <span v-item-tip="{ name: source.item }" :class="[$style.badge, { [$style.inline]: inline }]" :data-tip="inline ? 'gem-source-inline' : 'gem-source'" :title="source.title" :aria-label="source.title" role="img">
    <WIcon :item="source.item" :size="inline ? 'md' : 'lg'" title="" fallback="fas fa-gem" />
    <span :class="$style.tier">{{ roman(source.level) }}</span>
  </span>
</template>

<script setup lang="ts">
import WIcon from '../WIcon.vue'
import { vItemTip } from './item-tip'
import { roman } from './tip-content'
import type { TipSource } from './tip-content'

withDefaults(defineProps<{ source: TipSource & { item: string, level: number }, inline?: boolean }>(), { inline: false })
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
.inline {
  position: relative;
  top: auto;
  right: auto;
  transform: none;
  flex: none;
  margin-left: 6px;
  vertical-align: middle;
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
