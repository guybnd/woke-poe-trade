<template>
  <template v-for="(w, i) in parts" :key="i"><span v-if="w.ele" class="w-ele" :data-ele="w.ele">{{ w.text }}</span><span v-else-if="w.roll" class="w-roll">{{ w.text }}</span><span v-else-if="w.range" class="w-roll-of">{{ w.text }}</span><template v-else>{{ w.text }}</template></template>
</template>

<script setup lang="ts">
// Item text with its damage, Life/Mana/ES and ailment words in their colour
// and a rolled number bright over its dim range (element-words.ts,
// item-words.css; Guy's tooltip colour picks, 2026-12-19). Both games.
import { computed } from 'vue'
import { elementParts } from '../element-words'

const props = defineProps<{ text: string }>()
const parts = computed(() => elementParts(props.text))
</script>
