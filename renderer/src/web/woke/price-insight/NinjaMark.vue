<template>
  <!-- woke: poe.ninja's mark on the price check (WOKEPOET-933, Guy's pick A): the source
       is named once, by this icon; its hover says the name. Drawn as poe.ninja's own
       ninja face (Guy, 14 Dec), only ever beside poe.ninja's data or a link to its page. -->
  <svg :class="$style.mark" viewBox="0 0 32 32" role="img" aria-label="poe.ninja" data-ninja-face>
    <circle cx="16" cy="16" r="15" fill="#0b0b0b" stroke="#3a3a3a" stroke-width="1" />
    <path d="M3.5 12.5 L28.5 9.5 L28.5 17.5 L3.5 19.5 Z" fill="#f2f2f2" />
    <path d="M8.5 14.6 L14.2 13.4 L13.6 16.6 Q10.4 17.4 8.5 14.6 Z" fill="#0b0b0b" />
    <path d="M23.8 12.6 L18 13.2 L18.6 16.3 Q21.9 16.4 23.8 12.6 Z" fill="#0b0b0b" />
  </svg>
</template>

<style module>
.mark {
  display: inline-block;
  flex: none;
  width: calc(15px * var(--w-text-scale, 1));
  height: calc(15px * var(--w-text-scale, 1));
  vertical-align: middle;
}
</style>
