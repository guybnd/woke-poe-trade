<template>
  <!-- A picture that fills the screen while the pointer is on it. -->
  <div @mousemove="onMove" @mouseleave="onLeave" @click="open = !disabled">
    <img :class="$style.thumb" :src="address">
    <Teleport v-if="open && !disabled" to="body">
      <div :class="$style.screen"><img :class="$style.full" :src="address"></div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef } from 'vue'

const props = defineProps<{ src: string, disabled?: boolean }>()

// The player's own pictures are stored under a hash, longer than any name the app ships.
const HASH_LENGTH = 32
const address = computed(() => {
  if (props.src.includes('://')) return props.src
  return props.src.length < HASH_LENGTH ? `${import.meta.env.BASE_URL}images/${props.src}` : `/uploads/${props.src}`
})

const open = shallowRef(false)
// The strip opened under a resting pointer: wait for it to leave and come back.
let wasUnderneath = false
const EDGE_PX = 2

function onMove (e: MouseEvent) {
  if (props.disabled || open.value || wasUnderneath) return
  const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
  const from = { x: e.clientX - e.movementX, y: e.clientY - e.movementY }
  const cameIn = from.x <= box.left + EDGE_PX || from.x >= box.right - EDGE_PX ||
    from.y <= box.top + EDGE_PX || from.y >= box.bottom - EDGE_PX
  if (cameIn) open.value = true
  else wasUnderneath = true
}
function onLeave () {
  open.value = false
  wasUnderneath = false
}
</script>

<style lang="postcss" module>
.thumb {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.screen {
  position: fixed;
  inset: 0;
  /* Over everything, the overlay's own pop-ups too. */
  z-index: 2147483647;
  display: flex;
  justify-content: center;
  align-items: center;
  padding: 1rem;
  pointer-events: none;
}
.full {
  max-height: 100%;
  border: 0.25rem solid theme('colors.gray.900');
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.75), 0 1px 2px rgba(0, 0, 0, 0.75);
}
</style>
