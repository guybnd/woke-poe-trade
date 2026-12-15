<template>
  <div :class="$style.titlebar" data-price-title>
    <slot />
    <!-- woke: the title sits in the middle of the bar, whatever the side buttons take (Guy: "not centred"). -->
    <div :class="$style.middle">
      <button @click="emit('click')" class="truncate" data-price-title-text :title="hint">{{ title }}</button>
    </div>
    <slot name="end" />
    <button @click.stop="emit('close')" tabindex="-1" data-price-close
      :class="[$style.button, $style.close]" title="Close"><i class="fas fa-window-close"></i></button>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  title?: string
  // Hover text: the full league name when the title shows it shortened.
  hint?: string
}>()

const emit = defineEmits<{
  (e: 'click' | 'close'): void
}>()
</script>

<style lang="postcss" module>
.titlebar {
  @apply bg-gray-900 text-gray-600;
  display: flex;
  justify-content: space-between;
  align-items: center;
  height: calc(1.5rem * var(--w-text-user, 1));
  line-height: calc(1.5rem * var(--w-text-user, 1));
  /* woke: a full-height window must not squeeze the bar, which nudged everything below it. */
  flex-shrink: 0;
  position: relative;

  button {
    @apply px-2 pt-px;

    &:hover {
      @apply text-gray-400;
      background: linear-gradient(to top, theme('colors.gray.900'), theme('colors.gray.700'))
    }

    &.close:hover {
      @apply text-red-200;
      background: theme('colors.red.500');
    }
  }
}
/* Over the whole bar, so the title is centred on the bar, not in the gap the side buttons leave.
   Clicks fall through it to the bar (which drags the window), except on the title. */
.middle {
  position: absolute;
  inset: 0;
  display: flex;
  justify-content: center;
  align-items: center;
  pointer-events: none;

  > button { pointer-events: auto; max-width: 45%; }
}
</style>
