<template>
  <button type="button" class="w-chip" :class="[{ on }, $style.chip]" :style="{ '--tc': look.colour }" :aria-pressed="on" data-qa="jewel-tag-chip">
    <TagIcon :tag="id" :class="$style.ico" />
    <span>{{ label ?? id }}</span>
    <span v-if="found" :class="$style.dot" data-qa="jewel-tag-found">•</span>
    <i v-if="main" class="fas fa-crown" :class="$style.crown" data-qa="jewel-tag-main" aria-label="main skill" />
    <span v-if="count != null" :class="$style.n">{{ count }}</span>
  </button>
</template>

<script setup lang="ts">
// One tag chip for every Jewel searcher tab (Guy's pick, jewel polish 4): the
// Rare jewels tab's icon and colour per tag, a gold dot when your build has
// it, a crown for your main skill's tags, and a count where the tab has one.
import { computed } from 'vue'
import { tagLook } from './rare/tags'
import TagIcon from '../ui/TagIcon.vue'

const props = defineProps<{ id: string, label?: string, on?: boolean, found?: boolean, main?: boolean, count?: number | null }>()
const look = computed(() => tagLook(props.id))
</script>

<style module>
.chip { display: inline-flex; align-items: center; gap: 4px; }
.ico { opacity: 0.45; font-size: 0.9em; }
.chip:global(.on) .ico { opacity: 1; }
.dot { color: var(--w-gold-hi); }
.crown { color: var(--w-gold-hi); font-size: 0.7em; }
.n { color: var(--w-dim); font-size: var(--w-fs-xs); font-variant-numeric: tabular-nums; }
</style>
