<template>
  <!-- One mod line in a Craft list: a radius jewel's repeated lead becomes a
       Notable / Small tag (Guy, 20 Dec, pick B), the full wording on hover. -->
  <span :title="line.kind ? text : undefined" :data-craft-radius="line.kind ?? undefined"><span
    v-if="line.kind" :class="[$style.kind, compact && $style.compact, line.kind === 'Notable' ? $style.notable : $style.small]">{{ line.kind }}</span><CraftText :text="line.rest" /></span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import CraftText from './CraftText.vue'
import { radiusSplit } from './radius'

// compact: a narrow list (Delirium) keeps the tag no wider than its word.
const props = defineProps<{ text: string, compact?: boolean }>()
const line = computed(() => radiusSplit(props.text))
</script>

<style module>
/* As wide as "Notable", so the text after it lines up down the list. */
.kind { display: inline-block; min-width: 4.4em; margin-right: 6px; padding: 0 4px; text-align: center; vertical-align: 1px; font-family: var(--w-body, inherit); font-size: var(--w-fs-xs); font-weight: 600; line-height: 1.5; border-radius: 3px; }
.compact { min-width: 0; margin-right: 4px; padding: 0 3px; }
.notable { color: #e6c27a; background: rgba(230, 194, 122, 0.12); border: 1px solid rgba(230, 194, 122, 0.4); }
.small { color: #a9a296; background: rgba(169, 162, 150, 0.08); border: 1px solid rgba(169, 162, 150, 0.3); }
</style>
