<template>
  <div class="flex flex-col gap-y-1 px-4 py-2 border border-red-400" :class="$style.box">
    <h4 class="text-red-400"><slot name="name" /></h4>
    <slot />
    <div v-if="$slots.actions" :class="$style.actions"><slot name="actions" /></div>
  </div>
</template>

<style lang="postcss" module>
/* Here, not as a class above: the look's own `.rounded` would win there. */
.box { @apply rounded; }
.actions { @apply flex justify-end gap-x-1; }
.actions button { min-width: 4rem; }
</style>
