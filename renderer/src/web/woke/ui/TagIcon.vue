<template>
  <!-- A tag's icon (Guy's pick B, tag icons, 2026-12-20): the matching passive
       skill's art from the loaded game's own tree, round in a bronze node rim,
       like a point on the passive tree. Drawing only: the tag's name is beside it. -->
  <span :class="['w-tag-icon', $style.ico, { [$style.blank]: !url, [$style.p2]: g === 'poe2' }]" :style="style" :data-tag-icon="look.id" aria-hidden="true" />
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { tagArtUrl, tagLook } from '../megalo/rare/tags'
import { activeGame, type Game } from '../game'

const props = defineProps<{ tag: string, game?: Game, size?: number }>()
const look = computed(() => tagLook(props.tag))
const g = computed(() => props.game ?? activeGame.value)
const url = computed(() => tagArtUrl(props.tag, g.value))
const style = computed(() => ({
  ...(url.value ? { backgroundImage: `url(${url.value})` } : {}),
  ...(props.size ? { width: `${props.size}px`, height: `${props.size}px` } : {})
}))
</script>

<style module>
.ico {
  display: inline-block; flex: none; vertical-align: middle;
  width: 1.3em; height: 1.3em; border-radius: 50%;
  background: center / cover no-repeat;
  box-shadow: 0 0 0 1px #8a6d3e, 0 0 0 2px rgba(0, 0, 0, 0.85);
}
.p2 { box-shadow: 0 0 0 1px #77705f, 0 0 0 2px rgba(0, 0, 0, 0.85); }
.blank { background: radial-gradient(#3a3226, #14110d); }
</style>
