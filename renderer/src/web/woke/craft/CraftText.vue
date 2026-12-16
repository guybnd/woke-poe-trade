<template>
  <span><span v-for="(p, i) in parts" :key="i" :class="p.tone ? $style[p.tone] : undefined">{{ p.text }}</span></span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { textParts } from './colour'

const props = defineProps<{ text: string }>()
const parts = computed(() => textParts(props.text))
</script>

<style module>
/* A rolled number's tier range: there, but quiet. */
.range { color: var(--w-text-faint, #7d745f); font-weight: 400; font-size: 0.85em; }
.num { color: var(--w-text, #f2ead8); font-weight: 600; }
.physical { color: #d8cfbc; font-weight: 600; }
.fire { color: #ff7a52; font-weight: 600; }
.cold { color: #6cc0ff; font-weight: 600; }
.lightning { color: #ffd84a; font-weight: 600; }
.chaos { color: #d77bff; font-weight: 600; }
.elemental { color: #ffb3e6; font-weight: 600; }
.life { color: #ff6b7d; font-weight: 600; }
.mana { color: #7f97ff; font-weight: 600; }
.es { color: #7fe6f0; font-weight: 600; }
.defence { color: #e2c48c; font-weight: 600; }
.speed { color: #f5e7c0; font-weight: 600; }
.crit { color: #ffb347; font-weight: 600; }
.attribute { color: #8fe08a; font-weight: 600; }
.rarity { color: #ffd27a; font-weight: 600; }
</style>
