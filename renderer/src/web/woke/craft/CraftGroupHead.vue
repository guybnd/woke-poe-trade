<template>
  <!-- The heading of a source of mods: a click folds its section. -->
  <div :class="css.groupHead" :style="{ '--tone': tone }" data-craft-fold @click="flip(fold)">
    <span :class="css.fold"><WFoldCaret :open="!isShut(fold)" /></span><slot name="title"><b>{{ title }}</b></slot><span :class="css.count">{{ count }}</span><slot />
  </div>
</template>

<script setup lang="ts">
import WFoldCaret from '../ui/WFoldCaret.vue'
import { flip, isShut } from './folds'
import css from './craft-lists.module.css'

defineProps<{ fold: string, tone: string, title?: string, count: number }>()
</script>
