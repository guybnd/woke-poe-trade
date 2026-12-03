<template>
  <!-- woke: poe.ninja's mark on the price check (WOKEPOET-933, Guy's pick A): the source
       is named once, by this icon; its hover says the name. -->
  <span :class="$style.mark" role="img" aria-label="poe.ninja" title="poe.ninja">n</span>
</template>

<style module>
.mark {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: calc(13px * var(--w-text-scale, 1));
  height: calc(13px * var(--w-text-scale, 1));
  border-radius: 3px;
  background: var(--w-ninja);
  color: #0d1622;
  font: 700 calc(10px * var(--w-text-scale, 1)) / 1 Inter, system-ui, sans-serif;
}
</style>
